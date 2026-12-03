//! "Each player chooses three permanents they control, then sacrifices the rest.": each player,
//! in turn order, chooses what they keep (101.4); then all the rest is sacrificed at once.
//! Balance's "Players discard cards and sacrifice creatures the same way." is each of those
//! done after the one before, each counted as it begins (608.2e).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Balance", "Razia's Purification", "Archfiend of Depravity", "Balancing Act", "Dryad Arbor", "Hill Giant", "Grizzly Bears", "Serra Angel", "Craw Wurm", "Ornithopter", "Cataclysm", "Cataclysmic Gearhulk"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve until a player is asked something other than priority, or the order of cards put
/// into their graveyard at once.
fn question(t: &mut T) -> (usize, Asked) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, asked) => return (p, asked),
            other => panic!("no question: {other:?}"),
        }
    }
}

/// Resolve the rest, putting cards into a graveyard in any order.
fn finish(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => return,
            other => panic!("unexpected: {other:?}"),
        }
    }
}

fn names(t: &T, objects: &[ObjId]) -> Vec<String> {
    let mut names: Vec<_> = objects.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

// Rules: 101.4, 608.2e, 701.21a, 701.9a
// Given: player 0 controls Plains, Island, Hill Giant and Craw Wurm, and holds Balance with
// Serra Angel, Ornithopter and Grizzly Bears; player 1 controls Forest, Dryad Arbor (a land
// creature), Wastes and Grizzly Bears, and holds two cards.
// When: player 0 casts Balance. Player 1 keeps Forest and Wastes; player 0 keeps Serra Angel
// and Ornithopter in hand, then Craw Wurm.
// Expect: lands first: 2 kept each — player 0, with no more, is asked nothing, and Dryad Arbor
// is sacrificed; then cards in hand: player 1 holds 2, so player 0 discards the Bears; then
// creatures, counted only now: player 1 has just the Bears left, not Dryad Arbor too, so
// player 0 keeps one and sacrifices Hill Giant.
#[test]
fn r608_2e_balance_lands_then_cards_then_creatures_each_counted_as_it_begins() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain)
        .battlefield(0, &["Plains", "Island", "Hill Giant", "Craw Wurm"])
        .battlefield(1, &["Forest", "Dryad Arbor", "Wastes", "Grizzly Bears"])
        .hand(0, &["Balance", "Serra Angel", "Ornithopter", "Grizzly Bears"]).hand(1, &["Shock", "Lightning Bolt"]).build();
    t.mana(0, "{1}{W}").cast(0, "Balance", vec![], mana_pool("CW")).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["101.4"]; assert!(p == 1 && matches!(asked, Asked::Objects { count: 2, .. }), "{p} {asked:?}"));
    let keep: Vec<_> = ["Forest", "Wastes"].iter().map(|n| t.find_in(1, Zone::Battlefield, n)).collect();
    t.answer(1, Answer::Objects(keep)).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["608.2e"]; assert!(p == 0 && matches!(asked, Asked::Objects { count: 2, .. }), "{p} {asked:?}"));
    let keep: Vec<_> = ["Serra Angel", "Ornithopter"].iter().map(|n| t.find_in(0, Zone::Hand, n)).collect();
    t.answer(0, Answer::Objects(keep)).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["608.2e"]; assert!(p == 0 && matches!(asked, Asked::Objects { count: 1, .. }), "{p} {asked:?}"));
    let wurm = t.find_in(0, Zone::Battlefield, "Craw Wurm");
    t.answer(0, Answer::Objects(vec![wurm])).unwrap();
    finish(&mut t);
    let (field0, field1): (Vec<_>, Vec<_>) = t.g.battlefield.iter().partition(|o| t.g.controller(**o) == 0);
    cite!(["701.21a"]; assert_eq!(names(&t, &field0), ["Craw Wurm", "Island", "Plains"]));
    cite!(["701.21a"]; assert_eq!(names(&t, &field1), ["Forest", "Grizzly Bears", "Wastes"]));
    cite!(["701.9a"]; assert_eq!(names(&t, &t.g.players[0].hand.clone()), ["Ornithopter", "Serra Angel"]));
    cite!(["701.9a"]; assert_eq!(t.g.players[1].hand.len(), 2));
    let graveyard = t.g.players[0].graveyard.clone();
    cite!(["701.21a", "701.9a"]; assert_eq!(names(&t, &graveyard), ["Balance", "Grizzly Bears", "Hill Giant"]));
    let graveyard = t.g.players[1].graveyard.clone();
    cite!(["701.21a"]; assert_eq!(names(&t, &graveyard), ["Dryad Arbor"]));
}

// Rules: 101.4, 701.21a
// Given: player 0 controls Plains, Island, Hill Giant and Craw Wurm; player 1 Forest, Serra
// Angel, Grizzly Bears and Ornithopter.
// When: player 0 casts Razia's Purification; player 0 keeps Plains, Island and the Wurm;
// player 1 keeps the Angel, the Bears and the Ornithopter.
// Expect: player 0 chooses first, then player 1; then the Giant and the Forest are sacrificed
// together.
#[test]
fn r101_4_razias_purification_each_keeps_three_in_turn_order() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Razia's Purification"])
        .battlefield(0, &["Plains", "Island", "Hill Giant", "Craw Wurm"]).battlefield(1, &["Forest", "Serra Angel", "Grizzly Bears", "Ornithopter"]).build();
    t.mana(0, "{4}{R}{W}").cast(0, "Razia's Purification", vec![], mana_pool("CCCCRW")).unwrap();
    let (first, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(first, 0));
    t.choose(0, &["Plains", "Island", "Craw Wurm"]).unwrap();
    let (second, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(second, 1));
    t.choose(1, &["Serra Angel", "Grizzly Bears", "Ornithopter"]).unwrap();
    finish(&mut t);
    t.expect().rules(["101.4", "701.21a"]).zone(0, Zone::Graveyard, &["Razia's Purification", "Hill Giant"]).zone(1, Zone::Graveyard, &["Forest"])
        .zone(1, Zone::Battlefield, &["Serra Angel", "Grizzly Bears", "Ornithopter"]).check();
}

// Rules: 701.21a
// Given: player 0 controls Archfiend of Depravity and Hill Giant; player 1 controls Serra
// Angel, Grizzly Bears and Craw Wurm.
// When: player 1's end step begins; player 1 keeps the Angel and nothing else.
// Expect: only player 1 chooses, up to two; the Bears and the Wurm are sacrificed, and player
// 0's creatures stay.
#[test]
fn r701_21a_archfiend_of_depravity_that_player_keeps_up_to_two() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PostcombatMain).battlefield(0, &["Archfiend of Depravity", "Hill Giant"])
        .battlefield(1, &["Serra Angel", "Grizzly Bears", "Craw Wurm"]).build();
    t.pass_all();
    let (p, asked) = question(&mut t);
    cite!(["701.21a"]; assert!(p == 1 && matches!(asked, Asked::ConstrainedObjects { .. } | Asked::Objects { .. }), "{p} {asked:?}"));
    t.choose(1, &["Serra Angel"]).unwrap();
    finish(&mut t);
    t.expect().rules(["701.21a"]).zone(1, Zone::Battlefield, &["Serra Angel"]).zone(1, Zone::Graveyard, &["Grizzly Bears", "Craw Wurm"])
        .zone(0, Zone::Battlefield, &["Archfiend of Depravity", "Hill Giant"]).check();
}

// Rules: 101.4, 701.21a
// Given: player 0 controls Ornithopter (an artifact creature), Grizzly Bears, Plains and
// Island; player 1 controls Hill Giant and Forest.
// When: player 0 casts Cataclysm; Ornithopter, their only artifact, is theirs; player 0 then
// chooses Ornithopter as their creature too, and Plains as their land.
// Expect: Ornithopter is offered as the creature though it was chosen as the artifact; player
// 1, with one of each, is asked nothing; the Bears and the Island are sacrificed.
#[test]
fn r701_21a_cataclysm_one_of_each_and_the_same_permanent_for_two() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Cataclysm"])
        .battlefield(0, &["Ornithopter", "Grizzly Bears", "Plains", "Island"]).battlefield(1, &["Hill Giant", "Forest"]).build();
    t.mana(0, "{2}{W}{W}").cast(0, "Cataclysm", vec![], mana_pool("CCWW")).unwrap();
    let thopter = t.find_in_battlefield("Ornithopter");
    let (p, asked) = question(&mut t);
    cite!(["701.21a"]; assert!(p == 0 && matches!(&asked, Asked::Objects { count: 1, among, .. } if among.contains(&thopter) && among.len() == 2), "{p} {asked:?}"));
    t.choose(0, &["Ornithopter"]).unwrap();
    let (p, _) = question(&mut t);
    cite!(["701.21a"]; assert_eq!(p, 0));
    t.choose(0, &["Plains"]).unwrap();
    finish(&mut t);
    t.expect().rules(["101.4", "701.21a"]).zone(0, Zone::Graveyard, &["Cataclysm", "Grizzly Bears", "Island"])
        .zone(1, Zone::Battlefield, &["Hill Giant", "Forest"]).check();
    cite!(["701.21a"]; assert_eq!(t.g.battlefield.len(), 4));
}

// Rules: 101.4, 701.21a
// Given: player 0 holds Cataclysmic Gearhulk and controls Grizzly Bears; player 1 controls
// Hill Giant, Craw Wurm and Dryad Arbor (a land creature).
// When: the Gearhulk enters; player 0 keeps the Bears as their creature (the Gearhulk is their
// artifact); player 1 keeps the Wurm.
// Expect: player 1 is offered the Giant and the Wurm, not Dryad Arbor; the Giant is
// sacrificed and Dryad Arbor, a land, stays.
#[test]
fn r701_21a_cataclysmic_gearhulk_from_among_nonland_permanents() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Cataclysmic Gearhulk"]).battlefield(0, &["Grizzly Bears"])
        .battlefield(1, &["Hill Giant", "Craw Wurm", "Dryad Arbor"]).build();
    t.mana(0, "{3}{W}{W}").cast(0, "Cataclysmic Gearhulk", vec![], mana_pool("CCCWW")).unwrap();
    let (p, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(p, 0));
    t.choose(0, &["Grizzly Bears"]).unwrap();
    let arbor = t.find_in_battlefield("Dryad Arbor");
    let (p, asked) = question(&mut t);
    cite!(["701.21a"]; assert!(p == 1 && matches!(&asked, Asked::Objects { among, .. } if among.len() == 2 && !among.contains(&arbor)), "{p} {asked:?}"));
    t.choose(1, &["Craw Wurm"]).unwrap();
    finish(&mut t);
    t.expect().rules(["701.21a"]).zone(0, Zone::Battlefield, &["Cataclysmic Gearhulk", "Grizzly Bears"])
        .zone(1, Zone::Battlefield, &["Craw Wurm", "Dryad Arbor"]).zone(1, Zone::Graveyard, &["Hill Giant"]).check();
}
