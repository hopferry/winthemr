//! Command line of the setup exe.
use crate::{error::Code, Fail, Outcome};
use std::path::PathBuf;

pub const HELP: &str = "\
WinThemr Setup

  --silent                 Install without a window
    --dir <folder>         Where to install
    --theme <id>           First look to apply
    --autostart            Start WinThemr with Windows
    --desktop-shortcut     Add a shortcut to the desktop
    --allow-downgrade      Replace a newer version
    --open-studio          Open WinThemr afterwards, also when it failed
  --uninstall [--silent]   Put Windows back and remove WinThemr
    --remove-data          Also delete themes and settings
  --log <file>             Write the log there
  --help                   Show this text

Exit codes: 0 done, 1 failed and undone, 2 bad arguments, 3 newer version
installed, 4 WinThemr is still open, 5 disk full, 6 uninstalled but some files
are still in use, 7 setup is already running, 8 uninstalled but some Windows
settings could not be put back.";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Args {
    pub silent: bool,
    pub uninstall: bool,
    pub help: bool,
    pub dir: Option<PathBuf>,
    pub theme: Option<String>,
    pub autostart: bool,
    pub desktop_shortcut: bool,
    pub allow_downgrade: bool,
    /// For updates started from the studio, which has to close meanwhile.
    pub open_studio: bool,
    pub remove_data: bool,
    pub log: Option<PathBuf>,
    /// Tests only: stop at a named point ("files", "registry", or "crash").
    pub fail_at: Option<String>,
    /// Tests only: show one screen with sample data and change nothing.
    pub demo: Option<String>,
    /// Tests only: lets a script work the page through this debugging port.
    pub port: Option<u16>,
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Outcome<Args> {
    let mut out = Args::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) => (n.to_string(), Some(v.to_string())),
            None => (arg, None),
        };
        let mut value = || inline.clone().or_else(|| args.next()).filter(|v| !v.is_empty() && !v.starts_with("--"))
            .ok_or_else(|| Fail::new(Code::BadArguments, format!("{name} needs a value.")));
        match name.as_str() {
            "--silent" | "/S" => out.silent = true,
            "--uninstall" => out.uninstall = true,
            "--help" | "-h" | "/?" => out.help = true,
            "--autostart" => out.autostart = true,
            "--desktop-shortcut" => out.desktop_shortcut = true,
            "--allow-downgrade" => out.allow_downgrade = true,
            "--open-studio" => out.open_studio = true,
            "--remove-data" => out.remove_data = true,
            "--dir" => out.dir = Some(value()?.into()),
            "--theme" => out.theme = Some(value()?),
            "--log" => out.log = Some(value()?.into()),
            "--test-fail-at" => out.fail_at = Some(value()?),
            "--test-screen" => out.demo = Some(value()?),
            "--test-port" => out.port = value()?.parse().ok(),
            _ => return Err(Fail::new(Code::BadArguments, format!("Setup doesn't know the option {name}. Try --help."))),
        }
    }
    if out.remove_data && !out.uninstall {
        return Err(Fail::new(Code::BadArguments, "--remove-data only works together with --uninstall."));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(s: &str) -> Outcome<Args> { parse(s.split_whitespace().map(String::from)) }
    #[test]
    fn reads_options() {
        let a = p("--silent --dir D:/Apps --theme=aurora --autostart").unwrap();
        assert!(a.silent && a.autostart && !a.uninstall);
        assert_eq!((a.dir, a.theme.as_deref()), (Some("D:/Apps".into()), Some("aurora")));
        assert_eq!(p("").unwrap(), Args::default());
    }
    #[test]
    fn rejects_mistakes() {
        for bad in ["--dir", "--dir=", "--dir --silent", "--wat", "--silent --remove-data"] {
            assert_eq!(p(bad).unwrap_err().code, Code::BadArguments, "{bad}");
        }
    }
}
