//! Review of "X of the spell that was cast" (f917107) past the r107_3e check, with real cards and
//! their rulings, on the side that must not change: {X}{X} counts X once, X = 0 leaves a 0/0 that
//! dies, a countered spell's X is still known, an opponent's spell doesn't trigger, and Nev counts
//! only the first such spell of the turn, even one cast before he arrived. Every card is read from
//! its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Zaxara, the Exemplary", "Nev, the Practical Dean", "Blaze", "Hangarback Walker", "Cancel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// `p` casts `name` with this X, paying X generic per {X} and the rest from `rest`.
fn cast_x(t: &mut T, p: usize, name: &str, x: u32, per_x: usize, rest: &str, targets: Vec<Vec<Target>>) {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    let units = format!("{}{rest}", "C".repeat(x as usize * per_x));
    t.g.players[p].pool = mana_pool(&units);
    t.g.act(p, paid(&units, Move::WithX(x, Box::new(Move::Cast { card, targets })))).unwrap();
}
fn hydras(t: &T) -> Vec<ObjId> { t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Hydra Token").collect() }

/// Zaxara, the Exemplary: "Whenever you cast a spell with {X} in its mana cost, create a 0/0 green
/// Hydra creature token, then put X +1/+1 counters on it."
fn zaxara(hand0: &[&str], hand1: &[&str], active: usize) -> T {
    Board::new(2).fill(10).at(Part::PrecombatMain).active(active).battlefield(0, &["Zaxara, the Exemplary"]).hand(0, hand0).hand(1, hand1).build()
}

// Rules: 107.3e, 107.3
// Given: player 0 controls Zaxara and holds Hangarback Walker ({X}{X}).
// When: player 0 casts the Walker with X = 2 (four mana).
// Expect: the ruling: the Hydra gets X counters, not twice X: two; the Walker enters with two.
#[test]
fn r107_3e_zaxara_xx_counts_x_once() {
    let mut t = zaxara(&["Hangarback Walker"], &[], 0);
    cast_x(&mut t, 0, "Hangarback Walker", 2, 2, "", vec![]);
    t.resolve();
    let hydra = hydras(&t);
    cite!(["107.3e"]; assert_eq!(hydra.iter().map(|h| t.g.counters(*h).get("+1/+1").copied()).collect::<Vec<_>>(), [Some(2)]));
    let walker = t.find_in_battlefield("Hangarback Walker");
    cite!(["107.3m"]; assert_eq!(t.g.counters(walker).get("+1/+1"), Some(&2)));
}

// Rules: 107.3e, 704.5f
// Given: player 0 controls Zaxara and holds Blaze ({X}{R}).
// When: player 0 casts Blaze at player 1 with X = 0.
// Expect: the ruling: the 0/0 Hydra dies; Blaze deals nothing.
#[test]
fn r704_5f_zaxara_x_0_hydra_dies() {
    let mut t = zaxara(&["Blaze"], &[], 0);
    cast_x(&mut t, 0, "Blaze", 0, 1, "R", vec![vec![Target::Player(1)]]);
    t.resolve();
    cite!(["704.5f"]; assert!(hydras(&t).is_empty()));
    assert_eq!(t.g.players[1].life, 20);
}

// Rules: 107.3e, 701.6a
// Given: player 0 controls Zaxara and holds Blaze; player 1 holds Cancel.
// When: player 0 casts Blaze with X = 3; with Zaxara's ability on the stack, player 1 counters
// Blaze.
// Expect: the ability uses Blaze's X as it last was on the stack: a Hydra with three counters;
// player 1 takes no damage.
#[test]
fn r107_3e_zaxara_a_countered_spells_x() {
    let mut t = zaxara(&["Blaze"], &["Cancel"], 0);
    cast_x(&mut t, 0, "Blaze", 3, 1, "R", vec![vec![Target::Player(1)]]);
    let blaze = *t.g.stack.iter().find(|o| t.g.obj(**o).chars.name == "Blaze").unwrap();
    assert_eq!(t.g.stack.len(), 2, "Zaxara's ability above Blaze");
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{1}{U}{U}").cast(1, "Cancel", vec![Tgt::Object(blaze)], mana_pool("CUU")).unwrap();
    t.resolve();
    assert!(t.g.stack.is_empty());
    cite!(["107.3e"]; assert_eq!(hydras(&t).iter().map(|h| t.g.counters(*h).get("+1/+1").copied()).collect::<Vec<_>>(), [Some(3)]));
    cite!(["701.6a"]; assert_eq!(t.g.players[1].life, 20));
}

// Rules: 603.2, 109.5
// Given: player 0 controls Zaxara; player 1 holds Blaze.
// When: in their turn, player 1 casts Blaze at player 0 with X = 2.
// Expect: "you cast": no Hydra; player 0 at 18.
#[test]
fn r603_2_zaxara_not_an_opponents_spell() {
    let mut t = zaxara(&[], &["Blaze"], 1);
    cast_x(&mut t, 1, "Blaze", 2, 1, "R", vec![vec![Target::Player(0)]]);
    t.resolve();
    cite!(["603.2"]; assert!(hydras(&t).is_empty()));
    assert_eq!(t.g.players[0].life, 18);
}

// Rules: 603.2, 107.3e
// Given: player 0 holds Blaze, Nev, the Practical Dean ("Whenever you cast your first spell with
// {X} in its mana cost each turn, put X +1/+1 counters on Nev.") and Hangarback Walker; then Nev
// on the battlefield with two Blazes.
// When: player 0 casts Blaze (X = 1), then Nev, then the Walker (X = 2); on another board, two
// Blazes (X = 1, then X = 3).
// Expect: the ruling: the first such spell was cast before Nev arrived: the Walker doesn't count:
// no counters. On the other board, the first Blaze gives one counter and the second none.
#[test]
fn r603_2_nev_only_the_first_x_spell_of_the_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Blaze", "Nev, the Practical Dean", "Hangarback Walker"]).build();
    cast_x(&mut t, 0, "Blaze", 1, 1, "R", vec![vec![Target::Player(1)]]);
    t.resolve();
    t.mana(0, "{2}{G}").cast(0, "Nev, the Practical Dean", vec![], mana_pool("CCG")).unwrap();
    t.resolve();
    cast_x(&mut t, 0, "Hangarback Walker", 2, 2, "", vec![]);
    t.resolve();
    let nev = t.find_in_battlefield("Nev, the Practical Dean");
    cite!(["603.2"]; case: "before Nev"; assert_eq!(t.g.counters(nev).get("+1/+1"), None));

    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Nev, the Practical Dean"]).hand(0, &["Blaze", "Blaze"]).build();
    let nev = t.find_in_battlefield("Nev, the Practical Dean");
    cast_x(&mut t, 0, "Blaze", 1, 1, "R", vec![vec![Target::Player(1)]]);
    t.resolve();
    cast_x(&mut t, 0, "Blaze", 3, 1, "R", vec![vec![Target::Player(1)]]);
    t.resolve();
    cite!(["603.2", "107.3e"]; case: "two Blazes"; assert_eq!(t.g.counters(nev).get("+1/+1"), Some(&1)));
    assert_eq!(t.g.players[1].life, 16);
}
