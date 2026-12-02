//! Living End ("Each player exiles all creature cards from their graveyard, then sacrifices
//! all creatures they control, then puts all cards they exiled this way onto the
//! battlefield."): each player does each step in turn of their own, and what they exiled this
//! way returns, each card under its owner's control (608.2c, 110.2a). Every card is read from
//! its Oracle text.
use crate::support::*;
use game::state::{Choice, Decision};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Living End", "Grizzly Bears", "Hill Giant", "Shock", "Craw Wurm", "Serra Angel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 608.2c, 702.62a, 701.21a, 110.2a
// Given: player 0's Grizzly Bears, with Hill Giant and Shock in their graveyard; player 1's
// Craw Wurm, with Serra Angel in their graveyard; Living End suspended by player 0 with one
// time counter left.
// When: at player 0's next upkeep the last counter is removed and Living End is cast and
// resolves.
// Expect: the Giant returns under player 0's control and the Angel under player 1's; the
// Bears and the Wurm are in their owners' graveyards; Shock stays where it was.
#[test]
fn r608_2c_living_end_swaps_each_players_creatures_for_their_graveyards() {
    let mut t = Board::new(2).battlefield(0, &["Grizzly Bears"]).graveyard(0, &["Hill Giant", "Shock"])
        .battlefield(1, &["Craw Wurm"]).graveyard(1, &["Serra Angel"]).exile(0, &["Living End"]).fill(10).build();
    let living_end = t.find_in(0, Zone::Exile, "Living End");
    t.g.put_counters(living_end, "time", 1);
    let turn = t.g.turn;
    for _ in 0..300 {
        if t.g.turn != turn && t.g.active == 0 && matches!(t.g.decision, Some(Decision::Choose { choice: Choice::Cast { .. }, .. })) { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    cite!(["702.62a"]; ok: t.g.act(0, Move::Cast { card: living_end, targets: vec![] }));
    for _ in 0..6 { if t.g.stack.is_empty() { break; } t.pass_all(); }
    t.expect().rules(["608.2c", "701.21a"])
        .zone(0, Zone::Battlefield, &["Hill Giant"]).zone(1, Zone::Battlefield, &["Serra Angel"])
        .zone(0, Zone::Graveyard, &["Grizzly Bears", "Shock", "Living End"]).zone(1, Zone::Graveyard, &["Craw Wurm"]).check();
    let (giant, angel) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Serra Angel"));
    cite!(["110.2a"]; assert_eq!((t.g.controller(giant), t.g.controller(angel)), (0, 1)));
}
