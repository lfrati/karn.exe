//! Review of batch 54's "you may cast that card" for its costs (4b30cdd) past its builder test,
//! with Chandra, Torch of Defiance and Vaan, Street Thief and their rulings, on the side that must
//! not change: timing permissions of the card's type are ignored while the ability resolves, the
//! card can't be cast later in the turn, and a spell cast that you don't own is one Vaan counts.
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra, Torch of Defiance", "Vaan, Street Thief", "Grizzly Bears", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Chandra (loyalty 4) on player 0's battlefield with `top` on their library; her first ability
/// is activated and resolves to its offer.
fn chandra(top: &str) -> (T, ObjId) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chandra, Torch of Defiance"]).library(0, &[top])
        .counters("Chandra, Torch of Defiance", "loyalty", 4).build();
    t.activate(0, "Chandra, Torch of Defiance", 0, vec![], mana_pool("")).unwrap();
    t.pass_all();
    let Some((0, Asked::Cast { cards })) = t.asked() else { panic!("not an offer to cast: {:?}", t.asked()) };
    assert_eq!(cards.len(), 1);
    (t, cards[0])
}

// Rules: 608.2g, 302.1
// Given: Grizzly Bears on top of player 0's library; Chandra, Torch of Defiance ("+1: Exile the
// top card of your library. You may cast that card. If you don't, Chandra deals 2 damage to each
// opponent.").
// When: her ability resolves and player 0 casts the Bears for {1}{G}, the ability still on the stack.
// Expect: the ruling: timing permissions based on the card's type are ignored: the creature spell
// is cast, no damage is dealt, and the Bears enter.
#[test]
fn r608_2g_chandra_casts_a_creature_while_her_ability_resolves() {
    let (mut t, bears) = chandra("Grizzly Bears");
    t.mana(0, "{1}{G}");
    cite!(["608.2g", "302.1"]; ok: t.g.act(0, Move::Paying(mana_pool("{1}{G}"), Box::new(Move::Cast { card: bears, targets: vec![] }))));
    cite!(["608.2c"]; assert_eq!(t.g.players[1].life, 20));
    t.resolve();
    t.expect().rules(["608.2g"]).zone(0, Zone::Battlefield, &["Chandra, Torch of Defiance", "Grizzly Bears"]).check();
}

// Rules: 608.2g, 601.3
// Given: Lightning Bolt on top of player 0's library; Chandra.
// When: player 0 declines to cast it; later in the turn, with {R}, tries to cast it from exile.
// Expect: the ruling: you can't wait to cast it later in the turn: 2 damage dealt, and the Bolt
// stays exiled.
#[test]
fn r608_2g_chandras_card_cant_be_cast_later() {
    let (mut t, bolt) = chandra("Lightning Bolt");
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    assert_eq!(t.g.players[1].life, 18);
    t.mana(0, "{R}");
    cite!(["608.2g", "601.3"]; refused("no rule or effect lets you cast it from there"): t.g.clone().act(0, Move::Paying(mana_pool("{R}"), Box::new(Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }))));
}

// Rules: 608.2g, 122.1
// Given: player 0 controls Vaan, Street Thief (2/2 Human Scout, "Whenever one or more Scouts,
// Pirates, and/or Rogues you control deal combat damage to a player, exile the top card of that
// player's library. You may cast it. If you don't, create a Treasure token." and "Whenever you
// cast a spell you don't own, put a +1/+1 counter on each Scout, Pirate, and Rogue you control.");
// Lightning Bolt on top of player 1's library.
// When: Vaan attacks player 1 unblocked; player 0 casts the exiled Bolt at player 1.
// Expect: player 1 at 15 (2 combat, 3 Bolt); the Bolt is a spell player 0 doesn't own: Vaan gets a
// +1/+1 counter (3/3); no Treasure; the Bolt goes to player 1's graveyard.
#[test]
fn r608_2g_vaan_casts_the_opponents_card_and_counts_it() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Vaan, Street Thief"]).library(1, &["Lightning Bolt"]).build();
    let vaan = t.find_in_battlefield("Vaan, Street Thief");
    let mut cast = false;
    for _ in 0..200 {
        if t.g.part == Part::PostcombatMain && t.g.stack.is_empty() { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![(vaan, Target::Player(1))])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((0, Asked::Cast { cards })) => {
                    assert!(!cast);
                    cast = true;
                    cite!(["608.2g"]; assert_eq!(t.g.obj(cards[0]).owner, 1));
                    t.mana(0, "{R}");
                    t.g.act(0, Move::Paying(mana_pool("{R}"), Box::new(Move::Cast { card: cards[0], targets: vec![vec![Target::Player(1)]] }))).unwrap();
                }
                _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
            },
        }
    }
    assert!(cast, "Vaan offered the exiled card");
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 15));
    cite!(["122.1"]; assert_eq!((t.g.power(vaan), t.g.toughness(vaan)), (Some(3), Some(3))));
    t.expect().rules(["608.2g"]).zone(0, Zone::Battlefield, &["Vaan, Street Thief"]).zone(1, Zone::Graveyard, &["Lightning Bolt"]).check();
}
