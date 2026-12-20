use super::*;
use crate::random::{OsRandom, pick_weighted};

const NOW: Millis = 1_800_000_000_000;

fn chatter(login: &str, minutes_ago: &[i64], sub: bool) -> ChatUser {
    let mut u = ChatUser::new(login, "");
    u.sub = sub;
    for m in minutes_ago {
        u.minutes.insert((NOW - m * 60_000) / 60_000);
    }
    u
}

#[test]
fn sub_luck_multiplies_tickets() {
    let s = Settings {
        luck: 3,
        dist: DistMode::Normal,
        ..Settings::default()
    };
    assert_eq!(tickets(&chatter("sub", &[], true), &s, NOW), 3);
    assert_eq!(tickets(&chatter("ana", &[], false), &s, NOW), 1);
    let even = Settings {
        dist: DistMode::Even,
        ..s
    };
    assert_eq!(tickets(&chatter("sub", &[], true), &even, NOW), 1);
}

#[test]
fn biased_counts_distinct_minutes_with_a_cap() {
    let s = Settings {
        dist: DistMode::Biased,
        window_min: 0,
        ..Settings::default()
    };
    let spam = chatter("spam", &[0, 0, 0, 0], false);
    let active: Vec<i64> = (0..4).collect();
    let loyal: Vec<i64> = (0..40).collect();
    assert_eq!(tickets(&spam, &s, NOW), 2);
    assert_eq!(tickets(&chatter("a", &active, false), &s, NOW), 5);
    assert_eq!(tickets(&chatter("l", &loyal, false), &s, NOW), 10);
    let lucky = Settings {
        luck: 2,
        ..s.clone()
    };
    assert_eq!(tickets(&chatter("l", &loyal, true), &lucky, NOW), 20);
    let window = Settings { window_min: 5, ..s };
    assert_eq!(tickets(&chatter("l", &loyal, false), &window, NOW), 7);
}

#[test]
fn keyword_mode_counts_minutes_since_the_keyword() {
    let s = Settings {
        dist: DistMode::Biased,
        entry: EntryMode::Keyword,
        ..Settings::default()
    };
    let mut u = chatter("k", &[0, 1, 2, 10], false);
    assert_eq!(tickets(&u, &s, NOW), 1);
    u.keyword_at = NOW - 2 * 60_000;
    assert_eq!(tickets(&u, &s, NOW), 4);
}

#[test]
fn simple_modes() {
    let w = [3, 1, 1];
    let single = Settings {
        dist: DistMode::Single,
        prizes: 2,
        ..Settings::default()
    };
    assert_eq!(win_chances(&single, &w), vec![0.6, 0.2, 0.2]);
    let even = Settings {
        dist: DistMode::Even,
        prizes: 2,
        ..Settings::default()
    };
    assert!(
        win_chances(&even, &w)
            .iter()
            .all(|p| (p - 2.0 / 3.0).abs() < 1e-12)
    );
    let chaos = Settings {
        dist: DistMode::Chaotic,
        prizes: 2,
        ..Settings::default()
    };
    assert!((win_chances(&chaos, &w)[1] - 0.36).abs() < 1e-12);
    assert_eq!(win_chances(&single, &[]), Vec::<f64>::new());
}

#[test]
fn normal_with_equal_or_enough_prizes() {
    let s = Settings {
        dist: DistMode::Normal,
        prizes: 2,
        ..Settings::default()
    };
    assert_eq!(win_chances(&s, &[1, 1, 1, 1]), vec![0.5; 4]);
    let many = Settings { prizes: 9, ..s };
    assert_eq!(win_chances(&many, &[5, 1]), vec![1.0, 1.0]);
}

#[test]
fn exact_odds_match_a_hand_calculation() {
    // Weights 2,1,1 and 2 prizes. The 1-ticket person misses only if the other two win:
    // 2/4 * 1/2 (heavy then other) + 1/4 * 2/3 (other then heavy) = 1/4 + 1/6 = 5/12.
    let s = Settings {
        dist: DistMode::Normal,
        prizes: 2,
        ..Settings::default()
    };
    let p = win_chances(&s, &[2, 1, 1]);
    assert!((p[1] - 7.0 / 12.0).abs() < 1e-12, "{p:?}");
    assert!(
        (p.iter().sum::<f64>() - 2.0).abs() < 1e-12,
        "odds add up to the prizes"
    );
}

#[test]
fn exact_odds_agree_with_simulation() {
    let s = Settings {
        dist: DistMode::Biased,
        prizes: 3,
        ..Settings::default()
    };
    let w = [10, 5, 5, 2, 1, 1, 1];
    let p = win_chances(&s, &w);
    let mut rng = OsRandom;
    let mut wins = [0u32; 7];
    let rounds = 40_000;
    for _ in 0..rounds {
        let mut left = w.to_vec();
        for _ in 0..3 {
            let i = pick_weighted(&mut rng, &left).unwrap();
            wins[i] += 1;
            left[i] = 0;
        }
    }
    for i in 0..7 {
        let sim = f64::from(wins[i]) / f64::from(rounds);
        assert!(
            (sim - p[i]).abs() < 0.015,
            "{i}: exact {:.4} vs sim {sim:.4}",
            p[i]
        );
    }
}

#[test]
fn large_giveaways_fall_back_quickly_and_stay_in_range() {
    let s = Settings {
        dist: DistMode::Biased,
        prizes: 50,
        ..Settings::default()
    };
    let w: Vec<u32> = (0..400).map(|i| 1 + i % 20).collect();
    let started = std::time::Instant::now();
    let p = win_chances(&s, &w);
    assert!(
        started.elapsed().as_secs() < 5,
        "took {:?}",
        started.elapsed()
    );
    assert!(p.iter().all(|x| (0.0..=1.0).contains(x)));
    assert!(p[19] > p[0], "more tickets, better odds");
}
