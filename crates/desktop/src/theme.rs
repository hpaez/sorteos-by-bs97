//! The app's colours (the same palettes as `app/src/app.css`) and which one is in use: the
//! streamer's choice, or Windows' light or dark mode.

use std::rc::Rc;

use gpui_kit::component::{Theme, ThemeMode, ThemeSet};
use gpui_kit::{App, Window};
use sorteo_core::settings;

const PALETTES: &str = include_str!("theme.json");

/// Puts the app's palettes in place of the library's.
pub fn init(cx: &mut App) {
    let set: ThemeSet = serde_json::from_str(PALETTES).expect("the bundled theme parses");
    for config in set.themes {
        let config = Rc::new(config);
        let theme = Theme::global_mut(cx);
        if config.mode.is_dark() {
            theme.dark_theme = config;
        } else {
            theme.light_theme = config;
        }
    }
}

/// Applies the choice; `None` follows the system, as the window sees it now.
pub fn apply(choice: Option<settings::Theme>, window: &mut Window, cx: &mut App) {
    match choice {
        Some(settings::Theme::Dark) => Theme::change(ThemeMode::Dark, Some(window), cx),
        Some(settings::Theme::Light) => Theme::change(ThemeMode::Light, Some(window), cx),
        None => Theme::change(window.appearance(), Some(window), cx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_dark_and_a_light_palette() {
        let set: ThemeSet = serde_json::from_str(PALETTES).unwrap();
        let mut modes: Vec<bool> = set.themes.iter().map(|t| t.mode.is_dark()).collect();
        modes.sort_unstable();
        assert_eq!(modes, [false, true]);
    }
}
