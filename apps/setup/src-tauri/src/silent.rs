//! `--silent`: for tests and package managers. Prints to the calling console.
use winthemr_setup_core::{cli::Args, error::Code, install, log, looks, manifest, paths, payload::Payload, process, resource, system, uninstall, Fail, Outcome};

pub fn run(args: &Args) -> i32 {
    system::use_parent_console();
    let result = if args.uninstall { remove(args) } else { add(args).map(|notes| (notes, 0)) };
    if args.open_studio && !args.uninstall { open_studio(); }
    match result {
        Ok((notes, code)) => { notes.iter().for_each(|n| println!("{n}")); code }
        Err(fail) => {
            log::line(format!("error: {fail}"));
            eprintln!("{}", fail.message);
            fail.code as i32
        }
    }
}

/// The new version, or after a failure the old one, which is still there.
fn open_studio() {
    let Some(current) = install::current() else { return };
    if let Err(e) = process::start(&current.dir.join(manifest::STUDIO), &[]) { log::line(format!("studio didn't start: {e}")); }
}

fn add(args: &Args) -> Outcome<Vec<String>> {
    let bytes = resource::embedded().ok_or_else(|| Fail::new(Code::Failed, "This copy of setup has no program files in it."))?;
    let payload = Payload::parse(bytes)?;
    if let Some(id) = args.theme.as_deref().filter(|id| looks::find(id).is_none()) {
        return Err(Fail::new(Code::BadArguments, format!("There is no built-in look called \"{id}\".")));
    }
    let current = install::current();
    let dir = match &args.dir {
        Some(dir) => std::path::absolute(dir).map_err(|e| Fail::because("That folder name doesn't work.", e))?,
        None => current.as_ref().map_or_else(paths::default_program_dir, |c| c.dir.clone()),
    };
    let options = install::Options {
        dir,
        theme: args.theme.clone(),
        // An upgrade keeps what the person chose before.
        autostart: args.autostart || current.as_ref().is_some_and(|c| c.autostart),
        desktop_shortcut: args.desktop_shortcut || current.as_ref().is_some_and(|c| c.desktop_shortcut),
        allow_downgrade: args.allow_downgrade,
        fail_at: args.fail_at.clone(),
    };
    install::run(&options, &payload, &|_| ())
}

fn remove(args: &Args) -> Outcome<(Vec<String>, i32)> {
    let dir = args.dir.clone().or_else(uninstall::find).ok_or_else(|| Fail::new(Code::Failed, "WinThemr isn't installed."))?;
    uninstall::run(&uninstall::Options { dir, remove_data: args.remove_data }, &|_| ()).map(|r| (r.notes, r.exit_code))
}
