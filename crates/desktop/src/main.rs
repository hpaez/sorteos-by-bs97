//! The GPUI app: builds the adapters, hands them to the engine and opens the window.
//!
//! It is being built next to the Tauri app (`app/`), which is still the one that is released.

// No console window behind the app in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// GPUI code is written against its glob import.
#![allow(clippy::wildcard_imports)]

mod assets;
mod page;
mod shell;
mod theme;

use std::sync::Arc;

use gpui_kit::*;
use sorteo_session::problems::Problems;
use sorteo_session::state::AppState;
use sorteo_storage::{ErrorLog, JsonStore};

use crate::shell::Shell;

const TITLE: &str = "Sorteos by BS97";

fn main() {
    let store = JsonStore::open_default().expect("the settings folder in %AppData% is usable");
    let log = ErrorLog::open(store.dir());
    let state = Arc::new(
        AppState::load(store, sorteo_i18n::system_locale()).with_problems(Problems::with_log(log)),
    );
    for problem in state.load_errors() {
        state.report(state.translator().store_error(*problem));
    }

    gpui_kit::application()
        .with_assets(assets::AppAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1280.), px(800.)), cx)),
                window_min_size: Some(size(px(960.), px(600.))),
                titlebar: Some(TitlebarOptions {
                    title: Some(TITLE.into()),
                    ..TitlebarOptions::default()
                }),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| Shell::new(state, window, cx))
            })
            .detach_and_log_err(cx);
        });
}
