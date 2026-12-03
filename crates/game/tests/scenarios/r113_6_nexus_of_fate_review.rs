//! Review of Nexus of Fate (4447647) past the r113_6 check, on the side that must not change:
//! the extra turn is still taken as it is shuffled away, and "from anywhere" includes the stack
//! when it is countered (then no extra turn) and the library when it is milled (the ruling: "in
//! any way"). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Nexus of Fate", "Cancel", "Thought Scour"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn nexus_in(t: &T, p: usize, zone: Zone) -> bool {
    let cards = match zone { Zone::Library => &t.g.players[p].library, Zone::Graveyard => &t.g.players[p].graveyard, _ => unreachable!() };
    cards.iter().any(|o| t.g.obj(*o).chars.name == "Nexus of Fate")
}
/// Passes, declaring no attackers, until the next turn begins: who is active then.
fn next_turn(t: &mut T) -> usize {
    let turn = t.g.turn;
    for _ in 0..300 {
        if t.g.turn != turn { return t.g.active; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    panic!("the turn never ended");
}

// Rules: 500.7, 614.1a
// Given: player 0 holds Nexus of Fate ("Take an extra turn after this one. If Nexus of Fate would
// be put into a graveyard from anywhere, reveal Nexus of Fate and shuffle it into its owner's
// library instead.").
// When: player 0 casts it and it resolves; the turn ends.
// Expect: it is shuffled into player 0's library, and player 0 takes the next turn.
#[test]
fn r500_7_nexus_of_fate_still_gives_its_extra_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Nexus of Fate"]).build();
    t.mana(0, "{5}{U}{U}").cast(0, "Nexus of Fate", vec![], mana_pool("CCCCCUU")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert!(nexus_in(&t, 0, Zone::Library)));
    cite!(["500.7"]; assert_eq!(next_turn(&mut t), 0));
    cite!(["500.7"]; assert_eq!(next_turn(&mut t), 1));
}

// Rules: 701.6a, 614.1a, 500.7
// Given: player 0 holds Nexus of Fate; player 1 holds Cancel.
// When: player 1 counters it.
// Expect: countered, it would go to the graveyard from the stack: it is shuffled into player 0's
// library instead, and player 0 takes no extra turn.
#[test]
fn r701_6a_countered_nexus_of_fate_goes_to_its_library_and_gives_no_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Nexus of Fate"]).hand(1, &["Cancel"]).build();
    t.mana(0, "{5}{U}{U}").cast(0, "Nexus of Fate", vec![], mana_pool("CCCCCUU")).unwrap();
    let nexus = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{1}{U}{U}").cast(1, "Cancel", vec![Tgt::Object(nexus)], mana_pool("CUU")).unwrap();
    t.resolve();
    assert!(t.g.stack.is_empty());
    cite!(["701.6a", "614.1a"]; assert!(nexus_in(&t, 0, Zone::Library) && !nexus_in(&t, 0, Zone::Graveyard)));
    t.expect().rules(["701.6a"]).zone(1, Zone::Graveyard, &["Cancel"]).check();
    cite!(["500.7"]; assert_eq!(next_turn(&mut t), 1));
}

// Rules: 701.17a, 614.1a
// Given: Nexus of Fate and Grizzly Bears on top of player 1's library; player 0 holds Thought
// Scour ("Target player mills two cards. Draw a card.").
// When: player 0 casts it at player 1.
// Expect: the ruling, "in any way": milled, Nexus of Fate is shuffled into player 1's library;
// the Bears are in the graveyard.
#[test]
fn r701_17a_milled_nexus_of_fate_goes_to_its_library() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).library(1, &["Nexus of Fate", "Grizzly Bears"]).hand(0, &["Thought Scour"]).build();
    let top: Vec<String> = t.g.players[1].library.iter().rev().take(2).map(|o| t.g.obj(*o).chars.name.clone()).collect();
    assert_eq!(top, ["Nexus of Fate", "Grizzly Bears"]);
    t.mana(0, "{U}").cast(0, "Thought Scour", vec![Tgt::Player(1)], mana_pool("U")).unwrap();
    t.resolve();
    cite!(["701.17a", "614.1a"]; assert!(nexus_in(&t, 1, Zone::Library)));
    t.expect().rules(["701.17a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}
