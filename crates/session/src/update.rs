//! When an update may restart the app.

use sorteo_core::storage::Store;

use crate::chests::Chests;
use crate::state::AppState;

/// Whether restarting now would lose a giveaway or the list of chests still to be gifted.
pub fn busy<S: Store>(state: &AppState<S>, chests: &Chests) -> bool {
    chests.pending() || state.with_giveaway(|g| g.in_progress())
}

#[cfg(test)]
mod tests {
    use sorteo_core::chests::{ChestPool, ChestWinner};
    use sorteo_core::giveaway::Giveaway;
    use sorteo_storage::JsonStore;

    use super::*;

    #[test]
    fn a_giveaway_or_chests_to_gift_hold_the_update_back() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::load(JsonStore::open(dir.path()).unwrap(), None);
        let chests = Chests::default();
        assert!(!busy(&state, &chests));

        state.play(Giveaway::close_entries).unwrap();
        assert!(busy(&state, &chests));
        state.play(Giveaway::reopen_entries).unwrap();
        assert!(!busy(&state, &chests));

        let ana = ChestWinner {
            login: "ana".into(),
            display: "Ana".into(),
            color: String::new(),
            chests: 2,
            given: false,
        };
        chests.replace(ChestPool::Everyone, vec![ana]);
        assert!(busy(&state, &chests));
        chests.mark_given("ana", true);
        assert!(!busy(&state, &chests));
    }
}
