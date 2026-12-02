//! "Whenever a Dragon you control becomes the target of a spell or ability an opponent
//! controls, this creature deals 3 damage to that player." (Thunderbreak Regent): "that player"
//! is the opponent the trigger event names, the controller of the spell or ability that
//! targeted the Dragon (603.2). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Thunderbreak Regent", "Lightning Bolt", "Giant Growth", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player `caster` casts `spell` at player 0's `target`, in player 0's main phase.
fn cast_at(caster: usize, spell: &str, pool: &str, target: &str) -> T {
    let mut t = Board::new(2).battlefield(0, &["Thunderbreak Regent", "Grizzly Bears"]).hand(caster, &[spell]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (card, target) = (t.find_in(caster, Zone::Hand, spell), t.find_in_battlefield(target));
    t.mana(caster, &pool.chars().map(|c| format!("{{{c}}}")).collect::<String>());
    if caster == 1 { t.g.act(0, Move::Pass).unwrap(); }
    t.g.act(caster, paid(pool, Move::Cast { card, targets: vec![vec![Target::Object(target)]] })).unwrap();
    t
}

// Rules: 603.2, 115.1
// Given: player 0's Thunderbreak Regent (4/4) and Grizzly Bears.
// When: player 1 casts Lightning Bolt at the Regent.
// Expect: the Regent's ability triggers and resolves first (its ruling): 3 damage to player 1;
// then the Bolt deals 3 to the Regent, which survives.
#[test]
fn r603_2_thunderbreak_regent_deals_3_damage_to_the_opponent_whose_spell_targets_it() {
    let mut t = cast_at(1, "Lightning Bolt", "R", "Thunderbreak Regent");
    t.pass_all();
    cite!(["603.2"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["603.2"]; assert_eq!(t.g.stack.len(), 1));
    t.pass_all();
    t.expect().rules(["603.2", "115.1"]).life(0, 20).life(1, 17).zone(0, Zone::Battlefield, &["Thunderbreak Regent", "Grizzly Bears"]).check();
}

// Rules: 603.2
// Given: player 0's Thunderbreak Regent and Grizzly Bears.
// When: player 0 casts Giant Growth at the Regent; player 1 casts Lightning Bolt at the Bears.
// Expect: neither triggers it: its controller is not an opponent, and the Bears are no Dragon.
#[test]
fn r603_2_thunderbreak_regent_ignores_its_controllers_spells_and_other_targets() {
    for (caster, spell, pool, target) in [(0, "Giant Growth", "G", "Thunderbreak Regent"), (1, "Lightning Bolt", "R", "Grizzly Bears")] {
        let mut t = cast_at(caster, spell, pool, target);
        cite!(["603.2"]; case: spell; assert_eq!(t.g.stack.len(), 1));
        t.pass_all();
        cite!(["603.2"]; case: spell; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 20)));
    }
}
