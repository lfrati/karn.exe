//! "Target player reveals a card at random from their hand": no player chooses which card is
//! revealed; it is picked at random among the cards of that hand, as a card discarded at random
//! is (701.9b), and stays in that hand (701.20b). What the text says of "that card" after is
//! said of the card picked: Planeswalker's Fury deals damage equal to its mana value.
//! Cursed Scroll compares it with a name chosen before it (201.4).
use crate::support;
use game::binding::Value;
use game::simulation::Simulation;
use game::start::{CapturedRandom, RandomKind, RandomOutcome};
use support::*;

/// Planeswalker's Fury's ability activated at player 1 and passed by its controller: player
/// 1's pass resolves it.
fn fury(cards: &[&str]) -> T {
    let mut t = Board::new(2).battlefield(0, &["Planeswalker's Fury"]).hand(1, cards).build();
    t.mana(0, "{3}{R}").activate(0, "Planeswalker's Fury", 0, vec![player(1)], mana_pool("CCCR")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t
}

// Rules: 701.9b, 701.20b
// Given: Planeswalker's Fury aimed at player 1, who holds Hill Giant and Lightning Bolt; the
// random outcome is the order Hill Giant, Lightning Bolt.
// When: it resolves.
// Expect: Hill Giant is the card revealed: player 1 is dealt 4 damage, its mana value, and
// both cards stay in that hand.
#[test]
fn r701_20_planeswalkers_fury_deals_the_mana_value_of_the_card_picked_at_random() {
    let t = fury(&["Hill Giant", "Lightning Bolt"]);
    let [giant, bolt] = ["Hill Giant", "Lightning Bolt"].map(|n| t.find_in(1, Zone::Hand, n));
    let mut sim = Simulation::new(t.g);
    let request = sim.request().unwrap().unwrap().clone();
    assert_eq!(request.player, 1);
    let receipt = RandomOutcome::RandomOrder { player: Some(1), order: vec![giant, bolt] };
    let unused = sim.respond_with_random(request.id, 1, Move::Pass, vec![receipt], false).unwrap();
    cite!(["701.9b"]; assert!(unused.is_empty(), "the random pick consumed its outcome"));
    let g = sim.game().unwrap();
    cite!(["701.9b"]; assert_eq!(g.players[1].life, 16));
    cite!(["701.20b"]; assert_eq!(g.players[1].hand.len(), 2));
}

// Rules: 701.9b
// Given: Planeswalker's Fury aimed at player 1, who holds three cards.
// When: it resolves with the engine's own random numbers.
// Expect: one random outcome of all three cards is drawn, and no one is asked which card is
// revealed.
#[test]
fn r701_20_planeswalkers_fury_asks_no_one_which_card() {
    let t = fury(&["Hill Giant", "Lightning Bolt", "Mountain"]);
    let mut sim = Simulation::new(t.g);
    let request = sim.request().unwrap().unwrap().clone();
    let captured = sim.respond_capturing_random(request.id, 1, Move::Pass).unwrap();
    let [CapturedRandom::Order { kind: RandomKind::RandomOrder, player: 1, position: None, order }] = captured.as_slice() else {
        panic!("one random order of player 1's cards: {captured:?}")
    };
    cite!(["701.9b"]; assert_eq!(order.len(), 3, "every card of the hand can be picked"));
    let g = sim.game().unwrap();
    cite!(["701.9b"]; assert!(g.decision.is_none() && g.stack.is_empty(), "no one chooses: {:?}", g.decision));
    assert!([16, 17, 20].contains(&g.players[1].life));
}

// Rules: 701.9b
// Given: Planeswalker's Fury aimed at player 1, whose hand is empty.
// When: it resolves.
// Expect: no card is revealed and no damage is dealt.
#[test]
fn r701_20_an_empty_hand_reveals_nothing() {
    let mut t = fury(&[]);
    t.g.act(1, Move::Pass).unwrap();
    assert!(t.g.stack.is_empty());
    cite!(["701.9b"]; assert_eq!(t.g.players[1].life, 20));
}

/// Cursed Scroll activated by player 0 at player 1 and passed by both: player 0 is asked for a
/// card name.
fn scroll(hand: &[&str]) -> T {
    let mut t = Board::new(2).battlefield(0, &["Cursed Scroll"]).hand(0, hand).build();
    t.mana(0, "{3}").activate(0, "Cursed Scroll", 0, vec![player(1)], mana_pool("CCC")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    t
}
fn name(n: &str) -> Move { Move::Choose(Answer::Value(Value::CardName(n.into()))) }

// Rules: 201.4, 701.20b
// Given: Cursed Scroll aimed at player 1; player 0's hand is one Lightning Bolt.
// When: player 0 names Lightning Bolt, and the card revealed at random is that Bolt.
// Expect: the revealed card has the chosen name: player 1 is dealt 2 damage, and the Bolt stays
// in player 0's hand.
#[test]
fn r701_20_cursed_scroll_deals_damage_when_the_card_revealed_has_the_chosen_name() {
    let mut t = scroll(&["Lightning Bolt"]);
    t.g.act(0, name("Lightning Bolt")).unwrap();
    t.expect().rules(["201.4", "701.20b"]).life(1, 18).zone(0, Zone::Hand, &["Lightning Bolt"]).check();
}

// Rules: 201.4
// Given: Cursed Scroll aimed at player 1; player 0's hand is one Lightning Bolt.
// When: player 0 names Hill Giant.
// Expect: the card revealed has another name: no damage is dealt.
#[test]
fn r701_20_cursed_scroll_deals_nothing_when_the_name_differs() {
    let mut t = scroll(&["Lightning Bolt"]);
    t.g.act(0, name("Hill Giant")).unwrap();
    t.expect().rules(["201.4"]).life(1, 20).check();
}
