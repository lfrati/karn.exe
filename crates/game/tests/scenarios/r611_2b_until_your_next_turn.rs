//! "Target creature gets -2/-1 until your next turn.": a continuous effect of a resolved
//! ability that lasts through the other players' turns and ends as its controller's next turn
//! begins (611.2b), or, once that player has left the game, as that turn would have begun
//! (800.4m).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Liliana, the Last Hope", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's Liliana, the Last Hope uses her +1 on this creature, which resolves.
fn shrink(t: &mut T, creature: ObjId) {
    let liliana = t.find_in_battlefield("Liliana, the Last Hope");
    t.g.act(0, Move::Activate { source: liliana, ability: 0, targets: vec![vec![Target::Object(creature)]], paying: vec![] }).unwrap();
    t.resolve();
}

// Rules: 611.2b
// Given: player 0's Liliana, the Last Hope; player 1's Hill Giant (3/3).
// When: Liliana's +1 gives the Giant -2/-1 until player 0's next turn.
// Expect: the Giant is 1/2 through player 1's turn and 3/3 again in player 0's next turn.
#[test]
fn r611_2b_until_your_next_turn_lasts_through_the_opponents_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Liliana, the Last Hope"]).counters("Liliana, the Last Hope", "loyalty", 3)
        .battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    shrink(&mut t, giant);
    cite!(["611.2b"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(1), Some(2))));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2b"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(1), Some(2)), "it lasts through player 1's turn"));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(3), Some(3)), "over as player 0's next turn begins"));
}

// Rules: 800.4m
// Given: three players; player 0's Liliana, the Last Hope gave player 1's Hill Giant -2/-1
// until player 0's next turn.
// When: player 0 concedes during player 1's turn.
// Expect: the Giant stays 1/2 through player 2's turn and is 3/3 in player 1's next turn,
// past the seat where player 0's turn would have begun.
#[test]
fn r800_4m_until_your_next_turn_of_a_departed_player_ends_where_it_would_have_begun() {
    let mut t = Board::new(3).fill(8).at(Part::PrecombatMain).battlefield(0, &["Liliana, the Last Hope"]).counters("Liliana, the Last Hope", "loyalty", 3)
        .battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    shrink(&mut t, giant);
    t.to_no_combat(1, Part::PrecombatMain);
    t.expect_losses(&[0]);
    t.g.act(0, Move::Concede).unwrap();
    t.to_no_combat(2, Part::PrecombatMain);
    cite!(["800.4m"]; assert_eq!(t.g.power(giant), Some(1), "player 0's turn would not have begun yet"));
    t.to_no_combat(1, Part::Upkeep);
    cite!(["800.4m"]; assert_eq!(t.g.power(giant), Some(3)));
}
