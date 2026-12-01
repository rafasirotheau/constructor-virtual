use std::backtrace::Backtrace;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

struct DebugLogger {
    file: Mutex<Option<File>>,
    to_stderr: bool,
}

static LOGGER: OnceLock<DebugLogger> = OnceLock::new();

/// Initialize optional debug logging + panic hook.
/// When not called, `log_line` is a fast no-op and performs zero file I/O.
pub fn init(log_path: Option<&Path>, to_stderr: bool) -> Result<(), String> {
    let file = match log_path {
        Some(p) => {
            let f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
                .map_err(|e| format!("Failed to open log file {}: {}", p.display(), e))?;
            Some(f)
        }
        None => None,
    };

    let _ = LOGGER.set(DebugLogger {
        file: Mutex::new(file),
        to_stderr,
    });

    // Install panic hook to capture panics + full backtrace to the log file
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = Backtrace::force_capture();
        log_line("PANIC", &format!("{info}\nBacktrace:\n{bt}"));
        prev_hook(info);
    }));

    log_line(
        "INIT",
        "Constructor Virtual 0.9.7 (Rust) debug mode enabled",
    );
    Ok(())
}

pub fn is_enabled() -> bool {
    LOGGER.get().is_some()
}

pub fn log_line(tag: &str, msg: &str) {
    let Some(logger) = LOGGER.get() else {
        return;
    };
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("[{secs}][{tag}] {msg}\n");
    if logger.to_stderr {
        eprint!("{line}");
    }
    if let Ok(mut guard) = logger.file.lock() {
        if let Some(f) = guard.as_mut() {
            let _ = f.write_all(line.as_bytes());
            let _ = f.flush();
        }
    }
}
