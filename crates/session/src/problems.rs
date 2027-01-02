//! Problems shown to the streamer: written to `errors.log` and announced to the window, so the
//! status bar can show the latest one and open the log.

use std::sync::OnceLock;

use serde::Serialize;
use sorteo_core::clock::{Clock, SystemClock};
use sorteo_storage::ErrorLog;
use sorteo_storage::error_log::LogEntry;

type Notify = Box<dyn Fn(&str) + Send + Sync>;

/// Records problems; without a log (tests) it only passes messages through.
#[derive(Default)]
pub struct Problems {
    log: Option<ErrorLog>,
    notify: OnceLock<Notify>,
}

/// A logged problem as the window receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    /// Unix milliseconds.
    pub at: i64,
    pub message: String,
}

impl From<LogEntry> for Problem {
    fn from(entry: LogEntry) -> Self {
        Self {
            at: entry.at,
            message: entry.message,
        }
    }
}

impl Problems {
    #[must_use]
    pub fn with_log(log: ErrorLog) -> Self {
        Self {
            log: Some(log),
            notify: OnceLock::new(),
        }
    }

    /// Who hears about new problems (the window). Set once, when the window exists.
    pub fn on_problem(&self, notify: impl Fn(&str) + Send + Sync + 'static) {
        let _ = self.notify.set(Box::new(notify));
    }

    /// Logs a (translated) message and hands it back, to return it to the window.
    pub fn report(&self, message: String) -> String {
        if let Some(log) = &self.log {
            log.record(SystemClock.now(), &message);
        }
        if let Some(notify) = self.notify.get() {
            notify(&message);
        }
        message
    }

    /// The latest problems of this session, newest first.
    #[must_use]
    pub fn recent(&self) -> Vec<Problem> {
        self.log
            .as_ref()
            .map(|log| log.recent().into_iter().map(Problem::from).collect())
            .unwrap_or_default()
    }

    /// Where `errors.log` is, if there is one.
    #[must_use]
    pub fn log_path(&self) -> Option<std::path::PathBuf> {
        self.log.as_ref().map(ErrorLog::path)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[test]
    fn reported_problems_are_logged_announced_and_passed_back() {
        let dir = tempfile::tempdir().unwrap();
        let problems = Problems::with_log(ErrorLog::open(dir.path()));
        let heard = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&heard);
        problems.on_problem(move |m| sink.lock().unwrap().push(m.to_owned()));

        assert_eq!(problems.report("Couldn't save".into()), "Couldn't save");
        assert_eq!(*heard.lock().unwrap(), ["Couldn't save"]);
        assert_eq!(problems.recent()[0].message, "Couldn't save");
        let text = std::fs::read_to_string(problems.log_path().unwrap()).unwrap();
        assert!(text.ends_with(" Couldn't save\n"));
    }

    #[test]
    fn without_a_log_messages_still_pass_through() {
        let problems = Problems::default();
        assert_eq!(problems.report("x".into()), "x");
        assert!(problems.recent().is_empty() && problems.log_path().is_none());
    }
}
