//! Anafenza, the Foremost (2acf254) on its rulings and the cases its tests left: "If a nontoken
//! creature an opponent owns would die or a creature card not on the battlefield would be put
//! into an opponent's graveyard, exile that card instead."
//! - a milled creature card and a countered creature spell are exiled; a noncreature card isn't;
//! - a creature an opponent owns but player 0 controls is exiled (owner, not controller);
//! - the opponent's dies trigger doesn't fire (its ruling);
//! - Anafenza dying at the same time as the opponent's creatures still exiles them (as
//!   Kalitas, Traitor of Ghet's ruling says of the same wording), and goes to her own
//!   owner's graveyard;
//! - an opponent's commander is exiled, and its owner may then move it to the command zone.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Anafenza, the Foremost", "Thought Scour", "Counterspell", "Act of Treason", "Doomed Traveler", "Wrath of God",
        "Lightning Bolt", "Grizzly Bears", "Yargle, Glutton of Urborg"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

// Rules: 614.1a, 701.17a
// Given: player 0 controls Anafenza; player 1's library has Grizzly Bears and Forest on top;
// player 0 holds Thought Scour ("Target player mills two cards. Draw a card.").
// When: player 0 casts it at player 1.
// Expect: the Bears are exiled; the Forest is put into player 1's graveyard.
#[test]
fn r614_1a_a_milled_creature_card_is_exiled() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Thought Scour"])
        .library(1, &["Grizzly Bears", "Forest"]).build();
    t.mana(0, "{U}").cast(0, "Thought Scour", vec![Tgt::Player(1)], mana_pool("{U}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a", "701.17a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Forest"]));
}

// Rules: 614.1a, 701.6a
// Given: player 0 controls Anafenza and holds Counterspell; player 1 casts Grizzly Bears.
// When: player 0 counters it.
// Expect: the Bears card is exiled (a creature card not on the battlefield); Counterspell goes
// to player 0's own graveyard.
#[test]
fn r614_1a_a_countered_creature_spell_is_exiled() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Counterspell"])
        .hand(1, &["Grizzly Bears"]).build();
    t.mana(1, "{1}{G}").cast(1, "Grizzly Bears", vec![], mana_pool("{1}{G}")).unwrap();
    let bears = *t.g.stack.last().unwrap();
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{U}{U}").cast(0, "Counterspell", vec![Tgt::Object(bears)], mana_pool("{U}{U}")).unwrap();
    t.resolve();
    cite!(["614.1a", "701.6a"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a"]; assert!(t.g.players[1].graveyard.is_empty()));
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Counterspell"]));
}

// Rules: 614.1a, 108.3
// Given: player 0 controls Anafenza and holds Act of Treason and Lightning Bolt; player 1
// controls Grizzly Bears.
// When: player 0 gains control of the Bears, then bolts them.
// Expect: the Bears, which an opponent owns, are exiled though player 0 controls them.
#[test]
fn r614_1a_a_creature_an_opponent_owns_is_exiled_under_your_control() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Act of Treason", "Lightning Bolt"])
        .battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{R}").cast(0, "Act of Treason", vec![Tgt::Object(bears)], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(bears), 0);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("{R}")).unwrap();
    t.resolve();
    cite!(["614.1a", "108.3"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Act of Treason", "Lightning Bolt"]));
}

// Rules: 614.1a, 700.4
// Given: player 0 controls Anafenza and holds Lightning Bolt; player 1 controls Doomed
// Traveler ("When this creature dies, create a 1/1 white Spirit creature token with
// flying.").
// When: player 0 bolts the Traveler.
// Expect: it is exiled, never dies, and no Spirit is created (Anafenza's ruling).
#[test]
fn r700_4_the_opponents_dies_trigger_does_not_fire() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Lightning Bolt"])
        .battlefield(1, &["Doomed Traveler"]).build();
    let traveler = t.find_in_battlefield("Doomed Traveler");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(traveler)], mana_pool("{R}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Doomed Traveler"]));
    cite!(["700.4"]; assert!(t.g.stack.is_empty()));
    cite!(["700.4"]; assert!(t.g.battlefield.iter().all(|o| t.g.controller(*o) != 1)));
}

// Rules: 614.1a, 614.12
// Given: player 0 controls Anafenza and holds Wrath of God; player 1 controls Grizzly Bears.
// When: player 0 casts Wrath of God, destroying Anafenza and the Bears at once.
// Expect: the Bears are exiled, as Anafenza is on the battlefield when they would die; she
// goes to player 0's graveyard.
#[test]
fn r614_1a_anafenza_dying_with_the_opponents_creatures_still_exiles_them() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Wrath of God"])
        .battlefield(1, &["Grizzly Bears"]).build();
    t.mana(0, "{2}{W}{W}").cast(0, "Wrath of God", vec![], mana_pool("{2}{W}{W}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Anafenza, the Foremost", "Wrath of God"]));
    cite!(["614.1a"]; assert!(t.g.players[1].graveyard.is_empty()));
}

// Rules: 614.1a, 903.9a
// Given: player 0 controls Anafenza and holds Lightning Bolt; player 1's commander, Yargle,
// Glutton of Urborg (9/3), is on the battlefield.
// When: player 0 bolts Yargle.
// Expect: Yargle is exiled instead of going to the graveyard; player 1 may then put him into
// the command zone.
#[test]
fn r903_9a_an_opponents_commander_is_exiled_then_may_go_to_the_command_zone() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Lightning Bolt"])
        .commander(1, "Yargle, Glutton of Urborg").build();
    let card = t.g.command[0];
    t.g.move_object(card, Zone::Battlefield);
    let yargle = t.find_in_battlefield("Yargle, Glutton of Urborg");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(yargle)], mana_pool("{R}")).unwrap();
    for _ in 0..4 {
        match t.settle() {
            Boundary::Question(1, Asked::CommandZone { .. }) => {
                cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Yargle, Glutton of Urborg"]));
                t.answer(1, Answer::Yes).unwrap();
            }
            Boundary::Priority(_) if t.g.stack.is_empty() => break,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["903.9a"]; assert_eq!(names(&t, &t.g.command), ["Yargle, Glutton of Urborg"]));
    cite!(["614.1a"]; assert!(t.g.exile.is_empty() && t.g.players[1].graveyard.is_empty()));
}
