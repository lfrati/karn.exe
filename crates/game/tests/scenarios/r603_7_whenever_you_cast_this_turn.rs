//! "Whenever you cast a creature spell this turn, draw a card." (Glimpse of Nature): a delayed
//! triggered ability that watches for an event of whatever is so as it happens, until the turn
//! ends, controlled by the player who made it (603.7a, 603.7b, 603.7d). Every card is read from
//! its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Glimpse of Nature", "Rediscover the Way", "Llanowar Elves", "Lightning Bolt", "Ambush Viper"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve the whole stack.
fn resolve_all(t: &mut T) {
    while !t.g.stack.is_empty() { t.resolve(); }
}

// Rules: 603.7a, 603.7b, 603.7d
// Given: player 0 holds Glimpse of Nature, Llanowar Elves, Lightning Bolt and Ambush Viper;
// player 1 holds another Ambush Viper.
// When: player 0 casts Glimpse of Nature, then Llanowar Elves, then Lightning Bolt; player 1
// casts their Ambush Viper in response to the Bolt; on player 1's turn player 0 casts their own
// Ambush Viper.
// Expect: player 0 draws one card, for the Elves: not for the Bolt (not a creature spell),
// not for player 1's Viper (they didn't cast it), not for their own Viper on the next turn (the
// ability lasted only this turn).
#[test]
fn r603_7b_glimpse_of_nature_draws_for_your_creature_spells_this_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain)
        .hand(0, &["Glimpse of Nature", "Llanowar Elves", "Lightning Bolt", "Ambush Viper"]).hand(1, &["Ambush Viper"]).build();
    t.mana(0, "{G}").cast(0, "Glimpse of Nature", vec![], mana_pool("{G}")).unwrap();
    resolve_all(&mut t);
    let before = t.g.players[0].hand.len();
    t.mana(0, "{G}").cast(0, "Llanowar Elves", vec![], mana_pool("{G}")).unwrap();
    resolve_all(&mut t);
    cite!(["603.7a", "603.7b"]; assert_eq!(t.g.players[0].hand.len(), before, "the Elves left the hand, and one card was drawn for them"));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("{R}")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{1}{G}").cast(1, "Ambush Viper", vec![], mana_pool("{1}{G}")).unwrap();
    resolve_all(&mut t);
    cite!(["603.7d"]; assert_eq!(t.g.players[0].hand.len(), before - 1, "nothing drawn for the Bolt or player 1's Viper"));
    t.to_no_combat(1, Part::PrecombatMain);
    t.g.act(1, Move::Pass).unwrap();
    assert!(matches!(t.g.asked(), Some((0, Asked::Priority))), "player 0 gets priority on player 1's turn: {:?}", t.g.asked());
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{1}{G}").cast(0, "Ambush Viper", vec![], mana_pool("{1}{G}")).unwrap();
    resolve_all(&mut t);
    cite!(["603.7b"]; assert_eq!(t.g.players[0].hand.len(), hand - 1, "nothing drawn on a later turn"));
}
