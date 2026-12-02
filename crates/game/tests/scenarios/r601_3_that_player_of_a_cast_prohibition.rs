//! Lavinia, Azorius Renegade ("Each opponent can't cast noncreature spells with mana value
//! greater than the number of lands that player controls. Whenever an opponent casts a spell,
//! if no mana was spent to cast it, counter that spell."): "that player" is the opponent who
//! would cast, and the spells are as they would be cast (601.3). Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Lavinia, Azorius Renegade", "Divination", "Opt", "Hill Giant", "Ornithopter", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 controls Lavinia; player 1 controls `lands` Islands and holds `hand`; it is
/// player `active`'s precombat main phase.
fn board(active: usize, lands: usize, hand: &[&str]) -> T {
    let islands = vec!["Island"; lands];
    let mut t = Board::new(2).battlefield(0, &["Lavinia, Azorius Renegade"]).battlefield(1, &islands).hand(0, hand).hand(1, hand).fill(10).build();
    t.to_no_combat(active, Part::PrecombatMain);
    t
}

// Rules: 601.3, 101.2
// Given: player 0's Lavinia; player 1 controls two Islands.
// When: player 1 casts Divination ({2}{U}, a sorcery), Opt ({U}, an instant) and Hill Giant
// ({3}{R}, a creature).
// Expect: Divination (mana value 3, more than two lands) is refused; Opt (1) and the Giant
// (a creature) are cast.
#[test]
fn r601_3_lavinia_counts_the_lands_of_the_opponent_who_would_cast() {
    let mut t = board(1, 2, &["Divination", "Opt", "Hill Giant"]);
    t.mana(1, "{2}{U}");
    cite!(["601.3", "101.2"]; refused("an effect prohibits casting that spell (601.3)"): t.cast(1, "Divination", vec![], mana_pool("CCU")).map(|_| ()));
    let mut opt = board(1, 2, &["Opt"]);
    opt.mana(1, "{U}");
    cite!(["601.3"]; ok: opt.cast(1, "Opt", vec![], mana_pool("U")).map(|_| ()));
    let mut giant = board(1, 2, &["Hill Giant"]);
    giant.mana(1, "{3}{R}");
    cite!(["601.3"]; ok: giant.cast(1, "Hill Giant", vec![], mana_pool("CCCR")).map(|_| ()));
}

// Rules: 601.3
// Given: player 0's Lavinia; player 1 controls three Islands, player 0 none.
// When: player 1 casts Divination; player 0 casts Divination.
// Expect: both are cast: three lands allow mana value 3, and Lavinia's controller is not an
// opponent of theirs.
#[test]
fn r601_3_lavinia_allows_as_many_as_that_player_has_lands_and_not_its_controller() {
    let mut t = board(1, 3, &["Divination"]);
    t.mana(1, "{2}{U}");
    cite!(["601.3"]; ok: t.cast(1, "Divination", vec![], mana_pool("CCU")).map(|_| ()));
    let mut mine = board(0, 0, &["Divination"]);
    mine.mana(0, "{2}{U}");
    cite!(["601.3"]; ok: mine.cast(0, "Divination", vec![], mana_pool("CCU")).map(|_| ()));
}

// Rules: 603.4, 701.6
// Given: player 0's Lavinia.
// When: player 1 casts Ornithopter ({0}) with no mana, and Hill Giant paying {3}{R}.
// Expect: Lavinia's ability counters Ornithopter; the Giant resolves.
#[test]
fn r603_4_lavinia_counters_a_spell_cast_with_no_mana() {
    let mut t = board(1, 0, &["Ornithopter", "Hill Giant"]);
    t.cast(1, "Ornithopter", vec![], mana_pool("")).unwrap();
    for _ in 0..6 { if t.g.stack.is_empty() { break; } t.pass_all(); }
    t.mana(1, "{3}{R}").cast(1, "Hill Giant", vec![], mana_pool("CCCR")).unwrap();
    for _ in 0..6 { if t.g.stack.is_empty() { break; } t.pass_all(); }
    t.expect().rules(["603.4", "701.6"]).zone(1, Zone::Graveyard, &["Ornithopter"]).check();
    t.expect().rules(["603.4"]).zone(1, Zone::Battlefield, &["Hill Giant"]).check();
}
