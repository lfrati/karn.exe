//! Review of "any player may" (7765a31) past the r101_4 check, with Phantasmagorian and its
//! rulings, on the side that must not change: the active player is offered it first, a player
//! with fewer than three cards in hand can't take it, and one who discards counters the spell.
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Phantasmagorian", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Phantasmagorian ("When you cast this spell, any player may discard three cards.
/// If a player does, counter Phantasmagorian.") with three Hill Giants left in hand; player 1 holds
/// `cards` Grizzly Bears. Each player
/// asked answers `answers[p]`, discarding the first three cards of their hand. Who was asked, in
/// order.
fn cast(cards: usize, answers: [bool; 2]) -> (T, Vec<usize>) {
    let hand1 = vec!["Grizzly Bears"; cards];
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Phantasmagorian", "Hill Giant", "Hill Giant", "Hill Giant"]).hand(1, &hand1).build();
    t.mana(0, "{5}{B}{B}").cast(0, "Phantasmagorian", vec![], mana_pool("CCCCCBB")).unwrap();
    let mut asked = Vec::new();
    for _ in 0..20 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { asked.push(p); t.answer(p, if answers[p] { Answer::Yes } else { Answer::No }).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Objects { count, .. }) => { let three = t.g.players[p].hand[..count].to_vec(); t.answer(p, Answer::Objects(three)).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    (t, asked)
}

// Rules: 101.4, 701.9a
// Given: player 1 holds two cards.
// When: player 0 casts Phantasmagorian and declines to discard.
// Expect: the ruling: the active player is offered it first; player 1 can't discard three cards
// they don't have and is not asked: the Phantasmagorian resolves.
#[test]
fn r101_4_phantasmagorian_not_offered_to_a_player_without_three_cards() {
    let (t, asked) = cast(2, [false, true]);
    cite!(["101.4"]; assert_eq!(asked, [0]));
    t.expect().rules(["101.4"]).zone(0, Zone::Battlefield, &["Phantasmagorian"]).zone(1, Zone::Hand, &["Grizzly Bears", "Grizzly Bears"]).check();
}

// Rules: 101.4, 701.6a
// Given: player 1 holds four cards.
// When: player 0 casts Phantasmagorian and declines; player 1 discards three.
// Expect: player 1 is asked after player 0; Phantasmagorian is countered, into player 0's
// graveyard; player 1 has one card left.
#[test]
fn r701_6a_phantasmagorian_countered_when_an_opponent_discards() {
    let (t, asked) = cast(4, [false, true]);
    cite!(["101.4"]; assert_eq!(asked, [0, 1]));
    t.expect().rules(["701.6a"]).zone(0, Zone::Graveyard, &["Phantasmagorian"]).zone(1, Zone::Hand, &["Grizzly Bears"]).check();
    cite!(["701.9a"]; assert_eq!(t.g.players[1].graveyard.len(), 3));
}
