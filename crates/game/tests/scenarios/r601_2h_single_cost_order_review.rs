//! Review of 59fd0dc: a cost whose components the rules leave in one order is paid as it is, with
//! no copy of the game to see first whether it is refused (601.2h). A refused one changes
//! nothing (the move's own check, in debug builds, against the game as it was), and a paid one
//! pays every component without asking the order. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Skirsdag Cultist", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Skirsdag Cultist ("{R}, {T}, Sacrifice a creature: This creature deals 2 damage to any
/// target.") sacrificing itself: tapping it comes before sacrificing it, the one order left.
fn activate(t: &mut T, cultist: ObjId) -> Result<(), String> {
    t.mana(0, "{R}");
    t.g.act(0, paid("R", Move::Activate { source: cultist, ability: 0, targets: vec![vec![Target::Player(1)]], paying: vec![vec![cultist]] }))
}
/// What a refused payment must leave as it was.
fn state(t: &T, cultist: ObjId) -> (Zone, bool, u32, usize, i32) {
    (t.g.obj(cultist).zone, t.g.obj(cultist).tapped, t.g.players[0].pool.total(), t.g.stack.len(), t.g.players[1].life)
}

// Rules: 601.2h, 302.6, 602.5a, 107.5
// Given: player 0 controls Skirsdag Cultist, tapped; on another board, one cast this turn.
// When: player 0 activates it with {R}, sacrificing the Cultist itself.
// Expect: refused; the Cultist stays, the {R} stays in the pool, nothing goes on the stack.
#[test]
fn r601_2h_a_single_order_refused_leaves_the_game_unchanged() {
    for sick in [false, true] {
        let mut t = if sick {
            let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Skirsdag Cultist"]).build();
            t.mana(0, "{2}{R}{R}").cast(0, "Skirsdag Cultist", vec![], mana_pool("CCRR")).unwrap();
            t.resolve();
            t
        } else {
            Board::new(2).fill(5).at(Part::PrecombatMain).tapped(0, &["Skirsdag Cultist"]).build()
        };
        let cultist = t.find_in_battlefield("Skirsdag Cultist");
        let result = activate(&mut t, cultist);
        if sick {
            cite!(["601.2h", "302.6", "602.5a"]; case: sick; refused("has not been under your control since your turn began (602.5a)"): result);
        } else {
            cite!(["601.2h", "107.5"]; case: sick; refused("Skirsdag Cultist can't pay {T} as it is (107.5, 118.3)"): result);
        }
        cite!(["601.2h"]; case: sick; assert_eq!(state(&t, cultist), (Zone::Battlefield, !sick, 1, 0, 20)));
    }
}

// Rules: 601.2h, 113.7a
// Given: player 0 controls Skirsdag Cultist and Grizzly Bears, untapped since the turn began.
// When: player 0 activates the Cultist with {R}, sacrificing the Cultist itself.
// Expect: no order is asked; the {R} is spent, the Cultist is sacrificed, and its ability deals 2
// to player 1; the Bears stay.
#[test]
fn r601_2h_a_single_order_is_paid_without_asking() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Skirsdag Cultist", "Grizzly Bears"]).build();
    let cultist = t.find_in_battlefield("Skirsdag Cultist");
    cite!(["601.2h"]; ok: activate(&mut t, cultist));
    cite!(["601.2h"]; assert!(matches!(t.asked(), Some((_, game::legal::Asked::Priority))), "{:?}", t.asked()));
    assert_eq!(t.g.players[0].pool.total(), 0);
    t.resolve();
    t.expect().rules(["601.2h", "113.7a"]).contains(0, Zone::Graveyard, "Skirsdag Cultist").contains(0, Zone::Battlefield, "Grizzly Bears").life(1, 18).check();
}
