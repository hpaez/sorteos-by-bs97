//! Storage adapters.
//!
//! - [`JsonStore`]: JSON files in the app's data folder, the same files and format the C#
//!   version wrote.
//! - [`KeyringVault`]: the Twitch sign-in, in the OS credential store.
//!
//!
//! | Document  | File             |
//! |-----------|------------------|
//! | Settings  | `settings.json`  |
//! | Blacklist | `blacklist.json` |
//! | Manual    | `manual.json`    |
//! | History   | `history.json`   |
//!
//! Writes go to a temporary file first and then replace the old one, so a crash mid-write
//! never leaves a half-written document. A damaged file is renamed to `<file>.corrupt`
//! before its default replaces it, so nothing is lost silently.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use sorteo_core::models::{HistoryEntry, ManualUser};
use sorteo_core::settings::Settings;
use sorteo_core::storage::{Document, Loaded, SavedState, Store, StoreError, StoreErrorKind};

/// Folder name under `%AppData%`.
pub const APP_FOLDER: &str = "SorteosByBS97";
/// Folder used by version 1 ("BS97 Sorteos"), copied over on first run.
pub const LEGACY_FOLDER: &str = "BS97Sorteos";

pub mod error_log;
mod vault;

pub use error_log::ErrorLog;
pub use vault::KeyringVault;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

/// [`Store`] backed by JSON files in one folder.
#[derive(Debug, Clone)]
pub struct JsonStore {
    dir: PathBuf,
}

impl JsonStore {
    /// Uses `dir`, creating it if needed.
    ///
    /// # Errors
    ///
    /// The folder can't be created.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Uses `%AppData%\SorteosByBS97` (or the platform's config folder), bringing over the
    /// version 1 folder the first time.
    ///
    /// # Errors
    ///
    /// No config folder is known, or it can't be created.
    pub fn open_default() -> io::Result<Self> {
        let base = config_base()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no config folder"))?;
        Self::open(prepare_folder(&base))
    }

    /// The folder holding the files.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, doc: Document) -> PathBuf {
        self.dir.join(file_name(doc))
    }

    /// Reads one document: `Ok(None)` when it doesn't exist yet.
    fn read<T: DeserializeOwned>(&self, doc: Document) -> Result<Option<T>, StoreError> {
        let path = self.path(doc);
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(error(doc, StoreErrorKind::Unreadable)),
        };
        // .NET's File.WriteAllText(…, Encoding.UTF8) starts the file with a BOM.
        let json = bytes.strip_prefix(UTF8_BOM).unwrap_or(&bytes);
        serde_json::from_slice(json).map(Some).map_err(|_| {
            // Best effort: if even the rename fails, the next save overwrites it.
            let _ = fs::rename(&path, path.with_extension("json.corrupt"));
            error(doc, StoreErrorKind::Corrupt)
        })
    }

    /// Replaces `slot` with the stored document, if there is a valid one.
    fn load_into<T: DeserializeOwned>(
        &self,
        doc: Document,
        slot: &mut T,
        errors: &mut Vec<StoreError>,
    ) {
        match self.read(doc) {
            Ok(Some(value)) => *slot = value,
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }

    fn write<T: Serialize + ?Sized>(&self, doc: Document, value: &T) -> Result<(), StoreError> {
        let path = self.path(doc);
        write_atomically(&path, value).map_err(|_| error(doc, StoreErrorKind::Unwritable))
    }
}

impl Store for JsonStore {
    fn load(&self) -> Loaded {
        let mut state = SavedState::default();
        let mut errors = Vec::new();
        self.load_into(Document::Settings, &mut state.settings, &mut errors);
        self.load_into(Document::Blacklist, &mut state.blacklist, &mut errors);
        self.load_into(Document::Manual, &mut state.manual, &mut errors);
        self.load_into(Document::History, &mut state.history, &mut errors);
        state.settings.normalize();
        Loaded { state, errors }
    }

    fn save_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        self.write(Document::Settings, settings)
    }

    fn save_blacklist(&self, blacklist: &[String]) -> Result<(), StoreError> {
        let mut sorted = blacklist.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        self.write(Document::Blacklist, &sorted)
    }

    fn save_manual(&self, manual: &[ManualUser]) -> Result<(), StoreError> {
        self.write(Document::Manual, manual)
    }

    fn save_history(&self, history: &[HistoryEntry]) -> Result<(), StoreError> {
        self.write(Document::History, history)
    }
}

fn file_name(doc: Document) -> &'static str {
    match doc {
        Document::Settings => "settings.json",
        Document::Blacklist => "blacklist.json",
        Document::Manual => "manual.json",
        Document::History => "history.json",
    }
}

fn error(document: Document, kind: StoreErrorKind) -> StoreError {
    StoreError { document, kind }
}

/// Writes `value` next to `path`, flushes it to disk and then swaps it in.
fn write_atomically<T: Serialize + ?Sized>(path: &Path, value: &T) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp)?;
    serde_json::to_writer(&mut file, value)?;
    file.flush()?;
    file.sync_all()?;
    drop(file);
    // On Windows, std's rename replaces an existing file (MoveFileEx with REPLACE_EXISTING).
    fs::rename(&tmp, path)
}

/// `%AppData%` on Windows; `$XDG_CONFIG_HOME` or `~/.config` elsewhere.
fn config_base() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    }
}

/// The app folder under `base`. On first run, copies the version 1 folder's files into it;
/// if that fails the app simply starts with defaults, like the C# version.
fn prepare_folder(base: &Path) -> PathBuf {
    let dir = base.join(APP_FOLDER);
    let legacy = base.join(LEGACY_FOLDER);
    if !dir.exists() && legacy.is_dir() {
        let _ = copy_files(&legacy, &dir);
    }
    dir
}

fn copy_files(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
