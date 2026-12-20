use super::*;

const NOW: Millis = 1_800_000_000_000;
const MIN: Millis = 60_000;

fn user(login: &str, active_ago_min: Option<Millis>) -> ChatUser {
    let mut u = ChatUser::new(login, "");
    if let Some(m) = active_ago_min {
        u.active_at = NOW - m * MIN;
        u.msgs = 1;
    }
    u
}

fn ctx<'a>(
    s: &'a Settings,
    bl: &'a HashSet<String>,
    prev: &'a HashSet<String>,
) -> EntryContext<'a> {
    EntryContext {
        settings: s,
        blacklist: bl,
        previous_winners: prev,
        open: true,
        reference: NOW,
    }
}

#[test]
fn activity_window_manual_blacklist_and_streamer() {
    let s = Settings {
        channel: "bassote97".into(),
        ..Settings::default()
    };
    let bl = HashSet::from(["nightbot".to_owned()]);
    let none = HashSet::new();
    let c = ctx(&s, &bl, &none);
    let mut streamer = user("bassote97", Some(1));
    streamer.owner = true;
    let mut manual = user("lurker", None);
    manual.manual = true;
    assert_eq!(check(&user("ana", Some(20)), &c), Err(Ineligible::Inactive));
    assert_eq!(check(&user("beto", Some(3)), &c), Ok(()));
    assert_eq!(check(&manual, &c), Ok(()));
    assert_eq!(
        check(&user("nightbot", Some(1)), &c),
        Err(Ineligible::Blacklisted)
    );
    assert_eq!(check(&streamer, &c), Err(Ineligible::Streamer));
    let whole = Settings {
        window_min: 0,
        no_owner: false,
        ..s.clone()
    };
    assert_eq!(
        check(&user("ana", Some(20)), &ctx(&whole, &bl, &none)),
        Ok(())
    );
    assert_eq!(check(&streamer, &ctx(&whole, &bl, &none)), Ok(()));
}

#[test]
fn closed_entries_measure_from_closing_time() {
    let s = Settings::default();
    let none = HashSet::new();
    let mut c = ctx(&s, &none, &none);
    c.open = false;
    c.reference = NOW - 30 * MIN; // closed half an hour ago
    assert_eq!(check(&user("ana", Some(35)), &c), Ok(()));
    let mut late = user("beto", None);
    late.msgs = 4;
    assert_eq!(check(&late, &c), Err(Ineligible::ChattedAfterClose));
}

#[test]
fn keyword_mode_needs_the_keyword() {
    let s = Settings {
        entry: EntryMode::Keyword,
        ..Settings::default()
    };
    let none = HashSet::new();
    let c = ctx(&s, &none, &none);
    let mut ana = user("ana", Some(1));
    assert_eq!(check(&ana, &c), Err(Ineligible::NoKeyword));
    ana.keyword_at = NOW;
    assert_eq!(check(&ana, &c), Ok(()));
}

#[test]
fn viewers_count_while_fresh() {
    let s = Settings::default();
    let none = HashSet::new();
    let c = ctx(&s, &none, &none);
    let mut v = user("mira", None);
    v.viewer_at = NOW - 2 * MIN;
    assert_eq!(check(&v, &c), Ok(()));
    v.viewer_at = NOW - 4 * MIN;
    assert_eq!(check(&v, &c), Err(Ineligible::LeftChat));
    let off = Settings {
        include_viewers: false,
        ..Settings::default()
    };
    v.viewer_at = NOW;
    assert_eq!(
        check(&v, &ctx(&off, &none, &none)),
        Err(Ineligible::LeftChat)
    );
}

#[test]
fn rule_order_and_filters() {
    let s = Settings {
        no_mods: true,
        exclude_prev: true,
        subs_only: true,
        ..Settings::default()
    };
    let none = HashSet::new();
    let prev = HashSet::from(["gano".to_owned()]);
    let c = ctx(&s, &none, &prev);
    let mut m = user("modera", Some(1));
    m.moderator = true;
    m.banned = true;
    assert_eq!(check(&m, &c), Err(Ineligible::Banned));
    m.banned = false;
    assert_eq!(check(&m, &c), Err(Ineligible::Moderator));
    assert_eq!(
        check(&user("gano", Some(1)), &c),
        Err(Ineligible::PreviousWinner)
    );
    assert_eq!(
        check(&user("nosub", Some(1)), &c),
        Err(Ineligible::NotSubscriber)
    );
    let mut sub = user("sub", Some(1));
    sub.sub = true;
    assert_eq!(check(&sub, &c), Ok(()));
}

#[test]
fn keyword_is_case_and_accent_insensitive() {
    assert!(keyword_matches("!sorteo", "!SÓRTEO", false));
    assert!(keyword_matches(" !Sorteo ", "!sorteo yo quiero", false));
    assert!(!keyword_matches("!sorteo", "yo !sorteo", false));
    assert!(keyword_matches("!sorteo", "yo !sorteo", true));
    assert!(!keyword_matches("!sorteo", "!sorteos", true));
    assert!(keyword_matches("quiero ganar", "QUIERO ganar ya", false));
    assert!(keyword_matches("Ñandú", "ñandu", false));
    assert!(!keyword_matches("   ", "hola", true));
}

#[test]
fn channel_and_name_parsing() {
    assert_eq!(
        normalize_channel("https://www.twitch.tv/Bassote97?x=1").as_deref(),
        Some("bassote97")
    );
    assert_eq!(
        normalize_channel(" @Bassote97 ").as_deref(),
        Some("bassote97")
    );
    assert_eq!(normalize_channel("#canal/videos").as_deref(), Some("canal"));
    assert_eq!(normalize_channel("no vale"), None);
    assert!(!is_valid_login(&"a".repeat(26)));
    let (ok, bad) = parse_names("@Ana, beto;beto  x-y\nCarla");
    assert_eq!(ok, vec!["ana", "beto", "carla"]);
    assert_eq!(bad, vec!["x-y"]);
}

#[test]
fn bot_like_names() {
    assert!(looks_like_bot("chatito_bot") && looks_like_bot("nightbot") && looks_like_bot("bot_x"));
    assert!(!looks_like_bot("ana") && !looks_like_bot("robotina"));
}
