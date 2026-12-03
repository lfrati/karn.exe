//! Review of "tap or untap" (c09c0e4) past the r701_26 check, with real cards: a land untapped
//! for mana again, a first target gone before Toils of Night and Day resolves (608.2b) and the
//! same permanent twice refused, an attacking creature tapped stays in combat (506.4), "an
//! opponent controls" and "that creature" and "equipped creature" without a target, and a
//! sacrifice cost. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Twiddle", "Toils of Night and Day", "Pestermite", "Hyperion Blacksmith", "Sword of the Paruns", "Vedalken Anatomist", "Teardrop Kami",
        "Shock", "Island", "Grizzly Bears", "Wind Drake", "Sol Ring"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const TAP: usize = 0;
const UNTAP: usize = 1;

/// Resolves to the choice to tap or untap and returns what it offers, by the objects.
fn offered(t: &mut T) -> Vec<Vec<ObjId>> {
    match t.settle() {
        Boundary::Question(0, Asked::Alternative { among, optional: true }) => among.iter().map(|o| match &o.body {
            game::state::ActionOptionBody::Objects { among, .. } => among.clone(),
            other => panic!("{other:?}"),
        }).collect(),
        other => panic!("a choice to tap or untap, not {other:?}"),
    }
}
fn choose(t: &mut T, which: usize) {
    t.answer(0, Answer::Alternative(which)).unwrap();
    t.resolve();
}

// Rules: 701.26b, 608.2d
// Given: player 0 controls a tapped Island and holds Twiddle.
// When: player 0 casts Twiddle at the Island and untaps it.
// Expect: the Island is untapped and taps for {U} again.
#[test]
fn r701_26b_twiddle_untaps_a_land_for_mana_again() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).tapped(0, &["Island"]).hand(0, &["Twiddle"]).build();
    let island = t.find_in_battlefield("Island");
    t.mana(0, "{U}").cast(0, "Twiddle", vec![Tgt::Object(island)], mana_pool("U")).unwrap();
    assert_eq!(offered(&mut t), vec![vec![island], vec![island]]);
    choose(&mut t, UNTAP);
    cite!(["701.26b"]; assert!(!t.g.obj(island).tapped));
    t.g.act(0, Move::Activate { source: island, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    cite!(["701.26b"]; assert_eq!(t.g.players[0].pool, mana_pool("U")));
}

// Rules: 608.2b, 115.3
// Given: player 1 controls Grizzly Bears and Wind Drake; player 0 holds Toils of Night and Day
// and Shock.
// When: player 0 casts Toils at the Bears, then the Drake; the same permanent twice is refused.
// In response player 0 Shocks the Bears.
// Expect: the Bears are gone: only the Drake is offered, and tapped.
#[test]
fn r608_2b_toils_of_night_and_day_skips_a_target_gone() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears", "Wind Drake"]).hand(0, &["Toils of Night and Day", "Shock"]).build();
    let (bears, drake) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Wind Drake"));
    let toils = t.find_in(0, Zone::Hand, "Toils of Night and Day");
    t.mana(0, "{2}{U}");
    cite!(["115.3"]; refused("another target must differ from the preceding targets"): t.g.clone().act(0, paid("CCU", Move::Cast { card: toils, targets: vec![vec![Target::Object(bears)], vec![Target::Object(bears)]] })));
    t.g.act(0, paid("CCU", Move::Cast { card: toils, targets: vec![vec![Target::Object(bears)], vec![Target::Object(drake)]] })).unwrap();
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    cite!(["608.2b"]; assert_eq!(offered(&mut t), vec![vec![drake], vec![drake]]));
    choose(&mut t, TAP);
    cite!(["608.2b", "701.26a"]; assert!(t.g.obj(drake).tapped && !t.g.battlefield.contains(&bears)));
}

// Rules: 506.4, 510.1
// Given: player 1 attacks player 0 with Grizzly Bears; player 0 holds Pestermite (Flash).
// When: after attackers are declared, player 0 flashes in Pestermite and taps the Bears.
// Expect: a tapped attacking creature is still attacking: it deals 2 to player 0.
#[test]
fn r506_4_an_attacker_tapped_stays_in_combat() {
    let mut t = Board::new(2).fill(5).battlefield(1, &["Grizzly Bears"]).hand(0, &["Pestermite"]).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.pass_all();
    let mut flashed = false;
    for _ in 0..200 {
        if t.g.part == Part::PostcombatMain { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![(bears, Target::Player(0))])).unwrap(); }
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((0, Asked::Priority)) if t.g.part == Part::DeclareAttackers && !flashed => {
                    flashed = true;
                    t.mana(0, "{2}{U}").cast(0, "Pestermite", vec![], mana_pool("CCU")).unwrap();
                    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
                    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
                    assert_eq!(offered(&mut t), vec![vec![bears], vec![bears]]);
                    choose(&mut t, TAP);
                    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped));
                }
                Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                other => panic!("unexpected {other:?}"),
            },
        }
    }
    assert!(flashed);
    cite!(["506.4", "510.1"]; assert_eq!(t.g.players[0].life, 18));
}

// Rules: 115.1, 701.26a
// Given: player 0 controls Hyperion Blacksmith ("{T}: You may tap or untap target artifact an
// opponent controls.") and Sol Ring; player 1 controls Sol Ring.
// When: player 0 activates the Blacksmith.
// Expect: their own Ring is refused as a target; player 1's is tapped.
#[test]
fn r115_1_hyperion_blacksmith_targets_only_an_opponents_artifact() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hyperion Blacksmith", "Sol Ring"]).battlefield(1, &["Sol Ring"]).build();
    let smith = t.find_in_battlefield("Hyperion Blacksmith");
    let ring = |t: &T, p: usize| t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == "Sol Ring" && t.g.controller(*o) == p).unwrap();
    let (mine, theirs) = (ring(&t, 0), ring(&t, 1));
    let activate = |on: ObjId| Move::Activate { source: smith, ability: 0, targets: vec![vec![Target::Object(on)]], paying: vec![] };
    cite!(["115.1"]; refused("an illegal target, Sol Ring: the target is one an opponent controls, and you control it"): t.g.clone().act(0, activate(mine)));
    t.g.act(0, activate(theirs)).unwrap();
    assert_eq!(offered(&mut t), vec![vec![theirs], vec![theirs]]);
    choose(&mut t, TAP);
    cite!(["701.26a"]; assert_eq!((t.g.obj(theirs).tapped, t.g.obj(mine).tapped), (true, false)));
}

// Rules: 701.26a, 613.4c
// Given: player 0 controls Sword of the Paruns attached to Grizzly Bears, and Wind Drake.
// When: player 0 pays {3}: tap the equipped creature.
// Expect: untapped, untapped creatures get +0/+2 (the Drake 2/4); tapped, tapped creatures get
// +2/+0 (the Bears 4/2) and the untapped Drake is 2/2.
#[test]
fn r701_26a_sword_of_the_paruns_taps_its_equipped_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sword of the Paruns", "Grizzly Bears", "Wind Drake"]).build();
    let (sword, bears, drake) = (t.find_in_battlefield("Sword of the Paruns"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Wind Drake"));
    t.g.attach(sword, Target::Object(bears));
    cite!(["613.4c"]; assert_eq!((t.g.power(bears), t.g.toughness(bears), t.g.toughness(drake)), (Some(2), Some(4), Some(4))));
    t.mana(0, "{3}");
    t.g.act(0, paid("CCC", Move::Activate { source: sword, ability: 2, targets: vec![], paying: vec![] })).unwrap();
    assert_eq!(offered(&mut t), vec![vec![bears], vec![bears]]);
    choose(&mut t, TAP);
    cite!(["701.26a", "613.4c"]; assert_eq!((t.g.power(bears), t.g.toughness(bears), t.g.power(drake), t.g.toughness(drake)), (Some(4), Some(2), Some(2), Some(2))));
}

// Rules: 608.2c, 701.26a
// Given: player 0 controls Vedalken Anatomist ("{2}{U}, {T}: Put a -1/-1 counter on target
// creature. You may tap or untap that creature.") and Teardrop Kami ("Sacrifice this creature:
// You may tap or untap target creature."); player 1 controls Grizzly Bears and Wind Drake.
// When: the Anatomist at the Bears, tapping them; the Kami, sacrificed, at the Drake.
// Expect: the Bears 1/1 with a counter and tapped; the Drake tapped and the Kami in the graveyard.
#[test]
fn r608_2c_that_creature_and_a_sacrifice_cost() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Vedalken Anatomist", "Teardrop Kami"]).battlefield(1, &["Grizzly Bears", "Wind Drake"]).build();
    let (anatomist, kami) = (t.find_in_battlefield("Vedalken Anatomist"), t.find_in_battlefield("Teardrop Kami"));
    let (bears, drake) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Wind Drake"));
    t.mana(0, "{2}{U}");
    t.g.act(0, paid("CCU", Move::Activate { source: anatomist, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] })).unwrap();
    cite!(["608.2c"]; assert_eq!(offered(&mut t), vec![vec![bears], vec![bears]]));
    choose(&mut t, TAP);
    cite!(["608.2c"]; assert_eq!((t.g.power(bears), t.g.toughness(bears), t.g.obj(bears).tapped), (Some(1), Some(1), true)));
    t.g.act(0, Move::Activate { source: kami, ability: 0, targets: vec![vec![Target::Object(drake)]], paying: vec![] }).unwrap();
    assert_eq!(offered(&mut t), vec![vec![drake], vec![drake]]);
    choose(&mut t, TAP);
    cite!(["701.26a"]; assert!(t.g.obj(drake).tapped));
    t.expect().rules(["701.26a"]).zone(0, Zone::Graveyard, &["Teardrop Kami"]).check();
}
