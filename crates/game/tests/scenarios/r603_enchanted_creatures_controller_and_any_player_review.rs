//! Samples of two families no test named a card of: "the upkeep of enchanted creature's
//! controller" Auras (8a01133) and "Any player may activate this ability" (6588d4c).
//! - Parasitic Bond, Soul Bleed and Wanderlust hurt the enchanted creature's controller at
//!   their upkeep, not at the Aura's controller's.
//! - Parasitic Implant, at its controller's upkeep, makes the enchanted creature's controller
//!   sacrifice it; the Aura's controller gets the Myr (its ruling).
//! - An opponent may activate Warmonger, Ribbon Snake and Zerapa Minotaur, paying the cost.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

/// Play on to player `p`'s draw step of a later turn, with no attacks, triggered abilities put
/// on the stack in the order offered.
fn to_draw(t: &mut T, p: usize) {
    let turn = t.g.turn;
    for _ in 0..400 {
        match t.g.asked() {
            Some((q, Asked::Priority)) if t.g.active == p && t.g.turn > turn && t.g.part == Part::Draw && t.g.stack.is_empty() && q == p => return,
            Some((q, Asked::Attackers(_))) => { t.g.act(q, Move::Attack(vec![])).unwrap(); }
            Some((q, Asked::Order(abilities))) => { t.g.act(q, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("never reached player {p}'s draw step");
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Parasitic Bond", "Soul Bleed", "Wanderlust", "Parasitic Implant", "Warmonger", "Ribbon Snake", "Zerapa Minotaur", "Hill Giant",
        "Serra Angel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 503.1a, 603.2
// Given: player 0 casts Parasitic Bond ("At the beginning of the upkeep of enchanted
// creature's controller, this Aura deals 2 damage to that player."), Soul Bleed ("... that
// player loses 1 life.") and Wanderlust ("... this Aura deals 1 damage to that player.") on
// player 1's Hill Giant.
// When: play goes on through player 1's upkeep, then player 0's.
// Expect: player 1 loses 4 at their upkeep; at player 0's upkeep, no one loses life.
#[test]
fn r503_1a_upkeep_of_enchanted_creatures_controller() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Parasitic Bond", "Soul Bleed", "Wanderlust"]).battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    for (aura, cost) in [("Parasitic Bond", "{3}{B}"), ("Soul Bleed", "{2}{B}"), ("Wanderlust", "{2}{G}")] {
        t.mana(0, cost).cast(0, aura, vec![Tgt::Object(giant)], mana_pool(cost)).unwrap();
        t.resolve();
    }
    to_draw(&mut t, 1);
    cite!(["503.1a", "603.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 16)));
    to_draw(&mut t, 0);
    cite!(["503.1a", "603.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 16)));
}

// Rules: 503.1a, 701.21a, 111.2
// Given: player 0 casts Parasitic Implant ("At the beginning of your upkeep, enchanted
// creature's controller sacrifices it and you create a 1/1 colorless Phyrexian Myr artifact
// creature token.") on player 1's Hill Giant.
// When: play goes on through player 1's upkeep, then to player 0's.
// Expect: the Giant is still there after player 1's upkeep; at player 0's, player 1
// sacrifices it and player 0 controls the Myr.
#[test]
fn r701_21a_parasitic_implant_at_your_upkeep() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Parasitic Implant"]).battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    t.mana(0, "{3}{B}").cast(0, "Parasitic Implant", vec![Tgt::Object(giant)], mana_pool("{3}{B}")).unwrap();
    t.resolve();
    to_draw(&mut t, 1);
    cite!(["503.1a"]; assert!(t.g.battlefield.contains(&giant)));
    to_draw(&mut t, 0);
    cite!(["701.21a"]; assert!(!t.g.battlefield.contains(&giant)));
    cite!(["701.21a"]; assert_eq!(t.g.players[1].graveyard.len(), 1));
    let myr = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).card.is_none()).expect("a Myr");
    cite!(["111.2"]; assert_eq!(t.g.controller(myr), 0));
}

// Rules: 602.2, 117.1
// Given: player 0 controls Warmonger ("{2}: This creature deals 1 damage to each creature
// without flying and each player. Any player may activate this ability."), Ribbon Snake
// ("Flying / {2}: This creature loses flying until end of turn. Any player may activate this
// ability.") and Zerapa Minotaur ("First strike / {2}: This creature loses first strike until
// end of turn. Any player may activate this ability."); player 1 controls Hill Giant and
// Serra Angel.
// When: on player 0's turn, player 1 activates each, paying with their own mana.
// Expect: the Snake loses flying, the Minotaur first strike; Warmonger deals 1 to each player,
// the Giant, the Minotaur, itself and the Snake (now without flying), not the Angel.
#[test]
fn r602_2_an_opponent_activates_any_player_abilities() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Warmonger", "Ribbon Snake", "Zerapa Minotaur"])
        .battlefield(1, &["Hill Giant", "Serra Angel"]).build();
    let [warmonger, snake, minotaur, giant, angel] = ["Warmonger", "Ribbon Snake", "Zerapa Minotaur", "Hill Giant", "Serra Angel"].map(|n| t.find_in_battlefield(n));
    t.g.act(0, Move::Pass).unwrap();
    for (source, ability) in [(snake, 1), (minotaur, 1), (warmonger, 0)] {
        t.g.players[1].pool = mana_pool("{2}");
        t.g.act(1, paid("CC", Move::Activate { source, ability, targets: vec![], paying: vec![] })).unwrap();
        t.resolve();
        if t.g.priority != 1 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    }
    cite!(["602.2"]; assert_eq!((t.g.has(snake, "Flying"), t.g.has(minotaur, "First strike")), (false, false)));
    cite!(["602.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (19, 19)));
    let damage = |o: ObjId| t.g.obj(o).damage;
    cite!(["602.2"]; assert_eq!([warmonger, snake, minotaur, giant, angel].map(damage), [1, 1, 1, 1, 0]));
}
