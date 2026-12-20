use std::collections::HashMap;

use super::*;
use crate::random::{FixedRandom, OsRandom};

fn people(n: usize) -> Vec<ChatUser> {
    (0..n)
        .map(|i| ChatUser::new(&format!("p{i}"), ""))
        .collect()
}

fn entrants(users: &[ChatUser]) -> Vec<Entrant<'_>> {
    users
        .iter()
        .map(|u| Entrant {
            user: u,
            tickets: 1,
        })
        .collect()
}

fn settings(dist: DistMode, prizes: u32) -> Settings {
    Settings {
        prizes,
        dist,
        ..Settings::default()
    }
}

fn wins_per_person(o: &Outcome) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for r in &o.results {
        *m.entry(r.login.clone()).or_default() += 1;
    }
    m
}

#[test]
fn no_entrants_is_an_error() {
    let s = settings(DistMode::Single, 1);
    assert_eq!(
        draw(&[], &s, &mut OsRandom),
        Err(DrawError::NoEligibleEntrants)
    );
    let u = people(1);
    let zero = [Entrant {
        user: &u[0],
        tickets: 0,
    }];
    assert_eq!(
        draw(&zero, &s, &mut OsRandom),
        Err(DrawError::NoEligibleEntrants)
    );
}

#[test]
fn single_gives_every_prize_to_one_person() {
    let u = people(5);
    let o = draw(&entrants(&u), &settings(DistMode::Single, 4), &mut OsRandom).unwrap();
    assert_eq!(o.results.len(), 4);
    assert_eq!(wins_per_person(&o).len(), 1);
    assert!((o.results[0].chance - 0.2).abs() < 1e-12);
}

#[test]
fn normal_gives_distinct_winners_and_reports_a_shortfall() {
    let u = people(5);
    let o = draw(&entrants(&u), &settings(DistMode::Normal, 4), &mut OsRandom).unwrap();
    assert_eq!(wins_per_person(&o).len(), 4);
    assert_eq!(o.shortfall, None);
    let few = people(2);
    let o = draw(
        &entrants(&few),
        &settings(DistMode::Normal, 4),
        &mut OsRandom,
    )
    .unwrap();
    assert_eq!(o.results.len(), 2);
    assert_eq!(
        o.shortfall,
        Some(Shortfall {
            awarded: 2,
            requested: 4
        })
    );
}

#[test]
fn even_deals_like_cards_and_extras_land_at_random() {
    let u = people(4);
    let e = entrants(&u);
    let s = settings(DistMode::Even, 10);
    let mut extra = HashMap::new();
    for _ in 0..800 {
        let o = draw(&e, &s, &mut OsRandom).unwrap();
        let mut counts: Vec<usize> = wins_per_person(&o).values().copied().collect();
        counts.sort_unstable();
        assert_eq!(counts, vec![2, 2, 3, 3]);
        for (who, c) in wins_per_person(&o) {
            if c == 3 {
                *extra.entry(who).or_insert(0) += 1;
            }
        }
    }
    assert_eq!(extra.len(), 4);
    assert!(
        extra.values().all(|&v| (300..500).contains(&v)),
        "{extra:?}"
    );
    let more = people(5);
    let o = draw(
        &entrants(&more),
        &settings(DistMode::Even, 3),
        &mut OsRandom,
    )
    .unwrap();
    assert_eq!(wins_per_person(&o).len(), 3);
}

#[test]
fn chaotic_can_repeat_winners() {
    let u = people(2);
    let e = entrants(&u);
    let s = settings(DistMode::Chaotic, 4);
    let mut saw_triple = false;
    for _ in 0..200 {
        let o = draw(&e, &s, &mut OsRandom).unwrap();
        assert_eq!(o.results.len(), 4);
        assert_eq!(o.shortfall, None);
        saw_triple |= wins_per_person(&o).values().any(|&c| c >= 3);
    }
    assert!(saw_triple);
}

#[test]
fn draws_follow_tickets() {
    // Fixed values: with tickets 1,3 a value of 0 picks the first, 1..4 the second.
    let u = people(2);
    let e = [
        Entrant {
            user: &u[0],
            tickets: 1,
        },
        Entrant {
            user: &u[1],
            tickets: 3,
        },
    ];
    let o = draw(
        &e,
        &settings(DistMode::Single, 1),
        &mut FixedRandom::new(&[2]),
    )
    .unwrap();
    assert_eq!(o.results[0].login, "p1");
    assert!((o.results[0].chance - 0.75).abs() < 1e-12);
}

#[test]
fn labels_use_names_then_numbers() {
    let s = Settings {
        prizes: 4,
        prize_names: "Juego\n\n Sub \n".into(),
        ..Settings::default()
    };
    assert_eq!(
        prize_labels(&s),
        vec![
            PrizeLabel::Named("Juego".into()),
            PrizeLabel::Named("Sub".into()),
            PrizeLabel::Numbered(3),
            PrizeLabel::Numbered(4),
        ]
    );
}
