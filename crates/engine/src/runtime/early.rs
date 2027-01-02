//! Brings a look back the moment somebody signs in.
//!
//! Windows holds back the programs under `Run` until the PC is quiet, which
//! takes minutes on a slow one, and shows its own look meanwhile. A task of the
//! person's own does not wait. It runs `signing-in`, which only starts an engine
//! that starts with Windows anyway, so Task Manager's switch counts here too.
//! Where Windows refuses the task, the engine comes as late as it used to.
use crate::ipc;
use anyhow::{Context, Result};
use std::{path::Path, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}};
use windows::{core::{BSTR, HRESULT}, Win32::{
    System::{Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED}, TaskScheduler::*, Variant::VARIANT},
}};

/// Makes the next sign-in quick, or stops that. Asking Windows can take a
/// moment, so it happens on another thread.
pub fn set(on: bool) {
    static WANTED: AtomicBool = AtomicBool::new(false);
    /// What Windows was told last by this engine.
    static TOLD: Mutex<Option<bool>> = Mutex::new(None);
    WANTED.store(on, SeqCst);
    std::thread::spawn(|| {
        let mut told = TOLD.lock().unwrap();
        // The last wish counts, whichever thread gets here first.
        let on = WANTED.load(SeqCst);
        if *told == Some(on) { return; }
        match if on { add() } else { remove() } {
            Ok(()) => *told = Some(on),
            Err(e) => crate::log!("the quick start at sign-in could not be switched {}: {e:#}", if on { "on" } else { "off" }),
        }
    });
}

/// Every account has its own: names of tasks are shared by the whole PC.
/// Setup knows this name as well (`apps/setup/.../win/process.rs`).
fn name(sid: &str) -> String { format!("WinThemr {sid}") }
const NOT_THERE: HRESULT = HRESULT(0x8007_0002_u32 as i32);

fn add() -> Result<()> {
    let (sid, exe) = (ipc::user_sid()?, std::env::current_exe()?);
    with_tasks(|tasks| {
        let (name, task, nothing) = (BSTR::from(name(&sid)), BSTR::from(describe(&sid, &exe)), VARIANT::default());
        unsafe { tasks.RegisterTask(&name, &task, TASK_CREATE_OR_UPDATE.0, &nothing, &nothing, TASK_LOGON_INTERACTIVE_TOKEN, &nothing).map(drop) }
    })
}

/// Fine if there is none.
pub fn remove() -> Result<()> {
    let name = name(&ipc::user_sid()?);
    with_tasks(|tasks| match unsafe { tasks.DeleteTask(&BSTR::from(name.as_str()), 0) } {
        Err(e) if e.code() == NOT_THERE => Ok(()),
        done => done,
    })
}

/// Without rights of an administrator, only a task for oneself is allowed, and
/// so both the trigger and the task name the person. Priority 4 is that of any
/// program somebody starts; a task has less if it does not say so.
fn describe(sid: &str, exe: &Path) -> String {
    let exe = exe.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Author>WinThemr</Author><Description>Brings your WinThemr look back as soon as you sign in. WinThemr removes this when no look is on.</Description></RegistrationInfo>
<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{sid}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="Author"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
<Actions Context="Author"><Exec><Command>{exe}</Command><Arguments>signing-in</Arguments></Exec></Actions>
</Task>"#)
}

/// On a thread of its own, so the caller's COM mode does not matter.
fn with_tasks(work: impl FnOnce(&ITaskFolder) -> windows::core::Result<()> + Send) -> Result<()> {
    std::thread::scope(|s| s.spawn(|| unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let result = (|| {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let nothing = VARIANT::default();
            service.Connect(&nothing, &nothing, &nothing, &nothing)?;
            work(&service.GetFolder(&BSTR::from("\\"))?)
        })();
        CoUninitialize();
        result
    }).join()).ok().context("the task thread crashed")?.context("Windows' task scheduler")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_strange_folder_does_not_break_the_task() {
        let text = describe("S-1-5-21-1", Path::new(r"C:\Users\Tom & <Jo>\winthemr-engine.exe"));
        assert!(text.contains(r"<Command>C:\Users\Tom &amp; &lt;Jo&gt;\winthemr-engine.exe</Command>"));
        assert_eq!(text.matches("<UserId>S-1-5-21-1</UserId>").count(), 2, "the trigger and the task name the person");
    }
}
