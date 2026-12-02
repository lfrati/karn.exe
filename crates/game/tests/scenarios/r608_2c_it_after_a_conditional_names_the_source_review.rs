//! Review of "it" after a conditional naming the source (Toolcraft Exemplar's change): The
//! Emperor of Palamecia ("Then if it has three or more +1/+1 counters on it, transform it.").
//! Before it, "it" read the spell that triggered it. (Ral, Monsoon Mage's "return him" changed
//! the same way; its back face does not run, so the card cannot be played here.) Every card is
//! read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["The Emperor of Palamecia", "Inspiration"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 603.4, 608.2c, 701.27a
// Given: player 0's The Emperor of Palamecia with no or two +1/+1 counters; Inspiration
// ({3}{U}, "Target player draws two cards.") in player 0's hand.
// When: player 0 casts Inspiration spending four mana, and the trigger resolves.
// Expect: the Emperor gets a counter; with three it transforms, with one it does not.
#[test]
fn r608_2c_the_emperor_transforms_itself_with_three_counters() {
    for (before, transformed) in [(0, false), (2, true)] {
        let mut t = Board::new(2).battlefield(0, &["The Emperor of Palamecia"]).hand(0, &["Inspiration"]).fill(10).build();
        let emperor = t.find_in_battlefield("The Emperor of Palamecia");
        if before > 0 { t.g.put_counters(emperor, "+1/+1", before); }
        t.mana(0, "{2}{U}{U}").cast(0, "Inspiration", vec![Tgt::Player(0)], mana_pool("CCUU")).unwrap();
        cite!(["603.4"]; case: before; assert_eq!(t.g.stack.len(), 2));
        t.pass_all();
        let case = format!("{before} counters");
        cite!(["608.2c"]; case: case.clone(); assert_eq!(t.g.counters(emperor).get("+1/+1").copied(), Some(before + 1)));
        cite!(["701.27a"]; case: case; assert_eq!(t.g.obj(emperor).transformed, transformed));
    }
}
