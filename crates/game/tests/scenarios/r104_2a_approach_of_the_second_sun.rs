//! Approach of the Second Sun: "If this spell was cast from your hand and you've cast another
//! spell named Approach of the Second Sun this game, you win the game. Otherwise, put Approach
//! of the Second Sun into its owner's library seventh from the top and you gain 7 life." What
//! was cast this game is every spell its caster cast (601.2a), the first one countered or
//! not; a card that changed zones is another object (400.7, rulings of 2017-04-18).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Approach of the Second Sun", "Cancel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn approach(t: &mut T) {
    let card = t.find_in(0, Zone::Hand, "Approach of the Second Sun");
    t.g.players[0].pool = mana_pool("CCCCCCW");
    t.g.act(0, paid("CCCCCCW", Move::Cast { card, targets: vec![] })).unwrap();
}

// Rules: 104.2a, 601.2a, 400.7
// Given: player 0 holds Approach of the Second Sun, with ten cards in their library.
// When: they cast it, and it resolves; then they draw seven cards, it among them, and cast it
// a second time.
// Expect: the first time, it goes seventh from the top of the library and they gain 7 life;
// the second time, that same card is another spell, and they win the game.
#[test]
fn r104_2a_the_second_approach_wins() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun"]).build();
    approach(&mut t);
    t.resolve();
    let library = &t.g.players[0].library;
    cite!(["104.2a", "401.4"]; assert_eq!(t.g.obj(library[library.len() - 7]).chars.name, "Approach of the Second Sun"));
    t.expect().rules(["104.2a"]).life(0, 27).check();
    cite!(["104.2a"]; assert!(!t.g.players[1].lost));
    // the same card, drawn again, is another object (400.7)
    t.g.draw(0, 7);
    t.expect_losses(&[1]);
    approach(&mut t);
    let ended = t.settle();
    cite!(["104.2a", "601.2a", "400.7"]; assert!(matches!(ended, Boundary::Ended(Some(0))) && t.g.players[1].lost, "the second Approach wins: {ended:?}"));
}

// Rules: 104.2a, 601.2a
// Given: player 0 holds two Approach of the Second Sun; player 1 holds Cancel.
// When: player 0 casts the first and player 1 counters it; then player 0 casts the second.
// Expect: the first one was cast, countered or not: the second wins (ruling of 2017-04-18).
#[test]
fn r104_2a_a_countered_first_approach_still_counts() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun", "Approach of the Second Sun"])
        .hand(1, &["Cancel"]).build();
    let first = t.g.players[0].hand[0];
    t.g.players[0].pool = mana_pool("CCCCCCW");
    t.g.act(0, paid("CCCCCCW", Move::Cast { card: first, targets: vec![] })).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    let cancel = t.find_in(1, Zone::Hand, "Cancel");
    t.g.players[1].pool = mana_pool("CUU");
    let spell = *t.g.stack.last().expect("the first Approach is on the stack");
    t.g.act(1, paid("CUU", Move::Cast { card: cancel, targets: vec![vec![Target::Object(spell)]] })).unwrap();
    t.resolve();
    cite!(["601.2a"]; assert!(!t.g.stack.iter().any(|o| t.g.obj(*o).chars.name == "Approach of the Second Sun")));
    t.expect_losses(&[1]);
    approach(&mut t);
    let ended = t.settle();
    cite!(["104.2a", "601.2a"]; assert!(matches!(ended, Boundary::Ended(Some(0))) && t.g.players[1].lost, "the countered Approach was cast: {ended:?}"));
}

// Rules: 104.2a
// Given: player 0 holds Approach of the Second Sun and has cast none before.
// When: they cast it.
// Expect: no other was cast: they do not win, and gain 7 life.
#[test]
fn r104_2a_the_first_approach_does_not_win() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun"]).build();
    approach(&mut t);
    t.resolve();
    cite!(["104.2a"]; assert!(!t.g.players[1].lost));
    t.expect().rules(["104.2a"]).life(0, 27).check();
}
