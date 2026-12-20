use super::*;
use crate::models::PrizeLabel;
use crate::modes;
use crate::random::OsRandom;
use crate::settings::Settings;

fn people(names: &[&str]) -> Vec<ChatUser> {
    names.iter().map(|n| ChatUser::new(n, "")).collect()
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

fn drawn(users: &[ChatUser], dist: DistMode, prizes: u32) -> Vec<DrawResult> {
    let settings = Settings {
        prizes,
        dist,
        ..Settings::default()
    };
    modes::draw(&entrants(users), &settings, &mut OsRandom)
        .unwrap()
        .results
}

fn apply(results: &mut [DrawResult], replacements: Replacements) {
    for (i, r) in replacements {
        results[i] = r;
    }
}

fn wins(results: &[DrawResult], login: &str) -> usize {
    results.iter().filter(|r| r.login == login).count()
}

#[test]
fn normal_skips_the_absent_winner_and_the_other_winners() {
    let users = people(&["a", "b", "c"]);
    let mut results = drawn(&users, DistMode::Normal, 2);
    let (first, second) = (results[0].login.clone(), results[1].login.clone());
    let new = reroll(
        &first,
        &results,
        &entrants(&users),
        DistMode::Normal,
        &mut OsRandom,
    );
    apply(&mut results, new.unwrap());
    assert!(results[0].login != first && results[0].login != second);
    assert_eq!(results[0].excluded, vec![first.clone()]);
    assert_eq!(results[0].prize, PrizeLabel::Numbered(1));

    // The only person left already holds the other prize.
    let third = results[0].login.clone();
    assert_eq!(
        reroll(
            &third,
            &results,
            &entrants(&users),
            DistMode::Normal,
            &mut OsRandom
        ),
        Err(RerollError::NotEnoughEntrants {
            available: 0,
            needed: 1
        })
    );
}

#[test]
fn single_gives_every_prize_to_one_new_person() {
    let users = people(&["a", "b", "c"]);
    let mut results = drawn(&users, DistMode::Single, 3);
    let old = results[0].login.clone();
    let new = reroll(
        &old,
        &results,
        &entrants(&users),
        DistMode::Single,
        &mut OsRandom,
    );
    apply(&mut results, new.unwrap());
    let winner = &results[0].login;
    assert!(winner != &old && results.iter().all(|r| &r.login == winner));
}

#[test]
fn even_keeps_the_split_fair() {
    let users = people(&["a", "b", "c"]);
    let mut results = drawn(&users, DistMode::Even, 7);
    let victim = ["a", "b", "c"]
        .into_iter()
        .max_by_key(|l| wins(&results, l))
        .unwrap()
        .to_owned();
    let new = reroll(
        &victim,
        &results,
        &entrants(&users),
        DistMode::Even,
        &mut OsRandom,
    );
    apply(&mut results, new.unwrap());
    let mut split: Vec<usize> = ["a", "b", "c"].iter().map(|l| wins(&results, l)).collect();
    split.sort_unstable();
    assert_eq!(split, [0, 3, 4]);
    assert_eq!(wins(&results, &victim), 0);
}

#[test]
fn chaotic_takes_every_prize_from_the_absent_winner() {
    let users = people(&["a", "b"]);
    let mut results = drawn(&users, DistMode::Chaotic, 3);
    let victim = results[0].login.clone();
    let new = reroll(
        &victim,
        &results,
        &entrants(&users),
        DistMode::Chaotic,
        &mut OsRandom,
    );
    apply(&mut results, new.unwrap());
    assert_eq!(wins(&results, &victim), 0);
}

#[test]
fn earlier_replacements_stay_excluded() {
    let users = people(&["a", "b"]);
    let mut results = drawn(&users, DistMode::Normal, 1);
    let first = results[0].login.clone();
    let new = reroll(
        &first,
        &results,
        &entrants(&users),
        DistMode::Normal,
        &mut OsRandom,
    );
    apply(&mut results, new.unwrap());
    let second = results[0].login.clone();
    assert_eq!(
        reroll(
            &second,
            &results,
            &entrants(&users),
            DistMode::Normal,
            &mut OsRandom
        ),
        Err(RerollError::NoOtherEntrants)
    );
    assert_eq!(
        reroll(
            "nobody",
            &results,
            &entrants(&users),
            DistMode::Normal,
            &mut OsRandom
        ),
        Err(RerollError::NotAWinner)
    );
}
