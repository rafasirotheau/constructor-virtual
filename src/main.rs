use std::path::PathBuf;

use constructor_virtual::debug_log;
use constructor_virtual::i18n::{self, Language};
use constructor_virtual::ui::ConstructorApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    // Optional opt-in debug logging: `--debug`, `--log-file <path>`, or `CONSTRUCTOR_DEBUG=1`.
    // Note: Positional file args remain ignored per CLONE_SPEC.md §4.1.
    let mut debug_enabled = std::env::var("CONSTRUCTOR_DEBUG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let mut log_file: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--debug" => {
                debug_enabled = true;
            }
            "--log-file" => {
                debug_enabled = true;
                if let Some(p) = args.next() {
                    log_file = Some(PathBuf::from(p));
                }
            }
            _ => {}
        }
    }

    if debug_enabled {
        let path = log_file.unwrap_or_else(|| PathBuf::from("constructor-debug.log"));
        if let Err(err) = debug_log::init(Some(&path), true) {
            eprintln!("Warning: {err}");
            let _ = debug_log::init(None, true);
        } else {
            debug_log::log_line("INIT", &format!("Logging to {}", path.display()));
        }
    }

    let initial_title = i18n::tr(Language::default()).app_title;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(initial_title)
            .with_inner_size([1024.0, 740.0])
            .with_position([0.0, 0.0]),
        ..Default::default()
    };

    let res = eframe::run_native(
        initial_title,
        options,
        Box::new(|_cc| Ok(Box::new(ConstructorApp::default()))),
    );
    if let Err(ref e) = res {
        debug_log::log_line("ERROR", &format!("eframe exited with error: {e}"));
    }
    res
}
