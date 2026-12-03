//! Review of "sacrifice, discard or exile X as a cost" (149c942) past the r601_2b check, with
//! real cards, on the side that must not change: X may be 0, and no more than the objects there
//! are to pay; the same X counts the targets (Firestorm's "each of X targets"), the cards drawn
//! and the damage (Channeled Force), and the damage divided (Infernal Harvest, whose Swamps
//! return to their owner's hand). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Eliminate the Competition", "Firestorm", "Channeled Force", "Infernal Harvest", "Grizzly Bears", "Hill Giant", "Savannah Lions",
        "Memnite", "Swamp", "Shock"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Cards that go to a graveyard together do so in an order their owner chooses (404.3).
fn order_graveyard(t: &mut T) {
    while let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() {
        t.g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}

/// Player 0 casts `name` from their hand with this X, paying these objects for its cost, with
/// these targets.
fn cast(t: &mut T, name: &str, mana: &str, x: u32, paying: Vec<ObjId>, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.players[0].pool = mana_pool(mana);
    t.g.act(0, Move::WithX(x, Box::new(paid(mana, Move::WithCosts(vec![paying], Box::new(Move::Cast { card, targets })))))).map(|_| ())
}

// Rules: 107.3a, 601.2b, 601.2h
// Given: player 0 controls Grizzly Bears and holds Eliminate the Competition ("As an additional
// cost to cast this spell, sacrifice X creatures. Destroy X target creatures."); player 1
// controls Hill Giant.
// When: player 0 casts it with X = 2, sacrificing the Bears, targeting the Giant and the Bears;
// then with X = 0, sacrificing nothing and targeting nothing.
// Expect: X = 2 is refused, there being one creature to sacrifice; X = 0 is cast and resolves,
// and the Bears and the Giant stay.
#[test]
fn r107_3a_eliminate_the_competition_with_x_zero_and_no_more_than_there_is() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"])
        .hand(0, &["Eliminate the Competition"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    let mut g = t.g.clone();
    let card = t.find_in(0, Zone::Hand, "Eliminate the Competition");
    g.players[0].pool = mana_pool("CCCCB");
    let two = g.act(0, Move::WithX(2, Box::new(paid("CCCCB", Move::WithCosts(vec![vec![bears]], Box::new(Move::Cast { card, targets: vec![vec![Target::Object(giant), Target::Object(bears)]] }))))));
    cite!(["601.2h"]; refused("that selection does not satisfy the cost, which asks for exactly 2 permanent(s): 1 chosen (601.2h, 701.21a)"): two);
    cite!(["107.3a"]; ok: cast(&mut t, "Eliminate the Competition", "CCCCB", 0, vec![], vec![vec![]]));
    t.resolve();
    t.expect().rules(["107.3a", "601.2b"]).zone(0, Zone::Battlefield, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &["Hill Giant"])
        .zone(0, Zone::Graveyard, &["Eliminate the Competition"]).check();
}

// Rules: 107.3a, 601.2c, 601.2h
// Given: player 0 holds Firestorm ("As an additional cost to cast this spell, discard X cards.
// Firestorm deals X damage to each of X targets."), Grizzly Bears and Shock; player 1 controls
// Hill Giant.
// When: player 0 casts it with X = 2, discarding the Bears and Shock, targeting player 1 and the
// Giant; on another board, with the same X and only player 1 as a target.
// Expect: player 1 is at 18 and the Giant has 2 damage; one target for X = 2 is refused.
#[test]
fn r601_2c_firestorm_has_exactly_x_targets() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Firestorm", "Grizzly Bears", "Shock"]).battlefield(1, &["Hill Giant"]).build();
    let mut t = board();
    let (bears, shock, giant) = (t.find_in(0, Zone::Hand, "Grizzly Bears"), t.find_in(0, Zone::Hand, "Shock"), t.find_in_battlefield("Hill Giant"));
    cite!(["601.2h"]; ok: cast(&mut t, "Firestorm", "R", 2, vec![bears, shock], vec![vec![Target::Player(1), Target::Object(giant)]]));
    order_graveyard(&mut t);
    t.resolve();
    cite!(["107.3a"]; assert_eq!((t.g.players[1].life, t.g.obj(giant).damage), (18, 2)));
    t.expect().rules(["601.2h"]).zone(0, Zone::Graveyard, &["Firestorm", "Grizzly Bears", "Shock"]).check();

    let mut t = board();
    let (bears, shock) = (t.find_in(0, Zone::Hand, "Grizzly Bears"), t.find_in(0, Zone::Hand, "Shock"));
    let one = cast(&mut t, "Firestorm", "R", 2, vec![bears, shock], vec![vec![Target::Player(1)]]);
    cite!(["601.2c"]; refused("wrong number of targets: 1 chosen, it takes 2 (601.2c)"): one);
}

// Rules: 107.3a, 601.2h
// Given: player 0 holds Channeled Force ("As an additional cost to cast this spell, discard X
// cards. Target player draws X cards. Channeled Force deals X damage to up to one target
// creature or planeswalker."), Hill Giant and Shock; player 1 controls Grizzly Bears.
// When: player 0 casts it with X = 2, discarding the Giant and Shock, targeting themselves and
// the Bears.
// Expect: player 0 draws two, back to two cards in hand, and the Bears die.
#[test]
fn r107_3a_channeled_force_draws_and_deals_the_same_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Channeled Force", "Hill Giant", "Shock"]).battlefield(1, &["Grizzly Bears"]).build();
    let (giant, shock, bears) = (t.find_in(0, Zone::Hand, "Hill Giant"), t.find_in(0, Zone::Hand, "Shock"), t.find_in_battlefield("Grizzly Bears"));
    cite!(["601.2h"]; ok: cast(&mut t, "Channeled Force", "CCUR", 2, vec![giant, shock], vec![vec![Target::Player(0)], vec![Target::Object(bears)]]));
    order_graveyard(&mut t);
    cite!(["601.2h"]; assert!(t.g.players[0].hand.is_empty()));
    t.resolve();
    cite!(["107.3a"]; assert_eq!(t.g.players[0].hand.len(), 2));
    t.expect().rules(["107.3a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 107.3a, 601.2d, 601.2h
// Given: player 0 controls three Swamps and holds Infernal Harvest ("As an additional cost to
// cast this spell, return X Swamps you control to their owner's hand. Infernal Harvest deals X
// damage divided as you choose among any number of target creatures."); player 1 controls
// Savannah Lions (2/1) and Memnite (1/1).
// When: player 0 casts it with X = 2, returning two Swamps, dividing 1 and 1 between the Lions
// and Memnite.
// Expect: the two Swamps are in player 0's hand, one stays; the Lions and Memnite die.
#[test]
fn r601_2d_infernal_harvest_returns_x_swamps_and_divides_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Swamp", "Swamp", "Swamp"]).hand(0, &["Infernal Harvest"])
        .battlefield(1, &["Savannah Lions", "Memnite"]).build();
    let swamps: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Swamp").take(2).collect();
    let (lions, memnite) = (t.find_in_battlefield("Savannah Lions"), t.find_in_battlefield("Memnite"));
    let card = t.find_in(0, Zone::Hand, "Infernal Harvest");
    t.g.players[0].pool = mana_pool("CB");
    cite!(["601.2h"]; ok: t.g.act(0, Move::WithX(2, Box::new(Move::WithDivision(vec![vec![1, 1]], Box::new(paid("CB", Move::WithCosts(vec![swamps],
        Box::new(Move::Cast { card, targets: vec![vec![Target::Object(lions), Target::Object(memnite)]] })))))))));
    let _ = t.settle();
    order_graveyard(&mut t);
    t.resolve();
    t.expect().rules(["107.3a", "601.2d"]).zone(0, Zone::Hand, &["Swamp", "Swamp"]).zone(0, Zone::Battlefield, &["Swamp"])
        .zone(1, Zone::Graveyard, &["Memnite", "Savannah Lions"]).check();
}
