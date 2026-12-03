//! Review of batch 47's "the next time a red source of your choice would deal damage to you this
//! turn" (06ca34a) and "your opponents can't ... activate abilities of artifacts, creatures, or
//! enchantments" during your turn (0598325), with real cards and their rulings, on the side that
//! must not change: the shield ends with the turn, it prevents damage to you and not to your
//! creature, the Circle may be activated with no red source to choose, and Grand Abolisher
//! doesn't stop an ability of a creature card in a hand. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Circle of Protection: Red", "Grand Abolisher", "Raging Goblin", "Grizzly Bears", "Lightning Bolt", "Twisted Abomination", "Swamp"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 pays {1} for the Circle and everything resolves; the only red source, if any, is
/// chosen without a question.
fn circle(t: &mut T) {
    let circle = t.find_in_battlefield("Circle of Protection: Red");
    t.mana(0, "{1}");
    t.g.act(0, paid("C", Move::Activate { source: circle, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    for _ in 0..10 {
        if t.g.stack.is_empty() { return; }
        match t.asked() {
            Some((0, Asked::Objects { .. })) => panic!("one red source at most: no question"),
            _ => { t.pass_all(); }
        }
    }
}
/// Player 1's turn: `attacker` attacks player 0 unblocked, and `during` is done by player 0 after
/// blockers; returns at player 1's second main whether it was done.
fn attack(t: &mut T, attacker: ObjId, during: impl Fn(&mut T)) -> bool {
    let mut done = false;
    for _ in 0..100 {
        if t.g.part == Part::PostcombatMain { return done; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![(attacker, Target::Player(0))])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ if t.g.part == Part::DeclareBlockers && t.g.priority == 0 && !done => { done = true; during(t); }
            _ => t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(),
        }
    }
    panic!("never left combat");
}

// Rules: 615.7, 514.2
// Given: player 0 controls Circle of Protection: Red; player 1 controls Raging Goblin.
// When: in player 0's turn player 0 activates the Circle (the Goblin, the only red source, is
// chosen); then in player 1's turn the Goblin attacks.
// Expect: "this turn" was player 0's: the Goblin deals 1 damage: 19.
#[test]
fn r615_7_the_shield_ends_with_the_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Circle of Protection: Red"]).battlefield(1, &["Raging Goblin"]).build();
    let goblin = t.find_in_battlefield("Raging Goblin");
    circle(&mut t);
    t.to_no_combat(1, Part::PrecombatMain);
    assert!(attack(&mut t, goblin, |_| {}));
    cite!(["615.7", "514.2"]; assert_eq!(t.g.players[0].life, 19));
}

// Rules: 609.7a, 615.1
// Given: player 0 controls Circle of Protection: Red and Grizzly Bears; player 1 holds Lightning
// Bolt.
// When: player 1 Bolts the Bears; player 0 activates the Circle in response (the Bolt is chosen).
// Expect: the shield prevents damage to player 0, not to their creature: the Bears die.
#[test]
fn r615_1_the_circle_protects_you_not_your_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Circle of Protection: Red", "Grizzly Bears"]).hand(1, &["Lightning Bolt"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    circle(&mut t);
    t.expect().rules(["615.1"]).zone(0, Zone::Graveyard, &["Grizzly Bears"]).life(0, 20).check();
}

// Rules: 609.7a, 602.2
// Given: player 0 controls Circle of Protection: Red; player 1 attacks with Grizzly Bears.
// When: after blockers, player 0 activates the Circle.
// Expect: the ruling: it may be activated with nothing to prevent; no red source is there to be
// chosen, and the green Bears deal 2: 18.
#[test]
fn r609_7a_no_red_source_to_choose() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Circle of Protection: Red"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["602.2"]; assert!(attack(&mut t, bears, |t| circle(t))));
    cite!(["609.7a"]; assert_eq!(t.g.players[0].life, 18));
}

// Rules: 602.5, 702.29a
// Given: player 0 controls Grand Abolisher; player 1 holds Twisted Abomination (Swampcycling {2})
// and has a Swamp in their library.
// When: in player 0's main phase, player 1 swampcycles the Abomination.
// Expect: the ruling: an ability of a creature card in a hand isn't stopped: the Abomination is
// discarded and the Swamp is put into player 1's hand.
#[test]
fn r602_5_grand_abolisher_doesnt_stop_cycling_a_creature_card() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grand Abolisher"]).hand(1, &["Twisted Abomination"]).library(1, &["Swamp"]).build();
    let card = t.find_in(1, Zone::Hand, "Twisted Abomination");
    let ability = t.g.abilities(card).iter().enumerate().filter(|(_, a)| matches!(&***a, ir::Ability::Activated { .. })).nth(1).unwrap().0;
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{2}");
    t.g.act(1, paid("CC", Move::Activate { source: card, ability, targets: vec![], paying: vec![] })).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(1, Asked::Search { among, .. }) => { t.answer(1, Answer::Objects(among[..1].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Priority(_) if t.g.stack.is_empty() => break,
            Boundary::Priority(_) => { t.pass_all(); }
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["602.5", "702.29a"]).zone(1, Zone::Graveyard, &["Twisted Abomination"]).contains(1, Zone::Hand, "Swamp").check();
}
