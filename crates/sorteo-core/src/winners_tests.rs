use super::*;

fn result(login: &str, prize: PrizeLabel) -> DrawResult {
    DrawResult {
        prize,
        login: login.into(),
        display: login.to_uppercase(),
        at: 1_000,
        ..DrawResult::default()
    }
}

#[test]
fn groups_by_person_in_draw_order_and_ranks_by_prizes() {
    let mut results = vec![
        result("beto", PrizeLabel::Numbered(1)),
        result("ana", PrizeLabel::Named("Skin".into())),
        result("ana", PrizeLabel::Numbered(3)),
        result("carla", PrizeLabel::Numbered(4)),
    ];
    results[2].at = 500;
    results[2].responded_at = 2_000;
    results[2].chat = vec!["hola".into()];
    results[3].excluded = vec!["x".into(), "y".into()];

    let groups = group(&results);
    let logins: Vec<_> = groups.iter().map(|g| g.login).collect();
    assert_eq!(logins, ["beto", "ana", "carla"]);
    let ana = &groups[1];
    assert_eq!((ana.count, ana.named_prizes.clone()), (2, vec!["Skin"]));
    assert_eq!((ana.at, ana.responded_at), (500, 2_000));
    assert_eq!(ana.chat, ["hola".to_owned()]);
    assert_eq!(groups[2].rerolls, 2);

    let order: Vec<_> = ranked(&results).iter().map(|g| g.login).collect();
    assert_eq!(order, ["ana", "beto", "carla"]);
    assert_eq!(group(&[]), Vec::<WinnerGroup<'_>>::new());
}

#[test]
fn countdown_rounds_up_and_expires() {
    let at = 10_000;
    assert_eq!(response(0, 0, 60, at), Response::Hidden);
    assert_eq!(
        response(at, 0, 60, at),
        Response::Waiting {
            seconds_left: Some(60)
        }
    );
    assert_eq!(
        response(at, 0, 60, at + 59_001),
        Response::Waiting {
            seconds_left: Some(1)
        }
    );
    assert_eq!(response(at, 0, 60, at + 60_000), Response::NoResponse);
    assert_eq!(
        response(at, 0, 0, at + 999_999),
        Response::Waiting { seconds_left: None }
    );
}

#[test]
fn replies_are_on_time_or_late() {
    let at = 10_000;
    assert_eq!(
        response(at, at + 5_000, 60, at + 90_000),
        Response::Responded
    );
    assert_eq!(response(at, at + 61_000, 60, at + 90_000), Response::Late);
    assert_eq!(response(at, at + 500_000, 0, at), Response::Responded);
    let r = result("ana", PrizeLabel::Numbered(1));
    assert_eq!(group(&[r])[0].response(60, 61_001), Response::NoResponse);
}
