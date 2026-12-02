//! Review of "half X damage, rounded …" (6974646) past the r107_1a checks: Banshee at X = 0 and
//! at an odd X aimed at a creature, and Eternal Flame at an odd and an even count of Mountains,
//! with the players and objects that must not change asserted. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Banshee", "Eternal Flame", "Mountain", "Hill Giant", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's Banshee ("{X}, {T}: This creature deals half X damage, rounded down, to any target,
/// and half X damage, rounded up, to you.") activated for `x` at `at`; player 1 controls Hill Giant.
fn banshee(x: u32, at: impl Fn(&T) -> Target) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Banshee"]).battlefield(1, &["Hill Giant"]).build();
    let source = t.find_in_battlefield("Banshee");
    let target = at(&t);
    let units = "C".repeat(x as usize);
    t.g.players[0].pool = mana_pool(&units);
    t.g.act(0, paid(&units, Move::WithX(x, Box::new(Move::Activate { source, ability: 0, targets: vec![vec![target]], paying: vec![] })))).unwrap();
    t.resolve();
    t
}

// Rules: 107.1a, 107.3
// Given: as above.
// When: player 0 activates Banshee for X = 0 at player 1.
// Expect: half of 0 is 0 both ways: both players at 20, the Banshee tapped and undamaged.
#[test]
fn r107_1a_banshee_at_x_zero_deals_nothing() {
    let t = banshee(0, |_| Target::Player(1));
    cite!(["107.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 20)));
    t.expect().rules(["107.1a"]).tapped("Banshee", true).check();
    assert_eq!(t.g.obj(t.find_in_battlefield("Banshee")).damage, 0);
}

// Rules: 107.1a
// Given: as above.
// When: player 0 activates Banshee for X = 3 at the Hill Giant.
// Expect: 1 (3/2 rounded down) to the Giant, 2 (rounded up) to player 0; player 1 at 20 and the
// Banshee undamaged.
#[test]
fn r107_1a_banshee_at_an_odd_x_rounds_a_creatures_half_down() {
    let t = banshee(3, |t| Target::Object(t.find_in_battlefield("Hill Giant")));
    cite!(["107.1a"]; assert_eq!(t.g.obj(t.find_in_battlefield("Hill Giant")).damage, 1));
    cite!(["107.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (18, 20)));
    assert_eq!(t.g.obj(t.find_in_battlefield("Banshee")).damage, 0, "the Banshee is not \"you\"");
}

// Rules: 107.1a, 608.2h
// Given: player 0 controls one Mountain, and on another board four, and holds Eternal Flame
// ("deals X damage to target opponent or planeswalker and half X damage, rounded up, to you, where
// X is the number of Mountains you control."); player 1 controls Grizzly Bears.
// When: player 0 casts it at player 1.
// Expect: one Mountain: 1 to player 1 and 1 (half of 1 rounded up) to player 0; four: 4 and 2.
// The Bears are dealt nothing either way.
#[test]
fn r107_1a_eternal_flame_rounds_your_half_up_at_odd_and_even_counts() {
    for (mountains, to_them, to_you) in [(1usize, 1, 1), (4, 4, 2)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &vec!["Mountain"; mountains]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Eternal Flame"]).build();
        t.mana(0, "{2}{R}{R}").cast(0, "Eternal Flame", vec![player(1)], mana_pool("CCRR")).unwrap();
        t.resolve();
        cite!(["107.1a"]; case: mountains; assert_eq!((t.g.players[1].life, t.g.players[0].life), (20 - to_them, 20 - to_you)));
        assert_eq!(t.g.obj(t.find_in_battlefield("Grizzly Bears")).damage, 0, "the Bears are dealt nothing");
    }
}
