//! "All permanents attached to creatures" (End Hostilities), "target Equipment attached to that
//! creature" (Fiery Annihilation), "target Aura or Equipment attached to a creature you
//! control" (Halvar, God of Battle): what a permanent is attached to, described (301.5a,
//! 303.4b). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["End Hostilities", "Fiery Annihilation", "Halvar, God of Battle // Sword of the Realms", "Grizzly Bears",
        "Hill Giant", "Pacifism", "Bonesplitter", "Wild Growth", "Forest", "Rhuk, Hexgold Nabber", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve, saying yes to a "may" and keeping the order of cards put into a graveyard.
fn resolve(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Priority(_) => return,
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            other => panic!("unexpected boundary {other:?}"),
        }
    }
}

fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    v.sort();
    v
}

// Rules: 301.5a, 303.4b
// Given: player 1's Grizzly Bears is enchanted by player 0's Pacifism and equipped with a
// Bonesplitter; another Bonesplitter is unattached; player 0's Wild Growth enchants a Forest.
// When: player 0 casts End Hostilities ("Destroy all creatures and all permanents attached to
// creatures.").
// Expect: the Bears, Pacifism and the attached Bonesplitter are destroyed; the unattached
// Bonesplitter, Wild Growth (attached to a land) and the Forest stay.
#[test]
fn r301_5a_end_hostilities_destroys_what_is_attached_to_creatures() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["End Hostilities"])
        .battlefield(0, &["Pacifism", "Wild Growth", "Forest"]).battlefield(1, &["Grizzly Bears"])
        .named(1, Zone::Battlefield, "worn", "Bonesplitter").named(1, Zone::Battlefield, "loose", "Bonesplitter").build();
    let (bears, pacifism, growth, forest) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(0, Zone::Battlefield, "Pacifism"),
        t.find_in(0, Zone::Battlefield, "Wild Growth"), t.find_in(0, Zone::Battlefield, "Forest"));
    let worn = t.id("worn");
    t.g.attach(pacifism, Target::Object(bears));
    t.g.attach(worn, Target::Object(bears));
    t.g.attach(growth, Target::Object(forest));
    t.mana(0, "{3}{W}{W}").cast(0, "End Hostilities", vec![], mana_pool("{3}{W}{W}")).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "303.4b"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["End Hostilities", "Pacifism"]));
    cite!(["301.5a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Bonesplitter", "Grizzly Bears"]));
    cite!(["301.5a", "303.4b"]; assert_eq!(names(&t, &t.g.battlefield), ["Bonesplitter", "Forest", "Wild Growth"]));
}

// Rules: 301.5a, 115.1
// Given: player 1's Grizzly Bears and Hill Giant each wear a Bonesplitter.
// When: player 0 casts Fiery Annihilation ("Fiery Annihilation deals 5 damage to target
// creature. Exile up to one target Equipment attached to that creature. If that creature would
// die this turn, exile it instead.").
// Expect: the Hill Giant's Bonesplitter can't be the second target when the Bears is the first;
// with the Bears' own, both the Bears and that Bonesplitter are exiled, and the Giant keeps
// its Bonesplitter.
#[test]
fn r301_5a_fiery_annihilation_exiles_equipment_attached_to_that_creature() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Fiery Annihilation"])
        .battlefield(1, &["Grizzly Bears", "Hill Giant"])
        .named(1, Zone::Battlefield, "bears'", "Bonesplitter").named(1, Zone::Battlefield, "giant's", "Bonesplitter").build();
    let (bears, giant) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Hill Giant"));
    let (theirs, other) = (t.id("bears'"), t.id("giant's"));
    t.g.attach(theirs, Target::Object(bears));
    t.g.attach(other, Target::Object(giant));
    cite!(["301.5a", "115.1"]; refused("an illegal target, Bonesplitter: it doesn't match the target's description (115.1)"):
        t.mana(0, "{2}{R}").cast(0, "Fiery Annihilation", vec![Tgt::Object(bears), Tgt::Object(other)], mana_pool("{2}{R}")));
    t.mana(0, "{2}{R}").cast(0, "Fiery Annihilation", vec![Tgt::Object(bears), Tgt::Object(theirs)], mana_pool("{2}{R}")).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Bonesplitter", "Grizzly Bears"]));
    let worn: Vec<_> = t.g.battlefield.iter().copied().filter(|o| t.g.attached_to(*o) == Some(Target::Object(giant))).collect();
    cite!(["301.5a"]; assert_eq!(worn, vec![other]));
}

// Rules: 301.5a, 603.2
// Given: player 0 controls Halvar, God of Battle ("At the beginning of each combat, you may
// attach target Aura or Equipment attached to a creature you control to target creature you
// control."), Grizzly Bears wearing a Bonesplitter and a Hill Giant; player 1's Hill Giant
// wears another.
// When: combat begins and the trigger's targets are chosen.
// Expect: player 1's Bonesplitter can't be its first target; the Bears' can, and it moves to
// player 0's Hill Giant.
#[test]
fn r301_5a_halvar_moves_an_equipment_attached_to_a_creature_you_control() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Halvar, God of Battle // Sword of the Realms", "Grizzly Bears"])
        .named(0, Zone::Battlefield, "mine", "Hill Giant").named(1, Zone::Battlefield, "theirs", "Hill Giant")
        .named(0, Zone::Battlefield, "worn", "Bonesplitter").named(1, Zone::Battlefield, "foreign", "Bonesplitter").build();
    let bears = t.find_in(0, Zone::Battlefield, "Grizzly Bears");
    let (mine, theirs, worn, foreign) = (t.id("mine"), t.id("theirs"), t.id("worn"), t.id("foreign"));
    t.g.attach(worn, Target::Object(bears));
    t.g.attach(foreign, Target::Object(theirs));
    t.g.act(0, Move::Pass).unwrap();
    loop {
        match t.g.asked() {
            Some((0, Asked::Targets { .. })) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("expected Halvar's targets, got {other:?}"),
        }
    }
    cite!(["301.5a", "115.1"]; refused("an illegal target, Bonesplitter: it doesn't match the target's description (115.1)"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(foreign)], vec![Target::Object(mine)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(worn)], vec![Target::Object(mine)]])).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "701.3a"]; assert_eq!(t.g.attached_to(worn), Some(Target::Object(mine))));
}

// Rules: 608.2c
// Given: Unforge ("Destroy target Equipment. If that Equipment was attached to a creature,
// Unforge deals 2 damage to that creature.").
// Expect: it is refused: "that creature" is what the Equipment was attached to, which no
// reference reads yet; read as the Equipment, the damage would go astray.
#[test]
fn r608_2c_unforge_is_refused_until_that_creature_names_what_it_was_attached_to() {
    cite!(["608.2c"]; refused("condition: of what a permanent is attached to, which the text then names"): game::play::check(&oracle_read("Unforge")).map_err(|e| e.0));
}

// Rules: 301.5a, 608.2h, 704.5n
// Given: player 0 controls Rhuk, Hexgold Nabber ("Whenever an equipped creature you control
// other than Rhuk attacks or dies, you may attach all Equipment attached to that creature to
// Rhuk.") and Grizzly Bears wearing a Bonesplitter.
// When: player 0 casts Lightning Bolt at the Bears.
// Expect: the Bears dies and the Bonesplitter stays on the battlefield unattached (704.5n); the
// trigger attaches what was attached to the Bears as it last existed to Rhuk.
#[test]
fn r608_2h_rhuk_takes_the_equipment_of_a_creature_that_died() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Lightning Bolt"])
        .battlefield(0, &["Rhuk, Hexgold Nabber", "Grizzly Bears", "Bonesplitter"]).build();
    let (rhuk, bears, splitter) = (t.find_in(0, Zone::Battlefield, "Rhuk, Hexgold Nabber"), t.find_in(0, Zone::Battlefield, "Grizzly Bears"),
        t.find_in(0, Zone::Battlefield, "Bonesplitter"));
    t.g.attach(splitter, Target::Object(bears));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("{R}")).unwrap();
    resolve(&mut t);
    cite!(["704.5n"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Grizzly Bears", "Lightning Bolt"]));
    cite!(["301.5a", "608.2h"]; assert_eq!(t.g.attached_to(splitter), Some(Target::Object(rhuk))));
}
