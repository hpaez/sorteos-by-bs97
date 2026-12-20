use super::*;

const PRIVMSG: &str = "@badge-info=subscriber/8;badges=subscriber/6,premium/1;color=#1E90FF;\
display-name=Ana\\sB;mod=0;subscriber=1;tmi-sent-ts=1800000000123 \
:ana!ana@ana.tmi.twitch.tv PRIVMSG #bassote97 :hola: !sorteo";

#[test]
fn parses_tags_prefix_command_params_and_text() {
    let m = parse(PRIVMSG);
    assert_eq!(m.command, "PRIVMSG");
    assert_eq!(m.params, ["#bassote97"]);
    assert_eq!(m.trailing, "hola: !sorteo");
    assert_eq!(m.nick(), "ana");
    assert_eq!(m.tags["display-name"], "Ana B");
    assert_eq!(m.tags["color"], "#1E90FF");
}

#[test]
fn a_privmsg_becomes_a_chat_message_on_this_pcs_clock() {
    let Some(ChatEvent::Message(c)) = interpret(PRIVMSG, 42) else {
        panic!("expected a message");
    };
    assert_eq!((c.login.as_str(), c.display.as_str()), ("ana", "Ana B"));
    assert!(c.has_badge("subscriber") && c.has_badge("premium"));
    assert!(c.sub_tag && !c.mod_tag);
    assert_eq!(c.text, "hola: !sorteo");
    assert_eq!((c.received_at, c.sent_at), (42, 1_800_000_000_123));
}

#[test]
fn me_actions_lose_their_ctcp_wrapper() {
    let line = ":beto!beto@beto.tmi.twitch.tv PRIVMSG #c :\u{1}ACTION baila\u{1}";
    let Some(ChatEvent::Message(c)) = interpret(line, 0) else {
        panic!("expected a message");
    };
    assert_eq!(c.text, "baila");
    assert_eq!(c.sent_at, 0);
}

#[test]
fn control_lines_become_events() {
    assert_eq!(
        interpret("PING :tmi.twitch.tv", 0),
        Some(ChatEvent::Ping("tmi.twitch.tv".into()))
    );
    assert_eq!(
        interpret("PING", 0),
        Some(ChatEvent::Ping("tmi.twitch.tv".into()))
    );
    assert_eq!(
        interpret(":tmi.twitch.tv RECONNECT", 0),
        Some(ChatEvent::Reconnect)
    );
    assert_eq!(
        interpret("@emote-only=0;room-id=1 :tmi.twitch.tv ROOMSTATE #c", 0),
        Some(ChatEvent::Joined)
    );
    assert_eq!(
        interpret("@room-id=1 :tmi.twitch.tv CLEARCHAT #c :Troll", 0),
        Some(ChatEvent::Banned("troll".into()))
    );
    assert_eq!(
        interpret("@ban-duration=600 :tmi.twitch.tv CLEARCHAT #c :troll", 0),
        None,
        "a timeout is not a ban"
    );
    assert_eq!(interpret(":tmi.twitch.tv CLEARCHAT #c", 0), None);
    assert_eq!(interpret(":tmi.twitch.tv 001 justinfan1 :Welcome", 0), None);
}

#[test]
fn tag_escapes_are_undone() {
    assert_eq!(unescape(r"a\sb\:c\\d\re\nf\"), "a b;c\\d\re\nf");
    assert_eq!(unescape("plain"), "plain");
    let m = parse("@flag;empty= :x CMD");
    assert_eq!(
        (m.tags["flag"].as_str(), m.tags["empty"].as_str()),
        ("", "")
    );
}

#[test]
fn anonymous_login_joins_read_only() {
    let lines = anonymous_login("bassote97", 12_345);
    assert_eq!(lines[2], "NICK justinfan12345");
    assert_eq!(lines[3], "JOIN #bassote97");
}
