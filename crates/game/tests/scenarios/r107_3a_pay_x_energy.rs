//! "Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return target
//! creature card with mana value X from your graveyard to the battlefield." (Chthonian
//! Nightmare): X is announced with the ability (107.3a, 601.2b), no more than the energy the
//! player has (107.14), and the target is chosen by it. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chthonian Nightmare", "HELIOS One", "Sphinx of the Revelation", "Grizzly Bears", "Gray Ogre", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn energy(t: &T, p: usize) -> u32 { t.g.counters(Target::Player(p)).get("energy").copied().unwrap_or(0) }

fn nightmare() -> (T, ObjId, ObjId, ObjId, ObjId) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chthonian Nightmare", "Grizzly Bears"])
        .graveyard(0, &["Gray Ogre", "Hill Giant"]).build();
    t.g.put_counters(Target::Player(0), "energy", 3);
    let ids = (t.find_in(0, Zone::Battlefield, "Chthonian Nightmare"), t.find_in(0, Zone::Battlefield, "Grizzly Bears"),
        t.find_in(0, Zone::Graveyard, "Gray Ogre"), t.find_in(0, Zone::Graveyard, "Hill Giant"));
    (t, ids.0, ids.1, ids.2, ids.3)
}

fn activate(x: u32, source: ObjId, target: ObjId, sacrificed: ObjId) -> Move {
    Move::WithX(x, Box::new(Move::Activate { source, ability: 1, targets: vec![vec![Target::Object(target)]], paying: vec![vec![sacrificed]] }))
}

// Rules: 107.3a, 601.2c
// Given: player 0 has three energy and controls Chthonian Nightmare and Grizzly Bears; Gray
// Ogre (mana value 3) and Hill Giant (mana value 4) are in their graveyard.
// When: player 0 activates the Nightmare with X = 3, sacrificing the Bears, at Gray Ogre.
// Expect: the energy is paid, the Bears are sacrificed, the Nightmare returns to hand, and
// Gray Ogre enters the battlefield.
#[test]
fn r107_3a_x_energy_returns_a_creature_card_of_mana_value_x() {
    let (mut t, nightmare, bears, ogre, _) = nightmare();
    t.g.act(0, activate(3, nightmare, ogre, bears)).unwrap();
    // the components are paid in an order of the player's choice (601.2h)
    let Some(Decision::Choose { player: 0, choice: Choice::CostOrder { orders, .. } }) = t.g.decision.clone() else {
        panic!("expected the order question, got {:?}", t.g.decision);
    };
    t.answer(0, Answer::CostOrder(orders[0].clone())).unwrap();
    cite!(["107.3a"]; assert_eq!(energy(&t, 0), 0));
    t.resolve();
    cite!(["107.3a"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Chthonian Nightmare")));
    cite!(["107.3a"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Gray Ogre")));
    cite!(["107.3a"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
}

// Rules: 107.3a, 107.14, 601.2c
// Given: as above.
// When: player 0 activates it with X = 3 at Hill Giant, or with X = 4 at Hill Giant.
// Expect: Hill Giant's mana value isn't 3, so it isn't a legal target; four energy is more
// than player 0 has.
#[test]
fn r107_14_x_is_no_more_than_the_energy_and_chooses_the_target() {
    let (mut t, nightmare, bears, _, giant) = nightmare();
    cite!(["601.2c"]; refused("an illegal target, Hill Giant: its mana value is 4, and the target says mana value 3"): t.g.act(0, activate(3, nightmare, giant, bears)));
    cite!(["107.14", "118.3"]; refused("player 0 can't have 4 energy counters removed to pay this cost"): t.g.act(0, activate(4, nightmare, giant, bears)));
    cite!(["107.14"]; assert_eq!(energy(&t, 0), 3));
}

// Rules: 107.3a, 601.2c
// Given: player 0 has two energy and controls HELIOS One ("{3}, {T}, Pay X {E}, Sacrifice this
// land: Destroy target nonland permanent with mana value X. Activate only as a sorcery.");
// player 1 controls Grizzly Bears (mana value 2) and Hill Giant (mana value 4).
// When: player 0 activates it with X = 2 at Hill Giant, then at Grizzly Bears.
// Expect: Hill Giant isn't a legal target; the Bears are destroyed and the energy is paid.
#[test]
fn r107_3a_helios_one_destroys_a_permanent_of_mana_value_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["HELIOS One"])
        .battlefield(1, &["Grizzly Bears", "Hill Giant"]).build();
    t.g.put_counters(Target::Player(0), "energy", 2);
    let helios = t.find_in(0, Zone::Battlefield, "HELIOS One");
    let (bears, giant) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Hill Giant"));
    let at = |target| Move::WithX(2, Box::new(Move::Activate { source: helios, ability: 2, targets: vec![vec![Target::Object(target)]], paying: vec![] }));
    t.mana(0, "{3}");
    cite!(["601.2c"]; refused("an illegal target, Hill Giant: its mana value is 4, and the target says mana value 2"): t.g.act(0, paid("CCC", at(giant))));
    t.g.act(0, paid("CCC", at(bears))).unwrap();
    if let Some(Decision::Choose { player: 0, choice: Choice::CostOrder { orders, .. } }) = t.g.decision.clone() {
        t.answer(0, Answer::CostOrder(orders[0].clone())).unwrap();
    }
    cite!(["107.3a"]; assert_eq!(energy(&t, 0), 0));
    t.resolve();
    cite!(["107.3a"]; assert!(!t.g.battlefield.contains(&bears)));
    cite!(["107.3a"]; assert!(t.g.battlefield.contains(&giant)));
}

// Rules: 107.3a
// Given: player 0 has three energy and controls Sphinx of the Revelation ("{W}{U}{U}, {T}, Pay
// X {E}: Draw X cards.").
// When: player 0 activates it with X = 2.
// Expect: one energy is left and player 0 draws two cards.
#[test]
fn r107_3a_sphinx_of_the_revelation_draws_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sphinx of the Revelation"]).build();
    t.g.put_counters(Target::Player(0), "energy", 3);
    let sphinx = t.find_in(0, Zone::Battlefield, "Sphinx of the Revelation");
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{W}{U}{U}");
    t.g.act(0, paid("WUU", Move::WithX(2, Box::new(Move::Activate { source: sphinx, ability: 2, targets: vec![], paying: vec![] })))).unwrap();
    if let Some(Decision::Choose { player: 0, choice: Choice::CostOrder { orders, .. } }) = t.g.decision.clone() {
        t.answer(0, Answer::CostOrder(orders[0].clone())).unwrap();
    }
    cite!(["107.3a"]; assert_eq!(energy(&t, 0), 1));
    t.resolve();
    cite!(["107.3a"]; assert_eq!(t.g.players[0].hand.len(), hand + 2));
}
