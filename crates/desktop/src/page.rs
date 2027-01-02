//! The window's pages, in menu order.

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::component::{Icon, IconName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Giveaway,
    Chests,
    Rules,
    Blacklist,
    History,
    Settings,
}

impl Page {
    pub const ALL: [Self; 6] = [
        Self::Giveaway,
        Self::Chests,
        Self::Rules,
        Self::Blacklist,
        Self::History,
        Self::Settings,
    ];

    /// The Fluent id of the page's name.
    pub fn label_id(self) -> &'static str {
        match self {
            Self::Giveaway => "nav-giveaway",
            Self::Chests => "nav-chests",
            Self::Rules => "nav-rules",
            Self::Blacklist => "nav-blacklist",
            Self::History => "nav-history",
            Self::Settings => "nav-settings",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Giveaway => Icon::new(Lucide::Gift),
            Self::Chests => Icon::new(Lucide::Package),
            Self::Rules => Icon::new(Lucide::SlidersVertical),
            Self::Blacklist => Icon::new(Lucide::Ban),
            Self::History => Icon::new(Lucide::RotateCcwClock),
            Self::Settings => Icon::new(IconName::Settings),
        }
    }
}
