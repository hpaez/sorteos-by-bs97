//! New versions of the app, read from the `latest.json` of the newest GitHub release.
//!
//! The window asks once when it opens. Nothing is installed until the streamer says so, and
//! never while a giveaway is in progress, because installing restarts the app.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use sorteo_core::settings::Language;
use sorteo_core::update::UpdateError;
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(15);

/// The new version found, if any, kept until the streamer installs it.
#[derive(Default)]
pub struct Updates {
    found: Mutex<Option<Update>>,
}

/// A new version, as the window announces it.
#[derive(Debug, Serialize)]
pub struct NewVersion {
    version: String,
    /// What changed, one change per line.
    notes: String,
}

impl Updates {
    /// Looks for a newer version. Being offline isn't worth telling the streamer, so a failed
    /// check counts as nothing new. Development builds never look.
    pub async fn check(&self, app: &AppHandle, language: Language) -> Option<NewVersion> {
        if cfg!(debug_assertions) {
            return None;
        }
        let updater = app
            .updater_builder()
            .target(target(language))
            .timeout(CHECK_TIMEOUT)
            .build()
            .ok()?;
        let update = updater.check().await.ok()??;
        let new = NewVersion {
            version: update.version.clone(),
            notes: update.body.clone().unwrap_or_default(),
        };
        *self.found.lock().unwrap_or_else(PoisonError::into_inner) = Some(update);
        Some(new)
    }

    /// Downloads the version found, checks its signature and runs its installer, which closes
    /// the app and opens the new one. `busy` is asked again after the download, since a
    /// giveaway may have started meanwhile.
    ///
    /// # Errors
    ///
    /// A giveaway is in progress, or the download or the installer failed.
    pub async fn install(&self, busy: impl Fn() -> bool) -> Result<(), UpdateError> {
        let found = self
            .found
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let update = found.ok_or(UpdateError::Download)?;
        if busy() {
            return Err(UpdateError::GiveawayInProgress);
        }
        let installer = update
            .download(|_, _| (), || ())
            .await
            .map_err(|e| failure(&e))?;
        if busy() {
            return Err(UpdateError::GiveawayInProgress);
        }
        update.install(installer).map_err(|e| failure(&e))
    }
}

/// The installer to download: the one in the language the app is using. The names are the
/// ones `.github/scripts/update_manifest.py` writes.
fn target(language: Language) -> &'static str {
    match language {
        Language::En => "windows-x86_64-en-US",
        Language::Es => "windows-x86_64-es-ES",
    }
}

fn failure(error: &Error) -> UpdateError {
    match error {
        Error::Reqwest(_) | Error::Network(_) => UpdateError::Download,
        _ => UpdateError::Install,
    }
}
