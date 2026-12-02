//! Review of Detain (65482cf) past the r701_35 check, with real cards: a detained creature's
//! mana ability and a detained artifact's (701.35a: its activated abilities, mana abilities
//! among them), a detained creature that changes control, and the detaining player leaving a
//! game that goes on (800.4m: it lasts until that player's turn would have begun). Every card
//! is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Inaction Injunction", "Lyev Skyknight", "Act of Treason", "Llanowar Elves", "Sol Ring", "Prodigal Sorcerer", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn injunction(t: &mut T, on: ObjId) {
    let card = t.find_in(0, Zone::Hand, "Inaction Injunction");
    t.mana(0, "{1}{U}");
    t.g.act(0, paid("CU", Move::Cast { card, targets: vec![vec![Target::Object(on)]] })).unwrap();
    t.resolve();
}
/// Can player `p` activate `source`'s first ability now (with `targets`)?
fn activates(t: &T, p: usize, source: ObjId, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let mut g = t.g.clone();
    g.priority = p;
    g.act(p, Move::Activate { source, ability: 0, targets, paying: vec![] }).map(|_| ()).map_err(|e| e.to_string())
}

// Rules: 701.35a, 605.1a
// Given: player 1 controls Llanowar Elves; player 0 holds Inaction Injunction.
// When: player 0 detains the Elves; it is player 1's turn.
// Expect: the Elves' mana ability can't be activated; on player 0's next turn it can.
#[test]
fn r701_35a_a_detained_creatures_mana_ability_cant_be_activated() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Llanowar Elves"]).hand(0, &["Inaction Injunction"]).build();
    let elves = t.find_in_battlefield("Llanowar Elves");
    injunction(&mut t, elves);
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["701.35a", "605.1a"]; refused("prohibits activating that ability"): activates(&t, 1, elves, vec![]));
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["701.35a"]; ok: activates(&t, 1, elves, vec![]));
}

// Rules: 701.35a
// Given: player 1 controls Sol Ring; player 0 holds Lyev Skyknight ("detain target nonland
// permanent an opponent controls").
// When: the Skyknight enters and detains the Sol Ring.
// Expect: the Ring's mana ability can't be activated during player 1's turn.
#[test]
fn r701_35a_lyev_skyknight_detains_an_artifact() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Sol Ring"]).hand(0, &["Lyev Skyknight"]).build();
    let ring = t.find_in_battlefield("Sol Ring");
    t.mana(0, "{1}{W}{U}").cast(0, "Lyev Skyknight", vec![], mana_pool("CWU")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(ring)]])).unwrap();
    t.resolve();
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["701.35a"]; refused("prohibits activating that ability"): activates(&t, 1, ring, vec![]));
}

// Rules: 701.35a, 611.2c
// Given: player 1 controls Grizzly Bears; player 0 holds Inaction Injunction and Act of Treason.
// When: player 0 detains the Bears, then gains control of them with Act of Treason.
// Expect: the detain is of the permanent, not its controller: the Bears, hasty and player 0's,
// still can't attack.
#[test]
fn r701_35a_a_detained_creature_that_changes_control_still_cant_attack() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).hand(0, &["Inaction Injunction", "Act of Treason"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    injunction(&mut t, bears);
    t.mana(0, "{2}{R}").cast(0, "Act of Treason", vec![Tgt::Object(bears)], mana_pool("CCR")).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(bears), 0);
    cite!(["701.35a"]; assert!(t.g.cant_attack(bears, Target::Player(1))));
}

// Rules: 701.35a, 800.4m, 800.4k
// Given: three players; player 1 controls Prodigal Sorcerer; player 0 holds Inaction Injunction.
// When: player 0 detains the Sorcerer, then concedes during player 1's turn.
// Expect: the detain lasts until player 0's turn would have begun: through player 2's turn, not
// into player 1's next one.
#[test]
fn r800_4m_detain_ends_when_the_departed_players_turn_would_have_begun() {
    let mut t = Board::new(3).fill(8).at(Part::PrecombatMain).battlefield(1, &["Prodigal Sorcerer"]).hand(0, &["Inaction Injunction"]).build();
    let sorcerer = t.find_in_battlefield("Prodigal Sorcerer");
    injunction(&mut t, sorcerer);
    t.to_no_combat(1, Part::PrecombatMain);
    t.expect_losses(&[0]);
    t.g.act(0, Move::Concede).unwrap();
    let ping = |t: &T| activates(t, 1, sorcerer, vec![vec![Target::Player(2)]]);
    cite!(["701.35a"]; refused("prohibits activating that ability"): ping(&t));
    t.to_no_combat(2, Part::PrecombatMain);
    cite!(["800.4m"]; refused("prohibits activating that ability"): ping(&t));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["800.4m", "800.4k"]; ok: ping(&t));
}
