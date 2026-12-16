#![cfg(test)]

use crate::model::{today, Collection};
use crate::scheduler;

fn demo() -> Collection {
    let mut col = Collection::empty();
    col.add_deck_internal("Test", None);
    col
}

#[test]
fn fsrs_defaults_are_complete() {
    assert_eq!(crate::model::DEFAULT_WEIGHTS.len(), 21);
    assert!(crate::model::DEFAULT_WEIGHTS.iter().all(|v| v.is_finite()));
    let r = scheduler::retrievability(0.0, 2.0);
    assert!((r - 1.0).abs() < 0.001);
}

#[test]
fn fsrs6_decay_uses_w20() {
    // R(S, S) must be the requested retention: (1 + F)^(-w20) = 0.9.
    let r = scheduler::retrievability_with(&crate::model::DEFAULT_WEIGHTS, 10.0, 10.0);
    assert!((r - 0.9).abs() < 0.0005, "retrievability was {r}");
    // And I(S, 0.9) must return about S with the default parameters.
    let ivl = scheduler::interval_for_stability(&crate::model::DEFAULT_WEIGHTS, 10.0, 0.9);
    assert!((ivl - 10.0).abs() < 0.01, "interval was {ivl}");
}

#[test]
fn difficulty_update_is_damped() {
    let w = crate::model::DEFAULT_WEIGHTS;
    // Near D=10 the step toward 10 must be much smaller than w6.
    let d = scheduler::next_difficulty(&w, 9.0, 1);
    assert!(d < 10.0, "difficulty must not jump to the ceiling: {d}");
    assert!(d > 9.0, "difficulty must still move: {d}");
}

#[test]
fn short_term_stability_follows_rating() {
    let w = crate::model::DEFAULT_WEIGHTS;
    let again = scheduler::short_term_stability(&w, 5.0, 1);
    let good = scheduler::short_term_stability(&w, 5.0, 3);
    assert!(again < good, "again {again} should be below good {good}");
    assert!(good > 4.0 && good < 6.0, "good should stay near S: {good}");
}

#[test]
fn fuzz_uses_anki_ranges() {
    assert_eq!(scheduler::fuzzed_interval(2, 42), 2);
    for cid in 1..80 {
        let short = scheduler::fuzzed_interval(4, cid);
        assert!((3..=5).contains(&short), "4d fuzz out of range: {short}");
        let long = scheduler::fuzzed_interval(100, cid);
        assert!((95..=105).contains(&long), "100d fuzz out of range: {long}");
    }
}

#[test]
fn new_card_graduates_through_steps() {
    let mut col = demo();
    let nid = col.add_note(
        1,
        1,
        vec!["Frage".into(), "Antwort".into()],
        vec![],
        crate::model::now_secs(),
    );
    let cid = col.cards.iter().find(|c| c.nid == nid).unwrap().id;
    let day = today();
    let first = scheduler::answer(&mut col, cid, 3, 1000, day).unwrap();
    assert!(first.next_label.ends_with('m'));
    let card = col.card(cid).unwrap();
    assert_eq!(card.queue, 1);
    assert_eq!(card.left, 1);
    let second = scheduler::answer(&mut col, cid, 3, 1000, day).unwrap();
    assert!(!second.next_label.is_empty());
    let card = col.card(cid).unwrap();
    assert_eq!(card.queue, 2);
    assert!(card.ivl >= 1);
    assert_eq!(col.revlog.len(), 2);
}

#[test]
fn review_answer_moves_due_date() {
    let mut col = demo();
    let nid = col.add_note(
        1,
        1,
        vec!["Frage".into(), "Antwort".into()],
        vec![],
        crate::model::now_secs(),
    );
    let cid = col.cards.iter().find(|c| c.nid == nid).unwrap().id;
    let day = today();
    scheduler::answer(&mut col, cid, 3, 1000, day);
    scheduler::answer(&mut col, cid, 3, 1000, day);
    if let Some(c) = col.card_mut(cid) {
        c.due = day;
        c.ivl = 4;
        c.last_review = day - 4;
        c.stability = 4.0;
        c.difficulty = 4.0;
    }
    let result = scheduler::answer(&mut col, cid, 3, 1000, day).unwrap();
    assert!(!result.next_label.is_empty());
    let card = col.card(cid).unwrap();
    assert_eq!(card.queue, 2);
    assert!(card.due > day);
    assert!(card.stability > 0.0);
}

#[test]
fn serialization_roundtrip_keeps_data() {
    let mut col = demo();
    col.add_note(
        1,
        1,
        vec!["Mit <b>HTML</b>\nZeile".into(), "Antwort".into()],
        vec!["tag1".into()],
        crate::model::now_secs(),
    );
    let text = col.serialize();
    let parsed = Collection::parse(&text).expect("parse");
    assert_eq!(parsed.cards.len(), col.cards.len());
    assert_eq!(parsed.notes.len(), col.notes.len());
    assert_eq!(parsed.notes[0].fields[0], col.notes[0].fields[0]);
    assert_eq!(parsed.configs[0].weights().len(), 21);
}

#[test]
fn search_finds_new_cards() {
    let mut col = demo();
    col.add_note(
        1,
        1,
        vec!["Spanisch".into(), "Spanisch".into()],
        vec!["Alltag".into()],
        crate::model::now_secs(),
    );
    let found = crate::search::filtered_cards(&col, "is:new", today());
    assert_eq!(found.len(), 1);
    let found = crate::search::filtered_cards(&col, "tag:Alltag", today());
    assert_eq!(found.len(), 1);
    let found = crate::search::filtered_cards(&col, "is:review", today());
    assert_eq!(found.len(), 0);
}
