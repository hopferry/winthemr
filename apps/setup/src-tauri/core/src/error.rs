//! Failures in words a person can act on, each with a stable exit code.
use std::fmt;

/// Exit codes of the silent mode. They are documented in the README; never renumber them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Code {
    /// Something went wrong and every change was undone.
    Failed = 1,
    BadArguments = 2,
    /// A newer version is installed; `--allow-downgrade` overrides this.
    NewerInstalled = 3,
    /// WinThemr is still open and did not close.
    StillRunning = 4,
    DiskFull = 5,
    /// Uninstalled, but some files could not be deleted yet.
    LeftOvers = 6,
    AlreadyRunning = 7,
    /// Uninstalled, but Windows would not take back every setting.
    NotRestored = 8,
}

#[derive(Debug, Clone)]
pub struct Fail {
    pub code: Code,
    /// Plain words, shown to the person.
    pub message: String,
    /// Technical reason, for the log.
    pub detail: String,
}
pub type Outcome<T> = Result<T, Fail>;

impl Fail {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self { code, message: message.into(), detail: String::new() }
    }
    pub fn because(message: impl Into<String>, detail: impl fmt::Display) -> Self {
        Self { code: Code::Failed, message: message.into(), detail: detail.to_string() }
    }
}
impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)?;
        if !self.detail.is_empty() { write!(f, " ({})", self.detail)?; }
        Ok(())
    }
}

/// Adds a plain sentence to a technical error.
pub trait Explain<T> {
    fn explain(self, message: &str) -> Outcome<T>;
}
impl<T, E: fmt::Display> Explain<T> for Result<T, E> {
    fn explain(self, message: &str) -> Outcome<T> {
        self.map_err(|e| Fail::because(message, e))
    }
}
impl std::error::Error for Fail {}
