//! WinThemr Setup. Without options it opens a window; `--silent` works without one.
#![windows_subsystem = "windows"]

#[cfg(windows)]
mod commands;
#[cfg(windows)]
mod plain;
#[cfg(windows)]
mod silent;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    use winthemr_setup_core::{cleanup, cli, error::Code, log, paths, system};
    let args = match cli::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(fail) => {
            system::use_parent_console();
            eprintln!("{}", fail.message);
            std::process::exit(fail.code as i32);
        }
    };
    if args.help {
        system::use_parent_console();
        println!("{}", cli::HELP);
        return;
    }
    if !system::claim_single_instance() {
        if !args.silent { system::message("WinThemr Setup is already open."); }
        std::process::exit(Code::AlreadyRunning as i32);
    }
    // An uninstall must not write into the data folder that it is about to tidy.
    let log_file = if args.uninstall { std::env::temp_dir().join("WinThemr-uninstall.log") } else { paths::data_dir().join("logs").join("setup.log") };
    if args.demo.is_none() { log::open(args.log.clone().unwrap_or(log_file)); }

    // Nobody needs the log of an uninstall that worked.
    let temporary_log = args.uninstall && args.log.is_none();
    let code = if args.silent { silent::run(&args) } else { window::run(args) };
    log::line(format!("exit code {code}"));
    if temporary_log && code == 0 { if let Some(file) = log::close() { let _ = std::fs::remove_file(file); } }
    cleanup::after_exit();
    std::process::exit(code);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("WinThemr Setup only works on Windows.");
}
