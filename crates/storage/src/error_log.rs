//! `errors.log`: every problem the streamer was shown, with the time, so it can be sent along
//! when something goes wrong. Next to the settings, one line per problem, UTC times.
//!
//! The file never grows past [`MAX_BYTES`]: when it would, it becomes `errors.old.log` and a
//! new one starts, so at most two files are kept. Writing the log never fails the app.

use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use sorteo_core::models::Millis;

pub const FILE: &str = "errors.log";
pub const OLD_FILE: &str = "errors.old.log";
/// Size at which the log is rotated.
pub const MAX_BYTES: u64 = 256 * 1024;
/// Problems kept in memory for the status bar.
pub const RECENT: usize = 20;

/// One logged problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub at: Millis,
    pub message: String,
}

/// Appends problems to `errors.log` and remembers the latest ones.
#[derive(Debug)]
pub struct ErrorLog {
    dir: PathBuf,
    recent: Mutex<VecDeque<LogEntry>>,
}

impl ErrorLog {
    /// A log in `dir` (normally the settings folder). Nothing is written until a problem comes.
    #[must_use]
    pub fn open(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
            recent: Mutex::new(VecDeque::with_capacity(RECENT)),
        }
    }

    /// The log file's path.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.dir.join(FILE)
    }

    /// Logs `message` at `at`. Line breaks inside it are flattened so each problem is one line.
    pub fn record(&self, at: Millis, message: &str) {
        let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
        // The log is a help, never a new problem: a failed write is dropped.
        let _ = self.append(&format!("{} {message}\n", timestamp(at)));
        let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        if recent.len() == RECENT {
            recent.pop_back();
        }
        recent.push_front(LogEntry { at, message });
    }

    /// The latest problems of this session, newest first.
    #[must_use]
    pub fn recent(&self) -> Vec<LogEntry> {
        let recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        recent.iter().cloned().collect()
    }

    fn append(&self, line: &str) -> std::io::Result<()> {
        let path = self.path();
        let size = fs::metadata(&path).map_or(0, |m| m.len());
        if size + line.len() as u64 > MAX_BYTES {
            fs::rename(&path, self.dir.join(OLD_FILE))?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?
            .write_all(line.as_bytes())
    }
}

/// `2026-12-20T23:05:09Z` for Unix milliseconds (UTC, so it reads the same anywhere).
#[must_use]
pub fn timestamp(at: Millis) -> String {
    let secs = at.div_euclid(1000);
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_written_in_utc() {
        assert_eq!(timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp(1_797_808_509_000), "2026-12-20T23:15:09Z");
        assert_eq!(timestamp(951_782_400_000), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn problems_are_appended_one_per_line_and_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let log = ErrorLog::open(dir.path());
        log.record(0, "first");
        log.record(1000, "second\non two lines");
        let text = fs::read_to_string(log.path()).unwrap();
        assert_eq!(
            text,
            "1970-01-01T00:00:00Z first\n1970-01-01T00:00:01Z second on two lines\n"
        );
        let recent: Vec<_> = log.recent().into_iter().map(|e| e.message).collect();
        assert_eq!(recent, ["second on two lines", "first"]);
    }

    #[test]
    fn a_full_log_is_rotated_and_memory_stays_small() {
        let dir = tempfile::tempdir().unwrap();
        let log = ErrorLog::open(dir.path());
        let line = "x".repeat(1000);
        for _ in 0..300 {
            log.record(0, &line);
        }
        assert!(fs::metadata(log.path()).unwrap().len() <= MAX_BYTES);
        assert!(dir.path().join(OLD_FILE).exists());
        assert_eq!(log.recent().len(), RECENT);
    }
}
