//! The participant list as the window shows it: everyone the engine knows, with their
//! status in words and their odds.

use serde::Serialize;
use sorteo_core::giveaway::Giveaway;
use sorteo_core::tickets;
use sorteo_i18n::Translator;

/// One person in the list.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "badges the window shows, one flag each"
)]
pub struct Row {
    pub login: String,
    pub display: String,
    /// Chat colour, `#rrggbb` or empty.
    pub color: String,
    pub sub: bool,
    pub moderator: bool,
    pub vip: bool,
    pub owner: bool,
    pub manual: bool,
    /// Why they are left out, in words; `None` if they take part.
    pub left_out: Option<String>,
    pub tickets: u32,
    /// Chance of winning a single draw, 0 to 1.
    pub chance: f64,
}

/// The whole list plus the counters above it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Participants {
    pub eligible: usize,
    pub tickets: u32,
    /// Everyone known: chat, viewer list and hand-added.
    pub seen: usize,
    /// Taking part first, then alphabetically.
    pub rows: Vec<Row>,
}

#[must_use]
pub fn list(g: &Giveaway, text: &Translator) -> Participants {
    let reference = g.reference();
    let mut rows: Vec<Row> = g
        .users
        .values()
        .map(|u| {
            let left_out = g
                .eligibility(u)
                .err()
                .map(|why| text.ineligible(why, &g.settings.keyword));
            let tickets = if left_out.is_none() {
                tickets::tickets(u, &g.settings, reference)
            } else {
                0
            };
            Row {
                login: u.login.clone(),
                display: u.display.clone(),
                color: u.color.clone(),
                sub: u.sub,
                moderator: u.moderator,
                vip: u.vip,
                owner: u.owner,
                manual: u.manual,
                left_out,
                tickets,
                chance: 0.0,
            }
        })
        .collect();
    let total: u32 = rows.iter().map(|r| r.tickets).sum();
    for r in &mut rows {
        r.chance = if total == 0 {
            0.0
        } else {
            f64::from(r.tickets) / f64::from(total)
        };
    }
    rows.sort_by(|a, b| {
        (a.left_out.is_some(), a.display.to_lowercase())
            .cmp(&(b.left_out.is_some(), b.display.to_lowercase()))
    });
    Participants {
        eligible: rows.iter().filter(|r| r.left_out.is_none()).count(),
        tickets: total,
        seen: rows.len(),
        rows,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use sorteo_core::clock::{Clock, SystemClock};
    use sorteo_core::models::ChatMessage;
    use sorteo_core::random::OsRandom;
    use sorteo_core::settings::{Language, Settings};

    use super::*;

    fn message(login: &str, badges: &[&str]) -> ChatMessage {
        ChatMessage {
            login: login.into(),
            display: login.to_uppercase(),
            badges: badges
                .iter()
                .map(|b| (*b).to_owned())
                .collect::<HashSet<_>>(),
            text: "hola".into(),
            received_at: SystemClock.now(),
            ..ChatMessage::default()
        }
    }

    #[test]
    fn eligible_people_come_first_with_their_odds() {
        let settings = Settings {
            channel: "bs97".into(),
            luck: 3,
            ..Settings::default()
        };
        let mut g = Giveaway::new(settings, Box::new(SystemClock), Box::new(OsRandom));
        g.on_chat(&message("zeta", &[]));
        g.on_chat(&message("ana", &["subscriber"]));
        g.on_chat(&message("bs97", &["broadcaster"]));

        let list = list(&g, &Translator::new(Language::En));
        let order: Vec<_> = list.rows.iter().map(|r| r.login.as_str()).collect();
        assert_eq!(order, ["ana", "zeta", "bs97"]);
        assert_eq!((list.eligible, list.seen, list.tickets), (2, 3, 4));
        assert!((list.rows[0].chance - 0.75).abs() < 1e-9);
        assert_eq!(list.rows[2].left_out.as_deref(), Some("Streamer"));
        assert!(list.rows[0].sub && list.rows[2].owner);
    }
}
