//! "Bonfire of the Damned deals X damage to target player or planeswalker and each creature
//! that player or that planeswalker's controller controls.": the two alternatives name the
//! one target, a player or a planeswalker (115.4). Of a player, it is that player; of a
//! planeswalker, its controller.
use crate::support;
use support::*;

/// Pass until the stack is empty.
fn resolve(t: &mut T) {
    for _ in 0..8 {
        if t.g.stack.is_empty() { return; }
        t.pass_all();
    }
}

/// The damage marked on the permanent of this name.
fn damage(g: &Game, name: &str) -> i32 {
    g.battlefield.iter().map(|o| g.obj(*o)).find(|o| o.chars.name == name).map_or(-1, |o| o.damage)
}

/// Player 0 has Llanowar Elves (1/1) and Bonfire of the Damned; player 1 has Grizzly Bears
/// (2/2), Hill Giant (3/3) and Jace Beleren (loyalty 3).
fn board() -> T {
    Board::new(2).hand(0, &["Bonfire of the Damned"]).battlefield(0, &["Llanowar Elves"])
        .battlefield(1, &["Grizzly Bears", "Hill Giant", "Jace Beleren"]).counters("Jace Beleren", "loyalty", 3).fill(10).build()
}

/// Player 0 casts Bonfire of the Damned with X = 2 at `target`.
fn bonfire(t: &mut T, target: Target) {
    let card = t.find_in(0, Zone::Hand, "Bonfire of the Damned");
    t.mana(0, "{C}{C}{C}{C}{R}");
    t.g.act(0, paid("CCCCR", Move::WithX(2, Box::new(Move::Cast { card, targets: vec![vec![target]] })))).unwrap();
    resolve(t);
}

// Rules: 115.4, 120.3
// Given: player 0's Llanowar Elves; player 1's Grizzly Bears, Hill Giant and Jace Beleren.
// When: player 0 casts Bonfire of the Damned with X = 2 targeting player 1.
// Expect: player 1 is dealt 2 damage and so is each creature they control: the Bears die, the
// Giant lives with 2 damage; player 0's Elves and player 1's Jace are not dealt damage.
#[test]
fn r115_4_bonfire_at_a_player_deals_damage_to_each_creature_that_player_controls() {
    let mut t = board();
    bonfire(&mut t, Target::Player(1));
    cite!(["115.4", "120.3"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 18)));
    t.expect().rules(["115.4", "120.3"])
        .zone(1, Zone::Graveyard, &["Grizzly Bears"])
        .counters("Jace Beleren", "loyalty", 3)
        .holds(|g| damage(g, "Hill Giant") == 2 && damage(g, "Llanowar Elves") == 0, "the Giant dealt 2, the Elves none")
        .check();
}

// Rules: 115.4, 120.3c
// Given: the same board.
// When: player 0 casts Bonfire of the Damned with X = 2 targeting Jace Beleren.
// Expect: Jace loses 2 loyalty, and each creature its controller, player 1, controls is dealt
// 2 damage; player 1 is not dealt damage, and player 0's Elves are not.
#[test]
fn r115_4_bonfire_at_a_planeswalker_deals_damage_to_each_creature_its_controller_controls() {
    let mut t = board();
    let jace = t.find_in_battlefield("Jace Beleren");
    bonfire(&mut t, Target::Object(jace));
    cite!(["115.4"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 20)));
    t.expect().rules(["115.4", "120.3c"])
        .zone(1, Zone::Graveyard, &["Grizzly Bears"])
        .counters("Jace Beleren", "loyalty", 1)
        .holds(|g| damage(g, "Hill Giant") == 2 && damage(g, "Llanowar Elves") == 0, "the Giant dealt 2, the Elves none")
        .check();
}

// Rules: 115.4, 608.2c
// Given: Pulse of the Forge ("deals 4 damage to target player or planeswalker. Then if that
// player or that planeswalker's controller has more life than you, return Pulse of the Forge
// to its owner's hand.") in player 0's hand; player 1 controls Jace Beleren.
// When: player 0, at 20 or at 10 life, casts it at player 1 (20 life) or at Jace.
// Expect: the life compared is that of player 1, the player or the planeswalker's controller:
// at 20 life against player 1's 16, or against player 1's 20 with Jace dealt the damage, it
// returns to hand only when player 1 has more life than player 0.
#[test]
fn r115_4_pulse_of_the_forge_compares_the_life_of_that_player_or_that_planeswalkers_controller() {
    for (mine, at_jace, returns) in [(20, false, false), (10, false, true), (20, true, false), (19, true, true)] {
        let mut t = Board::new(2).hand(0, &["Pulse of the Forge"]).battlefield(1, &["Jace Beleren"]).counters("Jace Beleren", "loyalty", 3).fill(10).build();
        t.g.players[0].life = mine;
        let target = if at_jace { Tgt::Object(t.find_in_battlefield("Jace Beleren")) } else { Tgt::Player(1) };
        t.mana(0, "{1}{R}{R}").cast(0, "Pulse of the Forge", vec![target], mana_pool("CRR")).unwrap();
        resolve(&mut t);
        let zone = if returns { Zone::Hand } else { Zone::Graveyard };
        cite!(["115.4", "608.2c"]; case: format!("{mine} life, at Jace {at_jace}"); assert_eq!(t.g.obj(t.find("Pulse of the Forge")).zone, zone, "{mine} life, at Jace {at_jace}"));
    }
}
