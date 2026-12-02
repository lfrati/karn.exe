//! Mana Drain ("Counter target spell. At the beginning of your next main phase, add an amount
//! of {C} equal to that spell's mana value."): the delayed triggered ability reads the spell it
//! targeted (603.7c), as it last existed on the stack, X included (202.3e). Every card is read
//! from its Oracle text.
use crate::support;
use support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Mana Drain", "Hill Giant", "Banefire", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until the stack is empty.
fn resolve(t: &mut T) {
    for _ in 0..8 {
        if t.g.stack.is_empty() { return; }
        t.pass_all();
    }
}

/// Player 1 casts Mana Drain at `spell`, with player 0 holding priority now.
fn drain(t: &mut T, spell: ObjId) {
    let drain = t.find_in(1, Zone::Hand, "Mana Drain");
    t.mana(1, "{U}{U}");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, paid("UU", Move::Cast { card: drain, targets: vec![vec![Target::Object(spell)]] })).unwrap();
}

/// Player 0 casts `spell` from their hand at `targets`, with X if it has one, paying `pool`.
fn cast(t: &mut T, spell: &str, x: Option<u32>, pool: &str, targets: Vec<Vec<Target>>) -> ObjId {
    let card = t.find_in(0, Zone::Hand, spell);
    t.mana(0, &pool.chars().map(|c| if c == 'C' { "{C}".to_string() } else { format!("{{{c}}}") }).collect::<String>());
    let cast = Move::Cast { card, targets };
    t.g.act(0, paid(pool, match x { Some(x) => Move::WithX(x, Box::new(cast)), None => cast })).unwrap();
    *t.g.stack.last().expect("the spell is on the stack")
}

// Rules: 603.7c, 202.3e, 701.6
// Given: Mana Drain in player 1's hand.
// When: in player 0's main phase, player 0 casts Hill Giant ({3}{R}), Banefire with X = 3, or
// Banefire with X = 5 ("If X is 5 or more, this spell can't be countered …"), and player 1
// casts Mana Drain at it; then the game goes on to player 1's precombat main phase.
// Expect: the Giant and the first Banefire are countered, the second Banefire deals its 5
// damage; player 1 gets nothing before, and then {C} equal to the spell's mana value on the
// stack: 4, 4 (X counted), and 6 (the target was legal but not countered: its ruling).
#[test]
fn r603_7c_mana_drain_adds_the_countered_spells_mana_value_next_main_phase() {
    for (spell, x, pool, life, colorless) in [("Hill Giant", None, "CCCR", 20, 4), ("Banefire", Some(3), "CCCR", 20, 4), ("Banefire", Some(5), "CCCCCR", 15, 6)] {
        let mut t = Board::new(2).hand(0, &[spell]).hand(1, &["Mana Drain"]).fill(10).build();
        let targets = if spell == "Banefire" { vec![vec![Target::Player(1)]] } else { vec![] };
        let on_stack = cast(&mut t, spell, x, pool, targets);
        drain(&mut t, on_stack);
        resolve(&mut t);
        let case = format!("{spell}, X = {x:?}");
        cite!(["701.6"]; case: case.clone(); assert_eq!(t.g.players[1].life, life));
        t.to_no_combat(0, Part::PostcombatMain);
        cite!(["603.7c"]; case: case.clone(); assert_eq!(t.g.players[1].pool.colorless, 0));
        t.to_no_combat(1, Part::PrecombatMain);
        cite!(["603.7c", "202.3e"]; case: case; assert_eq!(t.g.players[1].pool.colorless, colorless));
    }
}

// Rules: 603.7c, 505.1
// Given: Mana Drain in player 1's hand, Lightning Bolt in player 0's.
// When: in player 1's precombat main phase, player 0 casts Lightning Bolt at player 1, and
// player 1 casts Mana Drain at it.
// Expect: the delayed ability triggers at the beginning of that turn's postcombat main phase
// (its ruling): {C} then, not before.
#[test]
fn r603_7c_mana_drain_cast_in_your_precombat_main_phase_adds_in_the_postcombat_one() {
    let mut t = Board::new(2).hand(0, &["Lightning Bolt"]).hand(1, &["Mana Drain"]).fill(10).build();
    t.to_no_combat(1, Part::PrecombatMain);
    t.g.act(1, Move::Pass).unwrap();
    let bolt = cast(&mut t, "Lightning Bolt", None, "R", vec![vec![Target::Player(1)]]);
    drain(&mut t, bolt);
    resolve(&mut t);
    cite!(["701.6"]; assert_eq!(t.g.players[1].life, 20));
    cite!(["603.7c"]; assert_eq!(t.g.players[1].pool.colorless, 0));
    t.to_no_combat(1, Part::PostcombatMain);
    cite!(["603.7c", "505.1"]; assert_eq!(t.g.players[1].pool.colorless, 1));
}
