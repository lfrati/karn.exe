//! Day and night (731) and the daybound and nightbound keywords (702.145): a daybound
//! permanent makes it day; each untap step asks the turn before it whether day becomes night
//! or night becomes day (502.2, 731.2); daybound permanents turn over at night and nightbound
//! ones at day, and nothing else transforms them. Every card is read from its Oracle text.
use crate::support::{Board, T, cite, mana_pool};
use game::day_night::Time;
use ir::Part;
use game::Zone;

/// Hookhand Mariner ({3}{G}, 4/4): "Daybound"; its back face Riphook Raider (6/4): "This
/// creature can't be blocked by creatures with power 2 or less" and "Nightbound".
/// The Mariner on player 0's battlefield, as the game first checks it: day (702.145d).
fn mariner() -> T {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Hookhand Mariner // Riphook Raider"])
        .hand(0, &["Ornithopter", "Memnite", "Lightning Bolt", "Shock"])
        .hand(1, &["Ornithopter", "Memnite"]).build();
    t.g.state_based_actions();
    t
}
fn face(t: &T) -> (String, Option<(i32, i32)>) {
    let o = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).owner == 0 && t.g.obj(*o).card.is_some()
        && matches!(t.g.obj(*o).chars.name.as_str(), "Hookhand Mariner" | "Riphook Raider")).expect("the Mariner");
    (t.g.obj(o).chars.name.clone(), t.g.power(o).zip(t.g.toughness(o)))
}
/// Player `p` casts a {0} artifact creature: Ornithopter or Memnite.
fn free(t: &mut T, p: usize, name: &str) {
    t.cast(p, name, vec![], mana_pool("")).unwrap();
    t.resolve();
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Hookhand Mariner // Riphook Raider", "Tavern Ruffian // Tavern Smasher", "Brutal Cathar // Moonrage Brute", "Grizzly Bears", "Ornithopter", "Memnite", "Lightning Bolt", "Shock"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_145d_a_daybound_permanent_makes_it_day() {
    let mut t = Board::new(2).fill(8).hand(0, &["Hookhand Mariner // Riphook Raider"]).build();
    // the game starts neither day nor night (731.1)
    cite!(["731.1"]; assert_eq!(t.g.day_night(), None));
    t.mana(0, "{3}{G}");
    t.cast(0, "Hookhand Mariner", vec![], mana_pool("{3}{G}")).unwrap();
    t.resolve();
    cite!(["702.145d", "731.1"]; assert_eq!(t.g.day_night(), Some(Time::Day)));
    cite!(["702.145b"]; assert_eq!(face(&t), ("Hookhand Mariner".into(), Some((4, 4)))));
}

#[test]
fn r731_2a_day_becomes_night_after_a_turn_its_active_player_cast_no_spell() {
    let mut t = mariner();
    cite!(["702.145d"]; assert_eq!(t.g.day_night(), Some(Time::Day)));
    // player 0 casts nothing in their turn: in player 1's untap step it becomes night, and
    // the daybound Mariner transforms as it does (502.2, 702.145b)
    t.to_no_combat(1, Part::Upkeep);
    cite!(["502.2", "731.2a"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
    cite!(["702.145b"]; assert_eq!(face(&t), ("Riphook Raider".into(), Some((6, 4)))));
}

#[test]
fn r731_2a_a_spell_cast_keeps_it_day() {
    let mut t = mariner();
    free(&mut t, 0, "Ornithopter");
    t.to_no_combat(1, Part::Upkeep);
    cite!(["731.2a"]; assert_eq!(t.g.day_night(), Some(Time::Day)));
    cite!(["702.145b"]; assert_eq!(face(&t).0, "Hookhand Mariner"));
}

#[test]
fn r731_2b_night_becomes_day_after_two_spells_of_the_active_player() {
    let mut t = mariner();
    t.to_no_combat(1, Part::PrecombatMain);
    assert_eq!(t.g.day_night(), Some(Time::Night));
    // one spell of the active player leaves it night
    free(&mut t, 1, "Ornithopter");
    t.to_no_combat(0, Part::Upkeep);
    cite!(["731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
    t.to_no_combat(0, Part::PrecombatMain);
    // player 0 casts two: at player 1's untap step night becomes day, and the nightbound
    // Raider transforms back (702.145e)
    free(&mut t, 0, "Ornithopter");
    free(&mut t, 0, "Memnite");
    t.to_no_combat(1, Part::Upkeep);
    cite!(["502.2", "731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Day)));
    cite!(["702.145e"]; assert_eq!(face(&t), ("Hookhand Mariner".into(), Some((4, 4)))));
}

#[test]
fn r731_2b_another_players_spells_are_not_counted() {
    let mut t = mariner();
    t.to_no_combat(1, Part::PrecombatMain);
    assert_eq!(t.g.day_night(), Some(Time::Night));
    // in player 1's turn player 1 casts one spell, and player 0 two: only the active
    // player's are counted (731.2b)
    free(&mut t, 1, "Ornithopter");
    for bolt in ["Lightning Bolt", "Shock"] {
        t.g.act(1, game::Move::Pass).unwrap();
        t.mana(0, "{R}");
        t.cast(0, bolt, vec![crate::support::player(1)], mana_pool("{R}")).unwrap();
        t.resolve();
    }
    t.to_no_combat(0, Part::Upkeep);
    cite!(["731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
}

#[test]
fn r702_145b_a_daybound_card_enters_transformed_at_night() {
    let mut t = Board::new(2).fill(8).battlefield(1, &["Tavern Ruffian // Tavern Smasher"]).hand(0, &["Hookhand Mariner // Riphook Raider"]).build();
    t.g.state_based_actions();
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    // player 1 cast nothing in their turn either: still night
    assert_eq!(t.g.day_night(), Some(Time::Night));
    t.mana(0, "{3}{G}");
    t.cast(0, "Hookhand Mariner", vec![], mana_pool("{3}{G}")).unwrap();
    t.resolve();
    cite!(["702.145b"]; assert_eq!(face(&t), ("Riphook Raider".into(), Some((6, 4)))));
}

#[test]
fn r702_145b_nothing_else_transforms_a_daybound_permanent() {
    let mut t = mariner();
    let mariner = t.find_in(0, Zone::Battlefield, "Hookhand Mariner");
    cite!(["702.145b"]; assert!(!t.g.transform(mariner, None)));
    cite!(["702.145b"]; assert_eq!(face(&t).0, "Hookhand Mariner"));
}

#[test]
fn r702_145e_turning_over_as_it_becomes_day_is_transforming_into_its_front() {
    // Brutal Cathar: "Whenever this creature enters or transforms into Brutal Cathar, exile
    // target creature an opponent controls until this creature leaves the battlefield." Its
    // back face Moonrage Brute is nightbound.
    let mut t = Board::new(2).fill(8).battlefield(0, &["Brutal Cathar // Moonrage Brute"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Ornithopter", "Memnite"]).build();
    t.g.state_based_actions();
    assert_eq!(t.g.day_night(), Some(Time::Day));
    t.to_no_combat(1, Part::PrecombatMain);
    let cathar = |t: &T| t.g.battlefield.iter().copied().find(|o| matches!(t.g.obj(*o).chars.name.as_str(), "Brutal Cathar" | "Moonrage Brute")).unwrap();
    cite!(["702.145b"]; assert_eq!(t.g.obj(cathar(&t)).chars.name, "Moonrage Brute"));
    t.to_no_combat(0, Part::PrecombatMain);
    free(&mut t, 0, "Ornithopter");
    free(&mut t, 0, "Memnite");
    // night becomes day in player 1's untap step: the Brute transforms into Brutal Cathar,
    // which triggers (702.145e, 701.27e)
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    for _ in 0..50 {
        if matches!(t.g.decision, Some(game::state::Decision::Targets { .. })) { break; }
        match t.g.decision.clone() {
            Some(game::state::Decision::Attackers { player }) => { t.g.act(player, game::Move::Attack(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), game::Move::Pass).unwrap(); }
        }
    }
    cite!(["702.145e"]; assert_eq!(t.g.obj(cathar(&t)).chars.name, "Brutal Cathar"));
    cite!(["701.27e", "603.2"]; assert!(matches!(t.g.decision, Some(game::state::Decision::Targets { player: 0, .. }))));
    cite!(["502.2"]; assert_eq!((t.g.active, t.g.part), (1, Part::Upkeep)));
    t.g.act(0, game::Move::ChooseTargets(vec![vec![game::Target::Object(bears)]])).unwrap();
    t.resolve();
    cite!(["701.27e"]; assert_eq!(t.g.exile.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect::<Vec<_>>(), ["Grizzly Bears"]));
}
