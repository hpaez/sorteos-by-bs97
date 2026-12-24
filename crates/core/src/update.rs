//! Why a new version of the app wasn't installed.

/// The update stopped before the installer ran; the app goes on as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    /// Installing restarts the app, which would lose the giveaway in progress.
    GiveawayInProgress,
    /// The download failed.
    Download,
    /// The file isn't signed by us, or Windows didn't start the installer.
    Install,
}
