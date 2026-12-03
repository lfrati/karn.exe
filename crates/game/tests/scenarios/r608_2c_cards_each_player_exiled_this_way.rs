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

// Rules: 608.2c, 701.21a, 110.2a
// Given: player 0's Grizzly Bears and Ornithopter, with Hill Giant and Icy Manipulator in their
// graveyard; player 1's Craw Wurm and Millstone, with Serra Angel and Sol Ring in their
// graveyard; Living Death ({3}{B}{B}) or Scrap Mastery ({3}{R}{R}, the same of artifacts) in
// player 0's hand.
// When: player 0 casts it, and it resolves.
// Expect: Living Death swaps the creatures and Scrap Mastery the artifacts (Ornithopter, an
// artifact creature, is sacrificed by both), each returning under its owner's control.
#[test]
fn r608_2c_living_death_and_scrap_mastery_swap_creatures_or_artifacts() {
    for (card, pool, back, gone) in [
        ("Living Death", "CCCBB", [["Hill Giant"].as_slice(), ["Serra Angel"].as_slice()], [["Grizzly Bears", "Ornithopter"].as_slice(), ["Craw Wurm"].as_slice()]),
        ("Scrap Mastery", "CCCRR", [["Icy Manipulator"].as_slice(), ["Sol Ring"].as_slice()], [["Ornithopter"].as_slice(), ["Millstone"].as_slice()]),
    ] {
        // Uncited (admission): the engine runs the card of this case.
        assert_eq!(game::play::check(&oracle(card)).err().map(|u| u.0), None, "{card}");
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Ornithopter"]).graveyard(0, &["Hill Giant", "Icy Manipulator"])
            .battlefield(1, &["Craw Wurm", "Millstone"]).graveyard(1, &["Serra Angel", "Sol Ring"]).hand(0, &[card]).build();
        let spell = t.find_in(0, Zone::Hand, card);
        t.g.players[0].pool = mana_pool(pool);
        t.g.act(0, paid(pool, Move::Cast { card: spell, targets: vec![] })).unwrap();
        // cards put into a graveyard at once are ordered by their owner (404.3)
        loop {
            let _ = t.settle();
            let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() else { break };
            t.g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
        }
        for p in 0..2 {
            for name in back[p] {
                let it = t.find_in_battlefield(name);
                cite!(["608.2c", "110.2a"]; case: format!("{card}: {name}"); assert_eq!(t.g.controller(it), p));
            }
            for name in gone[p] { cite!(["701.21a"]; case: format!("{card}: {name}"); assert!(t.g.players[p].graveyard.iter().any(|o| t.g.obj(*o).chars.name == *name))); }
        }
    }
}
