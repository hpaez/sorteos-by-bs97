use std::sync::Arc;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, TestAppContext};
use sorteo_session::state::AppState;
use sorteo_storage::JsonStore;

use super::Shell;
use crate::page::Page;
use crate::theme;

/// Drawing a label that a language lacks fails a debug assertion, so this also checks them.
#[gpui_kit::test]
fn the_menu_opens_every_page_in_both_languages(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let state = Arc::new(AppState::load(JsonStore::open(dir.path()).unwrap(), None));
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::init(cx);
    });
    let window = cx.add_window({
        let state = Arc::clone(&state);
        move |window, cx| Shell::new(state, window, cx)
    });

    for language in [
        sorteo_core::settings::Language::Es,
        sorteo_core::settings::Language::En,
    ] {
        state.set_language(Some(language)).unwrap();
        for page in Page::ALL {
            cx.update_window(window.into(), |_, window, cx| {
                window.render_frame(cx);
                window.click(page.label_id(), cx);
                window.render_frame(cx);
            })
            .unwrap();
            let shown = window.update(cx, |shell, _, _| shell.page).unwrap();
            assert_eq!(shown, page);
        }
    }
}
