//! Sample review of day and night (38bad4c): ten of the daybound werewolves newly running that
//! no test named, each on its front face by day and its back face by night: Tovolar's
//! Huntmaster's Wolves made once (turning over is not entering), Lambholt Raconteur's damage
//! for a noncreature spell only, Spellrune Painter's pump, Weaver of Blossoms' two mana of one
//! color, Wolfkin Outcast's cost with a Werewolf, Outland Liberator's sacrifice, Weary
//! Prisoner's defender and its back face that must attack, and the faces of Bird Admirer,
//! Fearful Villager and Harvesttide Infiltrator. Every card is read from its Oracle text.
use crate::support::*;
use game::day_night::Time;
use ir::{Color, mana::ManaSymbol};

const CARDS: [&str; 10] = ["Tovolar's Huntmaster", "Lambholt Raconteur", "Spellrune Painter", "Weaver of Blossoms", "Wolfkin Outcast",
    "Outland Liberator", "Weary Prisoner", "Bird Admirer", "Fearful Villager", "Harvesttide Infiltrator"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Lightning Bolt", "Shock", "Grizzly Bears", "Sol Ring"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolves the stack, declining any "may".
fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::No).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

/// A daybound permanent makes it day; player 1 casts nothing in their turn: it is night in
/// player 0's next main phase.
fn night(t: &mut T) {
    t.g.state_based_actions();
    assert_eq!(t.g.day_night(), Some(Time::Day));
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    cite!(["731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
}

fn board(p0: &[&str], hand: &[&str]) -> T {
    Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, p0).hand(0, hand).build()
}

fn named(t: &T, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == name).count() }
fn names(t: &T) -> Vec<String> { t.g.battlefield.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect() }

// Rules: 701.27f, 603.6a
// Given: player 0 holds Tovolar's Huntmaster (6/6, "When this creature enters, create two 2/2
// green Wolf creature tokens. / Daybound"), whose back face is Tovolar's Packleader (7/7,
// "Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens.").
// When: they cast it; then it becomes night.
// Expect: two Wolf Tokens (111.4) by day; by night it is the 7/7 Packleader and there are still two.
#[test]
fn r701_27f_tovolars_huntmaster_turned_over_does_not_enter() {
    let mut t = board(&[], &["Tovolar's Huntmaster // Tovolar's Packleader"]);
    t.mana(0, "{4}{G}{G}").cast(0, "Tovolar's Huntmaster", vec![], mana_pool("CCCCGG")).unwrap();
    drive(&mut t);
    cite!(["603.6a"]; assert_eq!(named(&t, "Wolf Token"), 2, "{:?}", names(&t)));
    night(&mut t);
    let packleader = t.find_in_battlefield("Tovolar's Packleader");
    cite!(["701.27f"]; assert_eq!((t.g.power(packleader), t.g.toughness(packleader)), (Some(7), Some(7))));
    cite!(["701.27f", "603.6a"]; assert_eq!(named(&t, "Wolf Token"), 2));
}

// Rules: 603.2, 731.2
// Given: player 0 controls Lambholt Raconteur ("Whenever you cast a noncreature spell, this
// creature deals 1 damage to each opponent. / Daybound"; at night Lambholt Ravager, 2 damage)
// and holds Lightning Bolt, Shock and Grizzly Bears.
// When: by day they cast the Bears, then the Bolt at player 1; by night the Shock.
// Expect: the Bears deal nothing; player 1 is at 16 after the Bolt and 12 after the Shock.
#[test]
fn r603_2_lambholt_raconteur_only_for_a_noncreature_spell() {
    let mut t = board(&["Lambholt Raconteur // Lambholt Ravager"], &["Grizzly Bears", "Lightning Bolt", "Shock"]);
    t.g.state_based_actions();
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    drive(&mut t);
    cite!(["603.2"]; assert_eq!(t.g.players[1].life, 20));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    drive(&mut t);
    cite!(["603.2"]; assert_eq!(t.g.players[1].life, 16));
    // player 0 cast two spells: it stays day in player 1's turn; player 1 casts nothing
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    cite!(["731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
    t.mana(0, "{R}").cast(0, "Shock", vec![player(1)], mana_pool("R")).unwrap();
    drive(&mut t);
    t.expect().rules(["603.2"]).life(1, 12).check();
}

// Rules: 611.2a, 701.27f
// Given: player 0 controls Spellrune Painter (2/3, "Whenever you cast an instant or sorcery
// spell, this creature gets +1/+1 until end of turn."; at night Spellrune Howler, 3/4, +2/+2)
// and holds Lightning Bolt and Shock.
// When: they Bolt player 1 by day; by night they Shock them.
// Expect: 3/4 by day; by night the Howler is 3/4 and then 5/6.
#[test]
fn r611_2a_spellrune_painter_and_howler_pump() {
    let mut t = board(&["Spellrune Painter // Spellrune Howler"], &["Lightning Bolt", "Shock"]);
    let painter = t.find_in_battlefield("Spellrune Painter");
    t.g.state_based_actions();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    drive(&mut t);
    cite!(["611.2a"]; assert_eq!((t.g.power(painter), t.g.toughness(painter)), (Some(3), Some(4))));
    // one spell: it stays day; player 1 casts nothing: night in player 0's next turn
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    cite!(["731.2b"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
    let howler = t.find_in_battlefield("Spellrune Howler");
    cite!(["701.27f"]; assert_eq!((t.g.power(howler), t.g.toughness(howler)), (Some(3), Some(4))));
    t.mana(0, "{R}").cast(0, "Shock", vec![player(1)], mana_pool("R")).unwrap();
    drive(&mut t);
    cite!(["611.2a"]; assert_eq!((t.g.power(howler), t.g.toughness(howler)), (Some(5), Some(6))));
}

// Rules: 106.1a, 701.27f
// Given: player 0 controls Weaver of Blossoms ("{T}: Add one mana of any color."), whose back
// face is Blossom-Clad Werewolf ("{T}: Add two mana of any one color.").
// When: it becomes night and they tap it for green.
// Expect: two green mana; a green and a red is refused.
#[test]
fn r106_1a_blossom_clad_werewolf_adds_two_of_one_color() {
    let mut t = board(&["Weaver of Blossoms // Blossom-Clad Werewolf"], &[]);
    night(&mut t);
    let werewolf = t.find_in_battlefield("Blossom-Clad Werewolf");
    let tap = |adding: Vec<ManaSymbol>| Move::Adding(vec![adding], Box::new(Move::Activate { source: werewolf, ability: 0, targets: vec![], paying: vec![] }));
    cite!(["106.1a"]; refused("that ability doesn't offer the mana said for it: say one of what it offers (608.2d)"): t.g.clone().act(0, tap(vec![ManaSymbol::Color(Color::Green), ManaSymbol::Color(Color::Red)])));
    t.g.act(0, tap(vec![ManaSymbol::Color(Color::Green); 2])).unwrap();
    cite!(["106.1a"]; assert_eq!(t.g.players[0].pool, mana_pool("GG")));
}

// Rules: 601.2f
// Given: player 0 holds Wolfkin Outcast ({5}{G}, "This spell costs {2} less to cast if you
// control a Wolf or Werewolf."); on one board they control Grizzly Bears, on another Bird
// Admirer (a Human Werewolf).
// When: they cast it for {3}{G}.
// Expect: refused with the Bears; with the Werewolf, it resolves.
#[test]
fn r601_2f_wolfkin_outcast_costs_less_with_a_werewolf() {
    let t = board(&["Grizzly Bears"], &["Wolfkin Outcast // Wedding Crasher"]);
    let card = t.find_in(0, Zone::Hand, "Wolfkin Outcast");
    let mut g = t.g.clone();
    g.players[0].pool = mana_pool("CCCG");
    cite!(["601.2f"]; refused("the supplied mana does not pay that cost, all of it and no more (601.2h, 118.3a)"): g.act(0, paid("CCCG", Move::Cast { card, targets: vec![] })));
    let mut t = board(&["Bird Admirer // Wing Shredder"], &["Wolfkin Outcast // Wedding Crasher"]);
    let card = t.find_in(0, Zone::Hand, "Wolfkin Outcast");
    t.mana(0, "{3}{G}");
    cite!(["601.2f"]; ok: t.g.act(0, paid("CCCG", Move::Cast { card, targets: vec![] })));
    drive(&mut t);
    t.expect().rules(["601.2f"]).contains(0, Zone::Battlefield, "Wolfkin Outcast").check();
}

// Rules: 115.1, 701.21a
// Given: player 0 controls Outland Liberator ("{1}, Sacrifice this creature: Destroy target
// artifact or enchantment."); player 1 controls Sol Ring and Grizzly Bears.
// When: they target the Bears; then the Sol Ring.
// Expect: the Bears are refused; the Ring is destroyed and the Liberator is in the graveyard.
#[test]
fn r115_1_outland_liberator_destroys_an_artifact() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Outland Liberator // Frenzied Trapbreaker"]).battlefield(1, &["Sol Ring", "Grizzly Bears"]).build();
    let (liberator, ring, bears) = (t.find_in_battlefield("Outland Liberator"), t.find_in_battlefield("Sol Ring"), t.find_in_battlefield("Grizzly Bears"));
    let activate = |on: ObjId| paid("C", Move::Activate { source: liberator, ability: 0, targets: vec![vec![Target::Object(on)]], paying: vec![] });
    t.mana(0, "{1}");
    cite!(["115.1"]; refused("an illegal target, Grizzly Bears: it is neither an artifact nor an enchantment (115.1)"): t.g.clone().act(0, activate(bears)));
    t.g.act(0, activate(ring)).unwrap();
    drive(&mut t);
    t.expect().rules(["701.21a"]).zone(1, Zone::Graveyard, &["Sol Ring"]).zone(0, Zone::Graveyard, &["Outland Liberator"]).check();
}

// Rules: 508.1d, 701.27f
// Given: player 0 controls Weary Prisoner (2/6, defender), whose back face is Wrathful
// Jailbreaker (6/6, "This creature attacks each combat if able.").
// When: it becomes night and player 0 declares no attackers; then it attacks.
// Expect: no attackers is refused; the Jailbreaker deals 6.
#[test]
fn r508_1d_wrathful_jailbreaker_attacks_each_combat() {
    let mut t = board(&["Weary Prisoner // Wrathful Jailbreaker"], &[]);
    night(&mut t);
    let jailbreaker = t.find_in_battlefield("Wrathful Jailbreaker");
    t.pass_all();
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) { break; }
        let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["508.1d"]; refused("Wrathful Jailbreaker attacks if able (508.1d)"): t.g.clone().act(0, Move::Attack(vec![])));
    t.g.act(0, Move::Attack(vec![(jailbreaker, Target::Player(1))])).unwrap();
    t.to_no_combat(0, Part::PostcombatMain);
    t.expect().rules(["508.1d"]).life(1, 14).check();
}

// Rules: 701.27f, 712.8e
// Given: player 0 controls Bird Admirer (1/4, reach; back Wing Shredder 3/5, reach), Fearful
// Villager (2/3, menace; back Fearsome Werewolf 4/3, menace) and Harvesttide Infiltrator (3/2,
// trample; back Harvesttide Assailant 4/4, trample).
// When: it becomes night.
// Expect: each shows its back face's power and toughness.
#[test]
fn r712_8e_back_faces_by_night() {
    let mut t = board(&["Bird Admirer // Wing Shredder", "Fearful Villager // Fearsome Werewolf", "Harvesttide Infiltrator // Harvesttide Assailant"], &[]);
    let pt = |t: &T, name: &str| { let o = t.find_in_battlefield(name); (t.g.power(o), t.g.toughness(o)) };
    t.g.state_based_actions();
    assert_eq!((pt(&t, "Bird Admirer"), pt(&t, "Fearful Villager"), pt(&t, "Harvesttide Infiltrator")), ((Some(1), Some(4)), (Some(2), Some(3)), (Some(3), Some(2))));
    night(&mut t);
    cite!(["712.8e"]; assert_eq!((pt(&t, "Wing Shredder"), pt(&t, "Fearsome Werewolf"), pt(&t, "Harvesttide Assailant")),
        ((Some(3), Some(5)), (Some(4), Some(3)), (Some(4), Some(4)))));
}
