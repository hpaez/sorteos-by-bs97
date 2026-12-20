//! [`CredentialVault`] backed by the operating system's credential store
//! (Windows Credential Manager in the shipped app).
//!
//! The sign-in is one entry, service `SorteosByBS97`, user `twitch`, holding the
//! [`Credentials`] as JSON. Windows encrypts it for the signed-in Windows user.

use std::sync::Arc;

use keyring_core::{CredentialStore, Entry, Error};
use sorteo_core::credentials::{CredentialVault, Credentials, VaultError};

/// Service name of the entry, as shown in Credential Manager.
pub const SERVICE: &str = "SorteosByBS97";
/// User name of the entry.
pub const ACCOUNT: &str = "twitch";

/// The sign-in vault.
#[derive(Debug, Clone)]
pub struct KeyringVault {
    store: Arc<CredentialStore>,
}

impl KeyringVault {
    /// Uses Windows Credential Manager.
    ///
    /// # Errors
    ///
    /// [`VaultError::Unavailable`] if it can't be opened.
    #[cfg(windows)]
    pub fn windows() -> Result<Self, VaultError> {
        let store =
            windows_native_keyring_store::Store::new().map_err(|_| VaultError::Unavailable)?;
        Ok(Self::with_store(store))
    }

    /// Windows Credential Manager on Windows; elsewhere (development only) an in-memory store
    /// that forgets the sign-in when the app closes.
    ///
    /// # Errors
    ///
    /// [`VaultError::Unavailable`] if the store can't be opened.
    pub fn for_platform() -> Result<Self, VaultError> {
        #[cfg(windows)]
        return Self::windows();
        #[cfg(not(windows))]
        Self::in_memory()
    }

    /// An in-memory store that forgets the sign-in when the app closes: for development
    /// outside Windows, and as a fallback when Credential Manager can't be opened.
    ///
    /// # Errors
    ///
    /// [`VaultError::Unavailable`] if even that can't be created.
    pub fn in_memory() -> Result<Self, VaultError> {
        keyring_core::mock::Store::new()
            .map(|store| Self::with_store(store))
            .map_err(|_| VaultError::Unavailable)
    }

    /// Uses any keyring store (tests use the in-memory mock).
    #[must_use]
    pub fn with_store(store: Arc<CredentialStore>) -> Self {
        Self { store }
    }

    fn entry(&self) -> Result<Entry, VaultError> {
        Entry::new_in_store(&self.store, SERVICE, ACCOUNT).map_err(|_| VaultError::Unavailable)
    }
}

impl CredentialVault for KeyringVault {
    fn load(&self) -> Result<Option<Credentials>, VaultError> {
        let entry = self.entry()?;
        let json = match entry.get_password() {
            Ok(json) => json,
            Err(Error::NoEntry) => return Ok(None),
            Err(Error::BadEncoding(_)) => return Err(discard(&entry)),
            Err(_) => return Err(VaultError::Unavailable),
        };
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|_| discard(&entry))
    }

    fn save(&self, credentials: &Credentials) -> Result<(), VaultError> {
        let json = serde_json::to_string(credentials).map_err(|_| VaultError::Unavailable)?;
        self.entry()?
            .set_password(&json)
            .map_err(|_| VaultError::Unavailable)
    }

    fn clear(&self) -> Result<(), VaultError> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(VaultError::Unavailable),
        }
    }
}

/// Removes an unreadable entry so the next start asks to sign in instead of failing again.
fn discard(entry: &Entry) -> VaultError {
    let _ = entry.delete_credential();
    VaultError::Corrupt
}

#[cfg(test)]
mod tests {
    use keyring_core::mock;

    use super::*;

    fn vault() -> KeyringVault {
        KeyringVault::with_store(mock::Store::new().unwrap())
    }

    fn sample() -> Credentials {
        Credentials {
            user_id: "1".into(),
            login: "bassote97".into(),
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: 10_000,
            scopes: vec!["user:read:chat".into(), "channel:bot".into()],
        }
    }

    #[test]
    fn save_load_and_sign_out() {
        let v = vault();
        assert_eq!(v.load(), Ok(None));
        v.save(&sample()).unwrap();
        assert_eq!(v.load(), Ok(Some(sample())));
        let mut renewed = sample();
        renewed.access_token = "a2".into();
        v.save(&renewed).unwrap();
        assert_eq!(v.load().unwrap().unwrap().access_token, "a2");
        v.clear().unwrap();
        assert_eq!(v.load(), Ok(None));
        assert_eq!(v.clear(), Ok(()), "signing out twice is fine");
    }

    #[test]
    fn a_damaged_entry_is_removed() {
        let v = vault();
        v.entry().unwrap().set_password("{ not json").unwrap();
        assert_eq!(v.load(), Err(VaultError::Corrupt));
        assert_eq!(v.load(), Ok(None));
    }

    #[test]
    fn store_failures_are_reported() {
        let v = vault();
        let entry = v.entry().unwrap();
        entry.set_password("{}").unwrap();
        let cred: &mock::Cred = entry.as_any().downcast_ref().unwrap();
        cred.set_error(Error::NoStorageAccess(Box::new(std::io::Error::other(
            "locked",
        ))));
        assert_eq!(v.load(), Err(VaultError::Unavailable));
    }
}
