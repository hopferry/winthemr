//! What happens on a PC without WebView2, which the setup window needs.
use winthemr_setup_core::{cli::Args, error::Code, system, uninstall};

const DOWNLOAD: &str = "https://developer.microsoft.com/microsoft-edge/webview2/#download-section";

pub fn run(args: &Args) -> i32 {
    if !args.uninstall {
        let open = system::ask("WinThemr needs Microsoft Edge WebView2, and this PC doesn't have it.\n\nIt is a free part of Windows from Microsoft. Open the download page now? Choose \"Evergreen Bootstrapper\", then start WinThemr Setup again.");
        if open { system::open_link(DOWNLOAD); }
        return Code::Failed as i32;
    }
    let Some(dir) = uninstall::find() else { system::message("WinThemr isn't installed."); return Code::Failed as i32 };
    if !system::ask("Remove WinThemr?\n\nYour desktop goes back to how it was. Your themes are kept.") { return Code::Failed as i32; }
    match uninstall::run(&uninstall::Options { dir, remove_data: false }, &|_| ()) {
        Ok(removed) => {
            let text = if removed.notes.is_empty() { "WinThemr is gone and your desktop is back.".into() } else { format!("WinThemr is gone.\n\n{}", removed.notes.join("\n")) };
            system::message(&text);
            removed.exit_code
        }
        Err(fail) => { system::message(&fail.message); fail.code as i32 }
    }
}
