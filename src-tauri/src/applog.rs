//! A plain-text log of what the app did (downloads, the downloader's own output, errors), so a
//! problem can be looked at afterwards: Settings → Troubleshooting → Show log. It stays on this
//! computer and holds no passwords or cookies; it does hold the links you opened.

use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::State;

use crate::state::AppState;

/// Past this size the log starts over (the previous one is kept as `fillerncut.1.log`).
const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// What "Show log" returns at most: the newest part.
const SHOW_BYTES: usize = 400 * 1024;

pub struct AppLog {
    path: PathBuf,
    lock: Mutex<()>,
}

impl AppLog {
    pub fn new(dir: &Path) -> AppLog {
        let _ = std::fs::create_dir_all(dir);
        AppLog {
            path: dir.join("fillerncut.log"),
            lock: Mutex::new(()),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Add an entry. Lines after the first are indented, so every entry starts with its time.
    pub fn write(&self, area: &str, message: &str) {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if std::fs::metadata(&self.path).is_ok_and(|m| m.len() > MAX_BYTES) {
            let _ = std::fs::rename(&self.path, self.path.with_extension("1.log"));
        }
        let time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let mut lines = message.trim_end().lines();
        let mut text = format!("{time} [{area}] {}\n", lines.next().unwrap_or(""));
        for line in lines {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = f.write_all(text.as_bytes());
        }
    }

    /// The newest part of the log, starting at a whole line.
    pub fn tail(&self) -> String {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let bytes = std::fs::read(&self.path).unwrap_or_default();
        if bytes.len() <= SHOW_BYTES {
            return String::from_utf8_lossy(&bytes).into_owned();
        }
        let cut = &bytes[bytes.len() - SHOW_BYTES..];
        let start = cut.iter().position(|b| *b == b'\n').map(|i| i + 1).unwrap_or(0);
        String::from_utf8_lossy(&cut[start..]).into_owned()
    }

    pub fn clear(&self) {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(self.path.with_extension("1.log"));
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogView {
    text: String,
    path: String,
}

#[tauri::command]
pub fn log_read(state: State<'_, AppState>) -> LogView {
    LogView {
        text: state.log.tail(),
        path: state.log.path().to_string_lossy().into_owned(),
    }
}

#[tauri::command]
pub fn log_clear(state: State<'_, AppState>) {
    state.log.clear();
    state.log.write(
        "app",
        &format!("Log cleared (FillernCut {})", env!("CARGO_PKG_VERSION")),
    );
}

/// Something the page wants on record (an error it showed). Kept short.
#[tauri::command]
pub fn log_note(state: State<'_, AppState>, area: String, message: String) {
    let area: String = area
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(20)
        .collect();
    let message: String = message.chars().take(4000).collect();
    state
        .log
        .write(if area.is_empty() { "page" } else { &area }, &message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_timed_indented_and_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let log = AppLog::new(&dir.path().join("logs"));
        log.write("download", "first line\nsecond line\n");
        log.write("app", "one");
        let text = log.tail();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert!(lines[0].ends_with("[download] first line"), "{text}");
        assert_eq!(lines[1], "    second line");
        assert!(lines[2].ends_with("[app] one"));
        log.clear();
        assert_eq!(log.tail(), "");
    }

    #[test]
    fn a_big_log_starts_over_and_shows_only_its_newest_part() {
        let dir = tempfile::tempdir().unwrap();
        let log = AppLog::new(dir.path());
        let line = "x".repeat(1000);
        for _ in 0..2200 {
            log.write("big", &line);
        }
        assert!(
            dir.path().join("fillerncut.1.log").exists(),
            "the old log is kept once"
        );
        assert!(std::fs::metadata(log.path()).unwrap().len() < MAX_BYTES);
        let shown = log.tail();
        assert!(shown.len() <= SHOW_BYTES);
        assert!(shown.starts_with("20"), "starts at a whole entry");
    }
}
