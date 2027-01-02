//! Changes Windows away from the UI thread: one thing after another, in the
//! order it was asked for. With a thread for each, the style of an earlier
//! preview could arrive after "back to normal" and stay.
use super::{hook, restore_windows, Done};
use crate::{ipc::Answerer, render::{Poster, ThemeCtx}};
use std::{sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc}, time::{Duration, Instant}};
use windows::{core::w, Win32::UI::WindowsAndMessaging::{FindWindowW, GetShellWindow}};

pub enum Job {
    /// The taskbar and Start of a look whose settings are still on.
    Resume(ThemeCtx),
    /// Only what a preview shows: taskbar and Start.
    Style(ThemeCtx),
    Apply { theme: ThemeCtx, colors_change: bool, poster: Poster, answer: Option<Answerer> },
    Restore { poster: Poster, answer: Option<Answerer> },
}

pub struct Worker { queue: mpsc::Sender<Job>, waiting: Arc<AtomicUsize> }

impl Worker {
    pub fn new() -> Self {
        let (queue, jobs) = mpsc::channel();
        let waiting = Arc::new(AtomicUsize::new(0));
        let left = waiting.clone();
        std::thread::spawn(move || {
            let mut early = !shell_is_there();
            for job in jobs {
                if std::mem::take(&mut early) { wait_for_shell(matches!(job, Job::Apply { .. } | Job::Restore { .. })); }
                // Every job ends by styling the shell, so only the last one has to.
                left.fetch_sub(1, Ordering::SeqCst);
                run(job, || left.load(Ordering::SeqCst) == 0);
            }
        });
        Self { queue, waiting }
    }
    pub fn add(&self, job: Job) {
        self.waiting.fetch_add(1, Ordering::SeqCst);
        let _ = self.queue.send(job);
    }
}

fn shell_is_there() -> bool { unsafe { FindWindowW(w!("Shell_TrayWnd"), None).is_ok() && !GetShellWindow().is_invalid() } }

/// At sign-in the engine can be there before Explorer. Without it there is
/// nothing to style, and some settings can neither be read nor changed.
fn wait_for_shell(settings: bool) {
    let begin = Instant::now();
    let ready = || shell_is_there() && (!settings || winthemr_system::desktop_answers());
    while !ready() && begin.elapsed() < Duration::from_secs(180) { std::thread::sleep(Duration::from_millis(100)); }
    crate::log!("started before Windows' desktop, which came after {:.1} s", begin.elapsed().as_secs_f32());
}

fn run(job: Job, is_last: impl Fn() -> bool) {
    match job {
        Job::Resume(theme) => if is_last() { hook::resume(&theme); },
        Job::Style(theme) => if is_last() { hook::sync(&theme); },
        Job::Apply { theme, colors_change, poster, answer } => {
            let mut warnings = winthemr_system::apply(&theme.theme, &theme.root);
            // Taskbar and Start switch between light and dark on their own time.
            // Styled in the middle of that, they would mix both.
            if colors_change { std::thread::sleep(Duration::from_millis(1500)); }
            if is_last() { warnings.extend(hook::sync(&theme)); }
            poster.to_controller(Done { warnings, failed: false, answer });
        }
        Job::Restore { poster, answer } => {
            let (warnings, failed) = restore_windows();
            poster.to_controller(Done { warnings, failed, answer });
        }
    }
}
