use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use chrono::Local;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::time::ChronoLocal;

use crate::paths;

const LOG_DIR_NAME: &str = "logs";
const LOG_TOTAL_MAX_BYTES: u64 = 80 * 1024 * 1024;
const LOG_TOTAL_TARGET_BYTES: u64 = 60 * 1024 * 1024;
const LOG_MAX_FILES: usize = 60;
const LOG_TARGET_FILES: usize = 45;
const LOG_MAX_AGE_DAYS: u64 = 14;

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();
static ACTIVE_LOG_FILE: OnceLock<PathBuf> = OnceLock::new();

pub fn init() -> anyhow::Result<PathBuf> {
    let logs_dir = paths::data_root().join(LOG_DIR_NAME);
    fs::create_dir_all(&logs_dir)?;
    cleanup_old_logs(&logs_dir)?;

    let filename = format!(
        "runtime-{}-{}.log",
        Local::now().format("%Y%m%d-%H%M%S"),
        std::process::id()
    );
    let log_file = logs_dir.join(filename);
    ACTIVE_LOG_FILE.set(log_file.clone()).ok();

    let file_appender = tracing_appender::rolling::never(&logs_dir, log_file_name(&log_file));
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let _ = LOG_GUARD.set(guard);

    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_string()))
        .with_target(true)
        .with_line_number(true)
        .with_thread_ids(true)
        .try_init()
        .ok();

    install_panic_hook();
    tracing::info!(
        "logger initialized, data_root={}, log_file={}",
        paths::data_root().display(),
        log_file.display()
    );
    Ok(log_file)
}

pub fn log_error(message: &str) {
    tracing::error!("{message}");
}

pub fn log_action(kind: &str, detail: &str) {
    tracing::info!("[action:{kind}] {detail}");
}

fn cleanup_old_logs(logs_dir: &Path) -> anyhow::Result<()> {
    let mut entries: Vec<(PathBuf, std::time::SystemTime, u64)> = Vec::new();
    for entry in fs::read_dir(logs_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("log") {
            continue;
        }
        let meta = entry.metadata()?;
        let modified = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        entries.push((path, modified, meta.len()));
    }
    entries.sort_by_key(|(_, modified, _)| *modified);

    // First pass: always delete expired logs by age.
    let now = std::time::SystemTime::now();
    for (path, modified, _) in &entries {
        if is_expired(*modified, now) {
            let _ = fs::remove_file(path);
        }
    }

    // Re-scan after age cleanup, then enforce both count and size limits.
    let mut kept: Vec<(PathBuf, std::time::SystemTime, u64)> = Vec::new();
    for entry in fs::read_dir(logs_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("log") {
            continue;
        }
        let meta = entry.metadata()?;
        let modified = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        kept.push((path, modified, meta.len()));
    }
    kept.sort_by_key(|(_, modified, _)| *modified);

    let mut total: u64 = kept.iter().map(|(_, _, len)| *len).sum();
    let mut count = kept.len();
    if total <= LOG_TOTAL_MAX_BYTES && count <= LOG_MAX_FILES {
        return Ok(());
    }
    for (path, _, len) in kept {
        if total <= LOG_TOTAL_TARGET_BYTES && count <= LOG_TARGET_FILES {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
            count = count.saturating_sub(1);
        }
    }
    Ok(())
}

fn is_expired(modified: std::time::SystemTime, now: std::time::SystemTime) -> bool {
    let Ok(age) = now.duration_since(modified) else {
        return false;
    };
    age >= std::time::Duration::from_secs(60 * 60 * 24 * LOG_MAX_AGE_DAYS)
}

fn install_panic_hook() {
    let old_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = Backtrace::force_capture();
        let msg = format!("panic: {info}\nbacktrace:\n{bt}");
        tracing::error!("{msg}");
        if let Some(path) = ACTIVE_LOG_FILE.get() {
            append_fallback(path, &msg);
        }
        old_hook(info);
    }));
}

fn append_fallback(path: &Path, msg: &str) {
    let mut line = String::new();
    line.push_str(&Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string());
    line.push_str(" [PANIC] ");
    line.push_str(msg);
    line.push('\n');
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn log_file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("runtime.log")
        .to_string()
}

