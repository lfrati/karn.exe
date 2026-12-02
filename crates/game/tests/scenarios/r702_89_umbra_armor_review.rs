//! Review of umbra armor (c8efeb1) past the r702_89 checks: an indestructible creature isn't
//! destroyed, so its Aura stays (ruling); a sacrifice and a toughness of 0 are not destruction,
//! so neither is replaced; deathtouch damage is removed with the rest; an opponent's umbra on
//! your creature goes to its owner's graveyard; with a shield that can't apply ("can't be
//! regenerated"), umbra armor applies unasked and the shield is left. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Boar Umbra", "Hyena Umbra", "Darksteel Myr", "Murder", "Diabolic Edict", "Grasp of Darkness", "Typhoid Rats", "Prey Upon", "Wrath of God",
        "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// `creature` enchanted with `aura`; returns the creature and the Aura.
fn enchanted(t: &mut T, creature: &str, aura: &str) -> (ObjId, ObjId) {
    let (c, a) = (t.find_in_battlefield(creature), t.find_in_battlefield(aura));
    assert!(t.g.attach(a, Target::Object(c)));
    (c, a)
}
fn cast(t: &mut T, p: usize, name: &str, mana: &str, units: &str, targets: Vec<Vec<Target>>) {
    let card = t.find_in(p, Zone::Hand, name);
    t.mana(p, mana);
    t.g.act(p, paid(units, Move::Cast { card, targets })).unwrap();
    t.resolve();
}

// Rules: 702.89a, 702.12b
// Given: player 0 controls Darksteel Myr (indestructible) enchanted with Boar Umbra and holds
// Murder.
// When: player 0 casts Murder at the Myr.
// Expect: the Myr isn't destroyed, so nothing replaces it: the Myr and Boar Umbra stay, the Myr
// 3/4 (ruling).
#[test]
fn r702_89a_an_indestructible_creature_keeps_its_umbra() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Darksteel Myr", "Boar Umbra"]).hand(0, &["Murder"]).build();
    let (myr, umbra) = enchanted(&mut t, "Darksteel Myr", "Boar Umbra");
    cast(&mut t, 0, "Murder", "{1}{B}{B}", "CBB", vec![vec![Target::Object(myr)]]);
    cite!(["702.89a", "702.12b"]; assert_eq!((t.g.obj(myr).zone, t.g.obj(umbra).zone), (Zone::Battlefield, Zone::Battlefield)));
    t.expect().rules(["702.89a"]).pt("Darksteel Myr", 3, 4).zone(0, Zone::Graveyard, &["Murder"]).check();
}

// Rules: 702.89a, 701.21a, 303.4c
// Given: player 0 controls Grizzly Bears enchanted with Boar Umbra; player 1 holds Diabolic Edict
// ("Target player sacrifices a creature.").
// When: player 1 casts it at player 0, on player 1's turn.
// Expect: a sacrifice is not destruction: the Bears go to the graveyard, and the Aura, attached to
// nothing, follows (303.4c).
#[test]
fn r701_21a_a_sacrifice_is_not_replaced_by_umbra_armor() {
    let mut t = Board::new(2).fill(5).active(1).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Boar Umbra"]).hand(1, &["Diabolic Edict"]).build();
    enchanted(&mut t, "Grizzly Bears", "Boar Umbra");
    let edict = t.find_in(1, Zone::Hand, "Diabolic Edict");
    t.mana(1, "{1}{B}");
    t.g.act(1, paid("CB", Move::Cast { card: edict, targets: vec![vec![Target::Player(0)]] })).unwrap();
    while let Boundary::Question(p, asked) = t.settle() {
        match asked {
            game::legal::Asked::Objects { among, count, .. } => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            game::legal::Asked::OrderCards { cards, .. } => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["701.21a", "303.4c"]).zone(0, Zone::Graveyard, &["Boar Umbra", "Grizzly Bears"]).check();
}

// Rules: 702.89a, 704.5f
// Given: player 0 controls Grizzly Bears enchanted with Hyena Umbra (+1/+1, 3/3) and holds Grasp
// of Darkness (-4/-4).
// When: player 0 casts it at the Bears.
// Expect: toughness below 1 puts the Bears into the graveyard, which isn't destruction: the Bears
// and the Aura are both in the graveyard.
#[test]
fn r704_5f_zero_toughness_is_not_replaced_by_umbra_armor() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Hyena Umbra"]).hand(0, &["Grasp of Darkness"]).build();
    let (bears, _) = enchanted(&mut t, "Grizzly Bears", "Hyena Umbra");
    cast(&mut t, 0, "Grasp of Darkness", "{B}{B}", "BB", vec![vec![Target::Object(bears)]]);
    t.expect().rules(["704.5f", "702.89a"]).zone(0, Zone::Graveyard, &["Grasp of Darkness", "Grizzly Bears", "Hyena Umbra"]).check();
}

// Rules: 702.89a, 702.2b, 704.5h
// Given: player 0 controls Grizzly Bears enchanted with Boar Umbra (5/5) and holds Prey Upon;
// player 1 controls Typhoid Rats (1/1 deathtouch).
// When: the Bears fight the Rats.
// Expect: the Rats die; the deathtouch damage would destroy the Bears, and umbra armor removes it:
// the Bears stay, 2/2 with no damage; the Umbra is in the graveyard.
#[test]
fn r702_89a_deathtouch_damage_is_removed_with_the_rest() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Boar Umbra"]).battlefield(1, &["Typhoid Rats"]).hand(0, &["Prey Upon"]).build();
    let (bears, _) = enchanted(&mut t, "Grizzly Bears", "Boar Umbra");
    let rats = t.find_in_battlefield("Typhoid Rats");
    cast(&mut t, 0, "Prey Upon", "{G}", "G", vec![vec![Target::Object(bears)], vec![Target::Object(rats)]]);
    cite!(["702.89a", "704.5h"]; assert_eq!((t.g.obj(bears).zone, t.g.obj(bears).damage), (Zone::Battlefield, 0)));
    t.expect().rules(["702.89a"]).pt("Grizzly Bears", 2, 2).zone(0, Zone::Graveyard, &["Boar Umbra", "Prey Upon"]).zone(1, Zone::Graveyard, &["Typhoid Rats"]).check();
    // still on the battlefield after the next state-based check: the marking went with the damage
    t.pass_all();
    cite!(["704.5h"]; assert_eq!(t.g.obj(bears).zone, Zone::Battlefield));
}

// Rules: 702.89a, 400.3
// Given: player 0 controls Grizzly Bears enchanted with player 1's Boar Umbra; player 0 holds
// Murder.
// When: player 0 casts Murder at the Bears.
// Expect: the Bears stay; the Umbra goes to player 1's graveyard, its owner's.
#[test]
fn r400_3_an_opponents_umbra_saves_your_creature_and_goes_to_its_owners_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Boar Umbra"]).hand(0, &["Murder"]).build();
    let (bears, _) = enchanted(&mut t, "Grizzly Bears", "Boar Umbra");
    cast(&mut t, 0, "Murder", "{1}{B}{B}", "CBB", vec![vec![Target::Object(bears)]]);
    cite!(["702.89a"]; assert_eq!(t.g.obj(bears).zone, Zone::Battlefield));
    t.expect().rules(["400.3"]).zone(1, Zone::Graveyard, &["Boar Umbra"]).zone(0, Zone::Graveyard, &["Murder"]).check();
}

// Rules: 701.19c, 702.89a, 616.1
// Given: player 0 controls Grizzly Bears with a regeneration shield, enchanted with Boar Umbra,
// and holds Wrath of God ("Destroy all creatures. They can't be regenerated.").
// When: player 0 casts it, then Murder at the Bears.
// Expect: the shield can't apply, so nothing is asked; umbra armor saves the Bears, untapped. The
// shield is left: Murder's destruction is replaced by it, the Bears tapped.
#[test]
fn r701_19c_a_shield_that_cant_apply_leaves_umbra_armor_unasked() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Boar Umbra"]).hand(0, &["Wrath of God", "Murder"]).build();
    let (bears, _) = enchanted(&mut t, "Grizzly Bears", "Boar Umbra");
    t.g.regenerate(bears);
    let wrath = t.find_in(0, Zone::Hand, "Wrath of God");
    t.mana(0, "{2}{W}{W}");
    t.g.act(0, paid("CCWW", Move::Cast { card: wrath, targets: vec![] })).unwrap();
    cite!(["616.1"]; assert!(matches!(t.settle(), Boundary::Priority(_)), "nothing is asked: {:?}", t.asked()));
    cite!(["702.89a"]; assert_eq!((t.g.obj(bears).zone, t.g.obj(bears).tapped), (Zone::Battlefield, false)));
    t.expect().rules(["702.89a"]).zone(0, Zone::Graveyard, &["Boar Umbra", "Wrath of God"]).check();
    t.pass_all();
    cast(&mut t, 0, "Murder", "{1}{B}{B}", "CBB", vec![vec![Target::Object(bears)]]);
    cite!(["701.19a"]; assert_eq!((t.g.obj(bears).zone, t.g.obj(bears).tapped), (Zone::Battlefield, true)));
}
