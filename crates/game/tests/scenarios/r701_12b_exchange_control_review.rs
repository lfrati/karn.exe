//! Review of "exchange control" (7dd7b62) past the r701_12b check, with real cards and their
//! rulings, on the side that must not change: the exchange lasts past the turn, Equipment on a
//! creature stays with its controller, a creature gained this turn can't attack, and Spawnbroker's
//! second target must have power no greater than the first's. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Switcheroo", "Spawnbroker", "Bonesplitter", "Hill Giant", "Grizzly Bears", "Savannah Lions"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes into combat: whether player 0 is asked to declare attackers (508.1a).
fn to_attackers(t: &mut T) -> bool {
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { return true; }
        if t.g.part == Part::PostcombatMain { return false; }
        t.g.act(t.g.priority, Move::Pass).unwrap();
    }
    panic!("never left combat");
}

// Rules: 701.12b, 611.2a, 302.6, 301.5d
// Given: player 0 controls Hill Giant with Bonesplitter attached (5/3); player 1 controls Grizzly
// Bears; player 0 holds Switcheroo ("Exchange control of two target creatures.").
// When: Switcheroo resolves aimed at the Giant and the Bears; then the turn passes to player 1 and
// back.
// Expect: the ruling: player 0 keeps Bonesplitter, still attached to the Giant, now player 1's.
// The Bears came under player 0's control this turn: no attackers to declare. The exchange lasts:
// on player 0's next turn the Bears are still theirs and may attack.
#[test]
fn r701_12b_switcheroo_leaves_the_equipment_and_lasts() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hill Giant", "Bonesplitter"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Switcheroo"]).build();
    let [giant, splitter, bears] = ["Hill Giant", "Bonesplitter", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    t.g.attach(splitter, Target::Object(giant));
    assert_eq!(t.g.power(giant), Some(5));
    let card = t.find_in(0, Zone::Hand, "Switcheroo");
    t.mana(0, "{4}{U}");
    t.g.act(0, Move::Paying(mana_pool("CCCCU"), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(giant), Target::Object(bears)]] }))).unwrap();
    t.resolve();
    cite!(["701.12b"]; assert_eq!((t.g.controller(giant), t.g.controller(bears)), (1, 0)));
    cite!(["301.5d"]; assert_eq!((t.g.controller(splitter), t.g.power(giant)), (0, Some(5))));
    cite!(["302.6"]; assert!(!to_attackers(&mut t.clone())));
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    cite!(["611.2a", "701.12b"]; assert_eq!((t.g.controller(giant), t.g.controller(bears)), (1, 0)));
    cite!(["302.6"]; assert!(to_attackers(&mut t)));
}

// Rules: 115.1, 601.2c
// Given: player 0 holds Spawnbroker ("When this creature enters, you may exchange control of target
// creature you control and target creature with power less than or equal to that creature's power
// an opponent controls.") and controls Savannah Lions (2/1); player 1 controls Grizzly Bears (2/2)
// and Hill Giant (3/3).
// When: Spawnbroker enters; player 0 aims at the Lions and the Giant, then the Lions and the Bears.
// Expect: the Giant's power 3 is more than the Lions' 2: refused; the Bears are taken, and player 1
// gets the Lions.
#[test]
fn r115_1_spawnbroker_power_no_greater_than_your_creatures() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Savannah Lions"]).battlefield(1, &["Grizzly Bears", "Hill Giant"]).hand(0, &["Spawnbroker"]).build();
    let [lions, bears, giant] = ["Savannah Lions", "Grizzly Bears", "Hill Giant"].map(|n| t.find_in_battlefield(n));
    t.mana(0, "{2}{U}").cast(0, "Spawnbroker", vec![], mana_pool("CCU")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => {
                cite!(["115.1"]; refused("its power is 3, and the target says power 2 or less"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(lions)], vec![Target::Object(giant)]])));
                t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(lions)], vec![Target::Object(bears)]])).unwrap();
            }
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["701.12b"]; assert_eq!((t.g.controller(lions), t.g.controller(bears), t.g.controller(giant)), (1, 0, 1)));
}
