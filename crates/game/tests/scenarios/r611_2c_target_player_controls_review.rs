//! Review of "creatures target player controls" (f906525) past the r601_2c check, with cards it
//! runs that no test named, on 611.2c's two sides: an effect that changes characteristics
//! affects only the creatures that player controls as it resolves (Arms of Hadar, Mass
//! Diminish until its caster's next turn, Sudden Spoiling, Curious Colossus, with their
//! rulings), while one that only changes the rules also binds a creature that comes later
//! (Instigator, as Goblin Diplomats' ruling says). Also: "target opponent" is not its caster
//! (Simoon), Rain of Daggers counts only what it destroyed, Tempest Caller taps, Quick Draw
//! removes first strike, Great Oak Guardian untaps. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Arms of Hadar", "Mass Diminish", "Sudden Spoiling", "Curious Colossus", "Instigator", "Simoon", "Rain of Daggers", "Tempest Caller",
        "Quick Draw", "Great Oak Guardian", "Grizzly Bears", "Craw Wurm", "Serra Angel", "Raging Goblin", "Memnite", "Darksteel Myr", "White Knight",
        "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolves the stack, answering an order of cards put into a graveyard together.
fn finish(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => return,
            other => panic!("unexpected: {other:?}"),
        }
    }
}

fn pt(t: &T, o: ObjId) -> (Option<i32>, Option<i32>) { (t.g.power(o), t.g.toughness(o)) }

// Rules: 611.2c
// Given: player 0 controls Craw Wurm and holds Arms of Hadar ("Creatures target player controls
// get -2/-2 until end of turn.") and Grizzly Bears.
// When: they cast it targeting themselves, then cast the Bears.
// Expect: the Wurm is 4/2; the Bears, which came after, are 2/2.
#[test]
fn r611_2c_arms_of_hadar_only_the_creatures_there_as_it_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Craw Wurm"]).hand(0, &["Arms of Hadar", "Grizzly Bears"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    t.mana(0, "{3}{B}").cast(0, "Arms of Hadar", vec![player(0)], mana_pool("CCCB")).unwrap();
    t.resolve();
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["611.2c"]; assert_eq!((pt(&t, wurm), pt(&t, bears)), ((Some(4), Some(2)), (Some(2), Some(2)))));
}

// Rules: 611.2c, 611.2b
// Given: player 1 controls Craw Wurm and holds Grizzly Bears; player 0 holds Mass Diminish
// ("Until your next turn, creatures target player controls have base power and toughness
// 1/1.").
// When: player 0 casts it at player 1; in player 1's turn they cast the Bears; then it is player
// 0's turn again.
// Expect: the Wurm is 1/1 through player 1's turn, and the Bears, cast after, 2/2; in player 0's
// next turn the Wurm is 6/4 again.
#[test]
fn r611_2b_mass_diminish_until_your_next_turn_and_only_those_there() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Craw Wurm"]).hand(1, &["Grizzly Bears"]).hand(0, &["Mass Diminish"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    t.mana(0, "{1}{U}").cast(0, "Mass Diminish", vec![player(1)], mana_pool("CU")).unwrap();
    t.resolve();
    cite!(["611.2c"]; assert_eq!(pt(&t, wurm), (Some(1), Some(1))));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2b"]; assert_eq!(pt(&t, wurm), (Some(1), Some(1))));
    t.mana(1, "{1}{G}").cast(1, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["611.2c"]; assert_eq!(pt(&t, bears), (Some(2), Some(2))));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert_eq!(pt(&t, wurm), (Some(6), Some(4))));
}

// Rules: 702.61a, 613.1f, 613.4b
// Given: player 1 controls Serra Angel (4/4, flying, vigilance) and holds Lightning Bolt; player
// 0 holds Sudden Spoiling ("Split second / Until end of turn, creatures target player controls
// lose all abilities and have base power and toughness 0/2.").
// When: player 0 casts it at player 1, and player 1 tries to Bolt in response.
// Expect: the Bolt is refused; the Angel is 0/2 without flying.
#[test]
fn r702_61a_sudden_spoiling_split_second_and_no_abilities() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Serra Angel"]).hand(1, &["Lightning Bolt"]).hand(0, &["Sudden Spoiling"]).build();
    let angel = t.find_in_battlefield("Serra Angel");
    t.mana(0, "{1}{B}{B}").cast(0, "Sudden Spoiling", vec![player(1)], mana_pool("CBB")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    let bolt = t.find_in(1, Zone::Hand, "Lightning Bolt");
    t.mana(1, "{R}");
    cite!(["702.61a"]; refused("an effect prohibits casting that spell"): t.g.clone().act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Player(0)]] })));
    t.g.act(1, Move::Pass).unwrap();
    t.resolve();
    cite!(["613.4b"]; assert_eq!(pt(&t, angel), (Some(0), Some(2))));
    cite!(["613.1f"]; assert!(!t.g.has(angel, "Flying") && !t.g.has(angel, "Vigilance")));
}

// Rules: 611.2c, 115.1
// Given: player 0 holds Curious Colossus ("When this creature enters, each creature target
// opponent controls loses all abilities, becomes a Coward in addition to its other types, and
// has base power and toughness 1/1."); player 1 controls Serra Angel.
// When: it enters; player 0 targets themselves, then player 1; the turn ends.
// Expect: player 0 is refused as the target; the Angel is 1/1 without flying and a Coward, and
// still is in the next turn (its ruling: the effect lasts indefinitely).
#[test]
fn r611_2c_curious_colossus_lasts_indefinitely() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Serra Angel"]).hand(0, &["Curious Colossus"]).build();
    let angel = t.find_in_battlefield("Serra Angel");
    t.mana(0, "{5}{W}{W}").cast(0, "Curious Colossus", vec![], mana_pool("CCCCCWW")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    cite!(["115.1"]; refused("you aren't an opponent"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Player(0)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    t.resolve();
    let coward = |t: &T| t.g.seen(angel, None).subtypes.iter().any(|s| s.name() == "Coward");
    cite!(["613.4b"]; assert_eq!(pt(&t, angel), (Some(1), Some(1))));
    cite!(["613.1f"]; assert!(!t.g.has(angel, "Flying") && coward(&t)));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2c"]; assert_eq!(pt(&t, angel), (Some(1), Some(1))));
    cite!(["611.2c"]; assert!(!t.g.has(angel, "Flying") && coward(&t)));
}

// Rules: 611.2c, 508.1d
// Given: player 0 controls Instigator ("{1}{B}{B}, {T}, Discard a card: Creatures target player
// controls attack this turn if able.") and Grizzly Bears, and holds Memnite and Raging Goblin
// (haste).
// When: they activate it targeting themselves, discarding Memnite; then cast the Goblin; then
// declare attackers.
// Expect: attacking with the Bears alone is refused: the Goblin, which came after, must attack
// too (a rule, not a characteristic, as Goblin Diplomats' ruling says); both attack.
#[test]
fn r611_2c_instigator_binds_a_creature_that_comes_later() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Instigator", "Grizzly Bears"]).hand(0, &["Memnite", "Raging Goblin"]).build();
    let (instigator, bears, memnite) = (t.find_in_battlefield("Instigator"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Memnite"));
    t.mana(0, "{1}{B}{B}");
    t.g.act(0, paid("CBB", Move::Activate { source: instigator, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![vec![memnite]] })).unwrap();
    t.resolve();
    t.mana(0, "{R}").cast(0, "Raging Goblin", vec![], mana_pool("R")).unwrap();
    t.resolve();
    let goblin = t.find_in_battlefield("Raging Goblin");
    t.pass_all();
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) { break; }
        let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["611.2c", "508.1d"]; refused("Raging Goblin attacks if able"): t.g.clone().act(0, Move::Attack(vec![(bears, Target::Player(1))])));
    t.g.act(0, Move::Attack(vec![(bears, Target::Player(1)), (goblin, Target::Player(1))])).unwrap();
    t.to_no_combat(0, Part::PostcombatMain);
    t.expect().rules(["508.1d"]).life(1, 17).check();
}

// Rules: 115.1, 120.3
// Given: player 0 controls Grizzly Bears and holds Simoon ("Simoon deals 1 damage to each
// creature target opponent controls."); player 1 controls Memnite and Craw Wurm.
// When: player 0 casts it at themselves; then at player 1.
// Expect: themselves is refused; Memnite dies, the Wurm has 1 damage, the Bears none.
#[test]
fn r115_1_simoon_a_target_opponent() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Memnite", "Craw Wurm"]).hand(0, &["Simoon"]).build();
    let (bears, wurm, card) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"), t.find_in(0, Zone::Hand, "Simoon"));
    t.mana(0, "{R}{G}");
    cite!(["115.1"]; refused("you aren't an opponent"): t.g.clone().act(0, paid("RG", Move::Cast { card, targets: vec![vec![Target::Player(0)]] })));
    t.g.act(0, paid("RG", Move::Cast { card, targets: vec![vec![Target::Player(1)]] })).unwrap();
    t.resolve();
    cite!(["120.3"]; assert_eq!((t.g.obj(wurm).damage, t.g.obj(bears).damage), (1, 0)));
    t.expect().rules(["120.3"]).zone(1, Zone::Graveyard, &["Memnite"]).check();
}

// Rules: 608.2c, 702.12b
// Given: player 1 controls Grizzly Bears and Darksteel Myr (indestructible); player 0 holds Rain
// of Daggers ("Destroy all creatures target opponent controls. You lose 2 life for each
// creature destroyed this way.").
// When: player 0 casts it at player 1.
// Expect: the Bears are destroyed, the Myr stays, and player 0 loses 2, not 4.
#[test]
fn r608_2c_rain_of_daggers_counts_only_what_it_destroyed() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears", "Darksteel Myr"]).hand(0, &["Rain of Daggers"]).build();
    t.mana(0, "{4}{B}{B}").cast(0, "Rain of Daggers", vec![player(1)], mana_pool("CCCCBB")).unwrap();
    finish(&mut t);
    t.expect().rules(["608.2c", "702.12b"]).life(0, 18).zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &["Darksteel Myr"]).check();
}

// Rules: 701.26a, 702.7a
// Given: player 0 controls Grizzly Bears and holds Tempest Caller ("When this creature enters,
// tap all creatures target opponent controls.") and Quick Draw ("Target creature you control
// gets +1/+1 and gains first strike until end of turn. Creatures target opponent controls lose
// first strike and double strike until end of turn."); player 1 controls White Knight (first
// strike) and Craw Wurm.
// When: player 0 casts Quick Draw on their Bears at player 1, then Tempest Caller at player 1.
// Expect: the Knight loses first strike, the Bears are 3/3 with first strike; then both of
// player 1's creatures are tapped and player 0's are not.
#[test]
fn r701_26a_quick_draw_and_tempest_caller() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["White Knight", "Craw Wurm"])
        .hand(0, &["Quick Draw", "Tempest Caller"]).build();
    let (bears, knight, wurm) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("White Knight"), t.find_in_battlefield("Craw Wurm"));
    let card = t.find_in(0, Zone::Hand, "Quick Draw");
    t.mana(0, "{R}");
    t.g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(bears)], vec![Target::Player(1)]] })).unwrap();
    t.resolve();
    cite!(["702.7a"]; assert!(!t.g.has(knight, "First strike") && t.g.has(bears, "First strike")));
    cite!(["702.7a"]; assert_eq!(pt(&t, bears), (Some(3), Some(3))));
    t.mana(0, "{2}{U}{U}").cast(0, "Tempest Caller", vec![], mana_pool("CCUU")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    t.resolve();
    let caller = t.find_in_battlefield("Tempest Caller");
    cite!(["701.26a"]; assert!(t.g.obj(knight).tapped && t.g.obj(wurm).tapped));
    cite!(["701.26a"]; assert!(!t.g.obj(bears).tapped && !t.g.obj(caller).tapped));
}

// Rules: 701.26b, 611.2c
// Given: player 1 controls Grizzly Bears, tapped, and Craw Wurm, untapped; it is player 1's
// turn and player 0 holds Great Oak Guardian (flash, "When this creature enters, creatures
// target player controls get +2/+2 until end of turn. Untap them.").
// When: player 0 flashes it in during player 1's main phase at player 1.
// Expect: both of player 1's creatures get +2/+2 and are untapped; the Guardian is 4/5.
#[test]
fn r701_26b_great_oak_guardian_untaps_and_pumps() {
    let mut t = Board::new(2).fill(5).active(1).at(Part::PrecombatMain).tapped(1, &["Grizzly Bears"]).battlefield(1, &["Craw Wurm"])
        .hand(0, &["Great Oak Guardian"]).build();
    let (bears, wurm) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"));
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{5}{G}").cast(0, "Great Oak Guardian", vec![], mana_pool("CCCCCG")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    t.resolve();
    let guardian = t.find_in_battlefield("Great Oak Guardian");
    cite!(["611.2c"]; assert_eq!((pt(&t, bears), pt(&t, wurm), pt(&t, guardian)), ((Some(4), Some(4)), (Some(8), Some(6)), (Some(4), Some(5)))));
    cite!(["701.26b"]; assert!(!t.g.obj(bears).tapped && !t.g.obj(wurm).tapped));
}
