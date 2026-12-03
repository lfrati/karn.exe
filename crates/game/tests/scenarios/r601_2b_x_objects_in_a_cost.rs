//! "Sacrifice X creatures", "exile X cards from your graveyard", "discard X cards" in a cost:
//! X is announced as the cost is determined (107.3a, 601.2b), exactly that many objects are
//! chosen and paid (601.2h), and the effect reads the same X. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Eliminate the Competition", "Harvest Pyre", "Krav, the Unredeemed", "Grizzly Bears", "Savannah Lions", "Ornithopter", "Hill Giant", "Wind Drake"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Cards that go to a graveyard together do so in an order their owner chooses (404.3): as it
/// is asked.
fn order_graveyard(t: &mut T) {
    while let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() {
        t.g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}

fn eliminate(paying: Vec<ObjId>, targets: Vec<ObjId>, x: u32, t: &mut T) -> Result<(), String> {
    let card = t.find_in(0, Zone::Hand, "Eliminate the Competition");
    t.g.players[0].pool = mana_pool("CCCCB");
    t.g.act(0, Move::WithX(x, Box::new(paid("CCCCB", Move::WithCosts(vec![paying], Box::new(Move::Cast { card,
        targets: vec![targets.into_iter().map(Target::Object).collect()] })))))).map(|_| ()).map_err(|e| format!("{e:?}"))
}

// Rules: 107.3a, 601.2b, 601.2h
// Given: player 0 controls Grizzly Bears, Savannah Lions and Ornithopter and holds Eliminate the
// Competition ("As an additional cost to cast this spell, sacrifice X creatures. Destroy X
// target creatures."); player 1 controls Hill Giant and Wind Drake.
// When: they cast it with X = 2, sacrificing the Bears and the Lions, targeting the Giant and the
// Drake; and, on another board, with X = 2 sacrificing the Bears alone.
// Expect: the two sacrificed and the two destroyed are in the graveyards and the Ornithopter
// stays; one creature does not pay a cost of two.
#[test]
fn r601_2b_eliminate_the_competition_sacrifices_x_and_destroys_x() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Savannah Lions", "Ornithopter"])
        .battlefield(1, &["Hill Giant", "Wind Drake"]).hand(0, &["Eliminate the Competition"]).build();
    let mut t = board();
    let (bears, lions) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Savannah Lions"));
    let (giant, drake) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Wind Drake"));
    eliminate(vec![bears, lions], vec![giant, drake], 2, &mut t).unwrap();
    order_graveyard(&mut t);
    cite!(["601.2h"]; assert_eq!(t.g.obj(bears).zone, Zone::Gone, "sacrificed as the spell is cast"));
    let _ = t.settle();
    order_graveyard(&mut t);
    t.resolve();
    t.expect().rules(["107.3a", "601.2b", "701.8a"])
        .zone(0, Zone::Battlefield, &["Ornithopter"]).zone(0, Zone::Graveyard, &["Grizzly Bears", "Savannah Lions", "Eliminate the Competition"])
        .zone(1, Zone::Graveyard, &["Hill Giant", "Wind Drake"]).check();

    let mut t = board();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let (giant, drake) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Wind Drake"));
    let refused = eliminate(vec![bears], vec![giant, drake], 2, &mut t);
    cite!(["601.2h"]; assert!(refused.as_ref().is_err_and(|e| e.contains("exactly 2")), "{refused:?}"));
}

// Rules: 107.3a, 601.2b, 601.2h
// Given: player 0 has three cards in their graveyard and holds Harvest Pyre ("As an additional
// cost to cast this spell, exile X cards from your graveyard. Harvest Pyre deals X damage to
// target creature."); player 1 controls Hill Giant (3/3).
// When: they cast it with X = 3, exiling the three cards.
// Expect: the graveyard is empty but for the Pyre, and the Giant is dealt 3 and dies.
#[test]
fn r601_2b_harvest_pyre_exiles_x_cards_for_x_damage() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Grizzly Bears", "Savannah Lions", "Ornithopter"])
        .battlefield(1, &["Hill Giant"]).hand(0, &["Harvest Pyre"]).build();
    let pyre = t.find_in(0, Zone::Hand, "Harvest Pyre");
    let gone: Vec<ObjId> = ["Grizzly Bears", "Savannah Lions", "Ornithopter"].iter().map(|n| t.find_in(0, Zone::Graveyard, n)).collect();
    let giant = t.find_in_battlefield("Hill Giant");
    t.g.players[0].pool = mana_pool("CR");
    t.g.act(0, Move::WithX(3, Box::new(paid("CR", Move::WithCosts(vec![gone], Box::new(Move::Cast { card: pyre, targets: vec![vec![Target::Object(giant)]] })))))).unwrap();
    t.resolve();
    t.expect().rules(["107.3a", "601.2h", "120.3", "704.5g"])
        .zone(0, Zone::Exile, &["Grizzly Bears", "Savannah Lions", "Ornithopter"]).zone(0, Zone::Graveyard, &["Harvest Pyre"])
        .zone(1, Zone::Graveyard, &["Hill Giant"]).check();
}

// Rules: 107.3a, 602.2b, 601.2h
// Given: player 0 controls Krav, the Unredeemed ("{B}, Sacrifice X creatures: Target player
// draws X cards and gains X life. Put X +1/+1 counters on Krav."), Grizzly Bears and Savannah
// Lions.
// When: they activate it with X = 2, sacrificing the Bears and the Lions, targeting themselves.
// Expect: they draw two cards and are at 22, and Krav has two +1/+1 counters.
#[test]
fn r602_2b_krav_sacrifices_x_creatures() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Krav, the Unredeemed", "Grizzly Bears", "Savannah Lions"]).build();
    let krav = t.find_in_battlefield("Krav, the Unredeemed");
    let fodder = vec![t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Savannah Lions")];
    let hand = t.g.players[0].hand.len();
    t.g.players[0].pool = mana_pool("B");
    t.g.act(0, Move::WithX(2, Box::new(paid("B", Move::Activate { source: krav, ability: 1, targets: vec![vec![Target::Player(0)]], paying: vec![fodder.clone()] })))).unwrap();
    order_graveyard(&mut t);
    t.resolve();
    t.expect().rules(["107.3a", "602.2b"]).life(0, 22).zone(0, Zone::Graveyard, &["Grizzly Bears", "Savannah Lions"]).check();
    cite!(["107.3a"]; assert_eq!(t.g.players[0].hand.len(), hand + 2));
    cite!(["107.3a"]; assert_eq!(t.g.counters(krav).get("+1/+1").copied(), Some(2)));
}

// Rules: 107.3a, 601.2b, 601.2h
// Given: player 0 holds Aether Tide ({X}{U}: "As an additional cost to cast this spell, discard X
// creature cards. Return X target creatures to their owners' hands."), Grizzly Bears and Wind
// Drake; player 1 controls Hill Giant.
// When: they cast it with X = 1, paying {1}{U} and discarding the Bears, targeting the Giant; and,
// on another board, discarding Shock, no creature card.
// Expect: the one X is both the {X} paid and the cards discarded: the Bears are in the graveyard
// and the Giant in its owner's hand; Shock does not pay the cost.
#[test]
fn r601_2b_aether_tide_reads_one_x_for_mana_and_discards() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Aether Tide", "Grizzly Bears", "Shock"]).battlefield(1, &["Hill Giant"]).build();
    let cast = |t: &mut T, discard: &str| {
        let (tide, card, giant) = (t.find_in(0, Zone::Hand, "Aether Tide"), t.find_in(0, Zone::Hand, discard), t.find_in_battlefield("Hill Giant"));
        t.g.players[0].pool = mana_pool("CU");
        t.g.act(0, Move::WithX(1, Box::new(paid("CU", Move::WithCosts(vec![vec![card]], Box::new(Move::Cast { card: tide, targets: vec![vec![Target::Object(giant)]] })))))).map(|_| ()).map_err(|e| format!("{e:?}"))
    };
    let mut t = board();
    cast(&mut t, "Grizzly Bears").unwrap();
    t.resolve();
    t.expect().rules(["107.3a", "601.2h"]).zone(0, Zone::Graveyard, &["Grizzly Bears", "Aether Tide"]).zone(1, Zone::Hand, &["Hill Giant"]).check();

    let mut t = board();
    let refused = cast(&mut t, "Shock");
    cite!(["601.2h"]; assert!(refused.as_ref().is_err_and(|e| e.contains("Shock is not what that cost asks for")), "{refused:?}"));
}
