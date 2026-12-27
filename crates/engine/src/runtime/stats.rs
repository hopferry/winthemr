//! What the engine itself costs, measured by Windows.
use std::time::Instant;
use windows::Win32::{Foundation::FILETIME, System::{ProcessStatus::*, Threading::*}};

pub struct Meter { at: Instant, cpu: u64, frames: u64 }

impl Meter {
    pub fn new() -> Self { Self { at: Instant::now(), cpu: cpu_time(), frames: 0 } }
    pub fn seconds(&self) -> f32 { self.at.elapsed().as_secs_f32().max(0.001) }
    /// CPU in percent of the whole PC, and frames per second, since last time.
    pub fn read(&mut self, frames: u64) -> (f32, f32) {
        let (now, cpu) = (Instant::now(), cpu_time());
        let seconds = now.duration_since(self.at).as_secs_f32().max(0.001);
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
        let used = (cpu - self.cpu) as f32 / 1e7 / seconds / cores * 100.0;
        let fps = frames.saturating_sub(self.frames) as f32 / seconds;
        *self = Self { at: now, cpu, frames };
        (used, fps)
    }
}

/// In units of 100 nanoseconds.
fn cpu_time() -> u64 {
    let (mut created, mut ended, mut kernel, mut user) = Default::default();
    unsafe { let _ = GetProcessTimes(GetCurrentProcess(), &mut created, &mut ended, &mut kernel, &mut user); }
    let n = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    n(kernel) + n(user)
}

pub fn private_memory_mb() -> f32 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    unsafe { let _ = GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32); }
    m.PrivateUsage as f32 / 1_048_576.0
}
