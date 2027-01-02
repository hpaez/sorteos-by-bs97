//! The icons compiled into the app: the component library's own, plus the menu's.

use std::borrow::Cow;

use gpui_kit::assets::{Assets, icon_assets};
use gpui_kit::{AssetSource, SharedString};

icon_assets!(MenuIcons, [Gift, Package, SlidersVertical, RotateCcwClock]);

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        match MenuIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut found = Assets.list(path)?;
        found.extend(MenuIcons.list(path)?);
        Ok(found)
    }
}
