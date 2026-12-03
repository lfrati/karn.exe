//! "Each player puts a creature card from their graveyard onto the battlefield.": each player
//! chooses a card of their own, in turn order (101.4); only once all have chosen are the
//! cards put onto the battlefield, all at once (608.2e), each under the control of the player
//! who put it there, its owner (110.2).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Exhume", "Show and Tell", "Roar of Reclamation", "Hill Giant", "Grizzly Bears", "Serra Angel", "Craw Wurm", "Shock", "Ornithopter", "Second Sunrise", "Lightning Bolt", "Hunted Wumpus"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn exhume(t: &mut T) {
    t.mana(0, "{1}{B}").cast(0, "Exhume", vec![], mana_pool("CB")).unwrap();
}

/// Resolve until a player is asked something other than priority.
fn question(t: &mut T) -> (usize, Asked) {
    match t.settle() {
        Boundary::Question(p, asked) => (p, asked),
        other => panic!("no question: {other:?}"),
    }
}

// Rules: 101.4, 608.2e, 110.2
// Given: player 0's graveyard holds Hill Giant and Grizzly Bears; player 1's, Serra Angel and
// Craw Wurm.
// When: player 0 casts Exhume; player 0 chooses the Giant, then player 1 the Angel.
// Expect: player 0 chooses first, and nothing enters before player 1 has chosen; then the
// Giant enters under player 0's control and the Angel under player 1's. The others stay.
#[test]
fn r101_4_exhume_each_player_chooses_in_turn_and_all_enter_together() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Exhume"])
        .graveyard(0, &["Hill Giant", "Grizzly Bears"]).graveyard(1, &["Serra Angel", "Craw Wurm"]).build();
    exhume(&mut t);
    let (first, asked) = question(&mut t);
    cite!(["101.4"]; assert!(first == 0 && matches!(asked, Asked::Objects { count: 1, .. }), "{first} {asked:?}"));
    t.choose(0, &["Hill Giant"]).unwrap();
    let (second, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(second, 1));
    cite!(["608.2e"]; assert!(t.g.battlefield.is_empty(), "nothing is put onto the battlefield before every player has chosen"));
    t.choose(1, &["Serra Angel"]).unwrap();
    t.resolve();
    t.expect().rules(["101.4", "608.2e"])
        .zone(0, Zone::Battlefield, &["Hill Giant"]).zone(1, Zone::Battlefield, &["Serra Angel"])
        .zone(0, Zone::Graveyard, &["Grizzly Bears", "Exhume"]).zone(1, Zone::Graveyard, &["Craw Wurm"]).check();
    let (giant, angel) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Serra Angel"));
    cite!(["110.2"]; assert_eq!((t.g.controller(giant), t.g.controller(angel)), (0, 1)));
}

// Rules: 101.4, 609.3
// Given: player 0's graveyard holds only Grizzly Bears; player 1's only Shock.
// When: player 0 casts Exhume.
// Expect: no one is asked: player 0's only creature card enters, and player 1, with none, puts
// nothing onto the battlefield.
#[test]
fn r101_4_exhume_a_player_with_one_card_puts_it_and_one_with_none_does_nothing() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Exhume"])
        .graveyard(0, &["Grizzly Bears"]).graveyard(1, &["Shock"]).build();
    exhume(&mut t);
    t.resolve();
    t.expect().rules(["101.4", "609.3"])
        .zone(0, Zone::Battlefield, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &[])
        .zone(1, Zone::Graveyard, &["Shock"]).check();
}

// Rules: 101.4, 110.2
// Given: player 0 holds Show and Tell and Serra Angel; player 1 holds Craw Wurm.
// When: player 0 casts Show and Tell; player 0 puts the Angel, and player 1 declines.
// Expect: player 0 is asked first; the Angel enters under player 0's control, and the Wurm
// stays in player 1's hand.
#[test]
fn r101_4_show_and_tell_each_player_may_put_one_from_their_hand() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Show and Tell", "Serra Angel"]).hand(1, &["Craw Wurm"]).build();
    t.mana(0, "{2}{U}").cast(0, "Show and Tell", vec![], mana_pool("CCU")).unwrap();
    let (first, asked) = question(&mut t);
    cite!(["101.4"]; assert!(first == 0 && matches!(asked, Asked::May), "{first} {asked:?}"));
    t.answer(0, Answer::Yes).unwrap();
    if let (0, Asked::Objects { .. }) = question(&mut t) { t.choose(0, &["Serra Angel"]).unwrap(); }
    let (second, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(second, 1));
    t.answer(1, Answer::No).unwrap();
    t.resolve();
    t.expect().rules(["101.4"]).zone(0, Zone::Battlefield, &["Serra Angel"]).zone(1, Zone::Hand, &["Craw Wurm"]).check();
    let angel = t.find_in_battlefield("Serra Angel");
    cite!(["110.2"]; assert_eq!(t.g.controller(angel), 0));
}

// Rules: 110.2
// Given: an Ornithopter in each player's graveyard.
// When: player 0 casts Roar of Reclamation.
// Expect: each Ornithopter enters under its owner's control.
#[test]
fn r110_2_roar_of_reclamation_returns_each_players_own_under_their_control() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Roar of Reclamation"])
        .graveyard(0, &["Ornithopter"]).graveyard(1, &["Ornithopter"]).build();
    t.mana(0, "{5}{W}{W}").cast(0, "Roar of Reclamation", vec![], mana_pool("CCCCCWW")).unwrap();
    t.resolve();
    t.expect().rules(["110.2"]).zone(0, Zone::Battlefield, &["Ornithopter"]).zone(1, Zone::Battlefield, &["Ornithopter"]).check();
    for o in t.g.battlefield.clone() { cite!(["110.2"]; assert_eq!(t.g.controller(o), t.g.obj(o).owner)); }
}

// Rules: 110.2
// Given: player 0's Grizzly Bears and player 1's Hill Giant on the battlefield; Craw Wurm
// already in player 1's graveyard.
// When: player 0 destroys the Bears with Shock and the Giant with Lightning Bolt, then casts
// Second Sunrise.
// Expect: the Bears and the Giant return, each under its owner's control; the Wurm, not put
// there from the battlefield this turn, stays.
#[test]
fn r110_2_second_sunrise_returns_only_what_died_this_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"])
        .graveyard(1, &["Craw Wurm"]).hand(0, &["Shock", "Lightning Bolt", "Second Sunrise"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    for (spell, on) in [("Shock", bears), ("Lightning Bolt", giant)] {
        t.mana(0, "{R}").cast(0, spell, vec![Tgt::Object(on)], mana_pool("R")).unwrap();
        t.resolve();
    }
    t.mana(0, "{1}{W}{W}").cast(0, "Second Sunrise", vec![], mana_pool("CWW")).unwrap();
    t.resolve();
    t.expect().rules(["110.2"]).zone(0, Zone::Battlefield, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &["Hill Giant"])
        .zone(1, Zone::Graveyard, &["Craw Wurm"]).check();
    let giant = t.find_in_battlefield("Hill Giant");
    cite!(["110.2"]; assert_eq!(t.g.controller(giant), 1));
}

// Rules: 101.4, 608.2e
// Given: three players; player 1 holds Serra Angel, player 2 Craw Wurm.
// When: player 0's Hunted Wumpus enters ("each other player may put a creature card from
// their hand onto the battlefield"); player 1 puts the Angel.
// Expect: player 2 is still offered the choice after player 1 accepted, and both cards enter
// together, each under its owner's control.
#[test]
fn r101_4_hunted_wumpus_every_other_player_is_offered_even_after_one_accepts() {
    let mut t = Board::new(3).fill(10).at(Part::PrecombatMain).hand(0, &["Hunted Wumpus"]).hand(1, &["Serra Angel"]).hand(2, &["Craw Wurm"]).build();
    t.mana(0, "{3}{G}").cast(0, "Hunted Wumpus", vec![], mana_pool("CCCG")).unwrap();
    let mut asked = vec![];
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { asked.push(p); t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { .. }) => { let name = if p == 1 { "Serra Angel" } else { "Craw Wurm" }; t.choose(p, &[name]).unwrap(); }
            _ => break,
        }
    }
    cite!(["101.4"]; assert_eq!(asked, vec![1, 2]));
    t.expect().rules(["101.4", "608.2e"]).zone(1, Zone::Battlefield, &["Serra Angel"]).zone(2, Zone::Battlefield, &["Craw Wurm"]).check();
    for o in t.g.battlefield.clone() { cite!(["110.2"]; assert_eq!(t.g.controller(o), t.g.obj(o).owner)); }
}
