//! Cheap readings of the PC itself. Each is read only while a widget shows it.
use std::time::Instant;
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        NetworkManagement::IpHelper::*,
        Networking::NetworkListManager::*,
        Storage::FileSystem::*,
        System::{Com::{CoCreateInstance, CLSCTX_ALL}, Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE}, IO::DeviceIoControl, Power::*, SystemInformation::*, Threading::GetSystemTimes},
    },
};

/// Turns a growing counter into an amount per second.
#[derive(Default)]
struct Rate { last: Option<(Instant, u64)> }
impl Rate {
    fn next(&mut self, total: u64) -> f64 {
        let now = Instant::now();
        let rate = self.last.map_or(0.0, |(t, old)| total.saturating_sub(old) as f64 / now.duration_since(t).as_secs_f64().max(0.001));
        self.last = Some((now, total));
        rate
    }
}

#[derive(Default)]
pub struct Meters { cpu: Option<(u64, u64)>, down: Rate, up: Rate, read: Rate, write: Rate }

impl Meters {
    /// Percent since the last call.
    pub fn cpu(&mut self) -> f64 {
        let (mut idle, mut kernel, mut user) = Default::default();
        if unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.is_err() { return 0.0; }
        let n = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
        // Kernel time includes idle time.
        let now = (n(idle), n(kernel) + n(user));
        let was = self.cpu.replace(now).unwrap_or((now.0, now.1));
        let total = now.1.saturating_sub(was.1);
        if total == 0 { 0.0 } else { (1.0 - now.0.saturating_sub(was.0) as f64 / total as f64).clamp(0.0, 1.0) * 100.0 }
    }

    /// Bytes per second, down and up, over all real network cards.
    pub fn network(&mut self) -> (f64, f64) {
        let (mut down, mut up) = (0, 0);
        unsafe {
            let mut table = std::ptr::null_mut();
            if GetIfTable2(&mut table).is_ok() && !table.is_null() {
                let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
                for r in rows {
                    // Bit 0: hardware. Filter drivers repeat the same traffic.
                    if r.InterfaceAndOperStatusFlags._bitfield & 1 != 0 { down += r.InOctets; up += r.OutOctets; }
                }
                FreeMibTable(table.cast());
            }
        }
        (self.down.next(down), self.up.next(up))
    }

    /// Bytes per second read and written on all drives.
    pub fn disk_speed(&mut self) -> (f64, f64) {
        let (mut read, mut written) = (0, 0);
        for n in 0..8 {
            // No access rights are needed just to ask for counters.
            let path = HSTRING::from(format!(r"\\.\PhysicalDrive{n}"));
            unsafe {
                let Ok(drive) = CreateFileW(&path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) else { break };
                let (mut p, mut size) = (DISK_PERFORMANCE::default(), 0);
                if DeviceIoControl(drive, IOCTL_DISK_PERFORMANCE, None, 0, Some((&raw mut p).cast()), size_of::<DISK_PERFORMANCE>() as u32, Some(&mut size), None).is_ok() {
                    read += p.BytesRead as u64;
                    written += p.BytesWritten as u64;
                }
                let _ = CloseHandle(drive);
            }
        }
        (self.read.next(read), self.write.next(written))
    }
}

/// Bytes in total and free.
pub fn memory() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { let _ = GlobalMemoryStatusEx(&mut m); }
    (m.ullTotalPhys, m.ullAvailPhys)
}

/// Bytes in total and free on a drive. `None` is the Windows drive.
pub fn disk(letter: Option<char>) -> Option<(u64, u64)> {
    let letter = letter.or_else(|| std::env::var("SystemDrive").ok()?.chars().next()).unwrap_or('C');
    let (mut free, mut total) = (0, 0);
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(format!("{letter}:\\")), Some(&mut free), Some(&mut total), None).ok()?; }
    Some((total, free))
}

pub fn cpu_ghz() -> Option<f64> {
    let mut info = [PROCESSOR_POWER_INFORMATION::default(); 256];
    let status = unsafe { CallNtPowerInformation(ProcessorInformation, None, 0, Some(info.as_mut_ptr().cast()), size_of_val(&info) as u32) };
    let mhz = info.iter().map(|p| p.CurrentMhz).max().unwrap_or(0);
    (status.is_ok() && mhz > 0).then_some(f64::from(mhz) / 1000.0)
}

pub struct Battery { pub present: bool, pub percent: f64, pub charging: bool, pub seconds_left: Option<f64>, pub on_battery: bool, pub saver: bool }
pub fn battery() -> Battery {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { let _ = GetSystemPowerStatus(&mut s); }
    let present = s.BatteryFlag & 128 == 0 && s.BatteryFlag != 255 && s.BatteryLifePercent != 255;
    Battery { present, percent: f64::from(s.BatteryLifePercent.min(100)), charging: s.BatteryFlag != 255 && s.BatteryFlag & 8 != 0,
        seconds_left: (s.BatteryLifeTime != u32::MAX).then_some(f64::from(s.BatteryLifeTime)), on_battery: s.ACLineStatus == 0, saver: s.SystemStatusFlag == 1 }
}

/// Is there internet, and what is the network called?
pub fn connection() -> (bool, Option<String>) {
    unsafe {
        let Ok(manager) = CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL) else { return (false, None) };
        let online = manager.IsConnectedToInternet().is_ok_and(|b| b.as_bool());
        let name = manager.GetNetworks(NLM_ENUM_NETWORK_CONNECTED).ok().and_then(|list| {
            let mut one = [None];
            list.Next(&mut one, None).ok()?;
            Some(one[0].take()?.GetName().ok()?.display().to_string())
        });
        (online, name)
    }
}

pub fn user_name() -> String { std::env::var("USERNAME").unwrap_or_default() }
pub fn pc_name() -> String { std::env::var("COMPUTERNAME").unwrap_or_default() }
pub fn uptime() -> f64 { unsafe { GetTickCount64() as f64 / 1000.0 } }

/// Fahrenheit and miles are used where Windows is set to US measures.
pub fn uses_us_measures() -> bool {
    use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_IMEASURE};
    let mut text = [0u16; 4];
    unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_IMEASURE, Some(&mut text)) > 0 && text[0] == u16::from(b'1') }
}
