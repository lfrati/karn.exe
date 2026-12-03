//! Review of "can attack as though it didn't have defender" (128003f) past the r702_3 check,
//! with real cards, on the side that must not change: only while equipped on a creature with
//! defender (Warmonger's Chariot), "this turn" ends with the turn, also when activated in an
//! opponent's turn (Wall of One Thousand Cuts), "activate only once each turn" (Walking Wall),
//! summoning sickness still applies (302.6), an Aura that enchants only a Wall (Animate Wall), any
//! Aura (Pillar of War), and a counter of any kind (Demon Wall). Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Warmonger's Chariot", "Wall of One Thousand Cuts", "Walking Wall", "Krotiq Nestguard", "Animate Wall", "Pillar of War", "Holy Strength", "Demon Wall",
        "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes into combat: whether player 0 is asked to declare attackers, which they are not when
/// no creature of theirs can attack (508.1a).
fn to_attackers(t: &mut T) -> bool {
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { return true; }
        if t.g.part == Part::PostcombatMain { return false; }
        t.g.act(t.g.priority, Move::Pass).unwrap();
    }
    panic!("never left combat");
}
/// Player 0 declares `list` attacking player 1, on a copy of the game.
fn attack(t: &T, list: &[ObjId]) -> Result<(), String> {
    t.g.clone().act(0, Move::Attack(list.iter().map(|o| (*o, Target::Player(1))).collect()))
}
fn activated(t: &T, o: ObjId, n: usize) -> usize {
    t.g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, ir::Ability::Activated { .. })).nth(n).unwrap().0
}
fn activate(t: &mut T, o: ObjId, n: usize, units: &str, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let ability = activated(t, o, n);
    t.g.players[0].pool = mana_pool(units);
    t.g.act(0, paid(units, Move::Activate { source: o, ability, targets, paying: vec![] }))?;
    t.pass_all();
    Ok(())
}

// Rules: 702.3b, 301.5
// Given: player 0 controls Warmonger's Chariot, Walking Wall (defender) and Grizzly Bears.
// When: the Chariot is on the Wall; then equipped to the Bears instead.
// Expect: on the Wall, the Wall (2/8) can attack. On the Bears (4/4), the Wall can't attack
// again, and the Bears attack as before.
#[test]
fn r702_3b_warmongers_chariot_only_while_it_equips_a_defender() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Warmonger's Chariot", "Walking Wall", "Grizzly Bears"]).build();
    let (chariot, wall, bears) = (t.find_in_battlefield("Warmonger's Chariot"), t.find_in_battlefield("Walking Wall"), t.find_in_battlefield("Grizzly Bears"));
    t.g.attach(chariot, Target::Object(wall));
    assert_eq!((t.g.power(wall), t.g.toughness(wall)), (Some(2), Some(8)));
    let mut on_wall = t.clone();
    assert!(to_attackers(&mut on_wall));
    cite!(["702.3b"]; ok: attack(&on_wall, &[wall]));
    activate(&mut t, chariot, 0, "CCC", vec![vec![Target::Object(bears)]]).unwrap();
    assert_eq!((t.g.power(bears), t.g.toughness(bears)), (Some(4), Some(4)));
    assert!(to_attackers(&mut t));
    cite!(["702.3b", "301.5"]; refused("can't attack"): attack(&t, &[wall]));
    cite!(["301.5"]; ok: attack(&t, &[bears]));
}

// Rules: 702.3b, 611.2b
// Given: player 0 controls Wall of One Thousand Cuts ("{W}: This creature can attack this turn as
// though it didn't have defender.").
// When: player 0 activates it in player 1's turn; then it is player 0's turn.
// Expect: "this turn" was player 1's: in player 0's turn the Wall can't attack. Activated again,
// it can.
#[test]
fn r611_2b_this_turn_activated_in_an_opponents_turn_ends_with_it() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Wall of One Thousand Cuts"]).build();
    let wall = t.find_in_battlefield("Wall of One Thousand Cuts");
    t.g.act(1, Move::Pass).unwrap();
    activate(&mut t, wall, 0, "W", vec![]).unwrap();
    t.to_no_combat(0, Part::PrecombatMain);
    let mut before = t.clone();
    cite!(["611.2b", "702.3b"]; assert!(!to_attackers(&mut before)));
    activate(&mut t, wall, 0, "W", vec![]).unwrap();
    assert!(to_attackers(&mut t));
    cite!(["702.3b"]; ok: attack(&t, &[wall]));
}

// Rules: 602.5b, 702.3b
// Given: player 0 controls Walking Wall ("{3}: This creature gets +3/-1 until end of turn and can
// attack this turn as though it didn't have defender. Activate only once each turn.").
// When: player 0 activates it, then tries again; then it is player 0's next turn.
// Expect: a 3/5 that can attack; the second activation is refused. Next turn it can't attack
// and is 0/6.
#[test]
fn r602_5b_walking_wall_once_each_turn_and_only_this_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Walking Wall"]).build();
    let wall = t.find_in_battlefield("Walking Wall");
    activate(&mut t, wall, 0, "CCC", vec![]).unwrap();
    assert_eq!((t.g.power(wall), t.g.toughness(wall)), (Some(3), Some(5)));
    cite!(["602.5b"]; refused("only once each turn"): activate(&mut t.clone(), wall, 0, "CCC", vec![]));
    let mut now = t.clone();
    assert!(to_attackers(&mut now));
    cite!(["702.3b"]; ok: attack(&now, &[wall]));
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    assert_eq!((t.g.power(wall), t.g.toughness(wall)), (Some(0), Some(6)));
    cite!(["611.2b", "702.3b"]; assert!(!to_attackers(&mut t)));
}

// Rules: 302.6, 702.3b
// Given: player 0 holds Krotiq Nestguard ({2}{G}, defender, "{2}{G}: This creature can attack
// this turn as though it didn't have defender.").
// When: player 0 casts it and activates its ability the same turn.
// Expect: it may attack as though it didn't have defender, but it is summoning sick: refused.
#[test]
fn r302_6_a_defender_allowed_to_attack_is_still_summoning_sick() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Krotiq Nestguard"]).build();
    t.mana(0, "{2}{G}").cast(0, "Krotiq Nestguard", vec![], mana_pool("CCG")).unwrap();
    t.pass_all();
    let nestguard = t.find_in_battlefield("Krotiq Nestguard");
    activate(&mut t, nestguard, 0, "CCG", vec![]).unwrap();
    cite!(["302.6"]; assert!(!to_attackers(&mut t)));
}

// Rules: 303.4a, 702.3b
// Given: player 0 controls Walking Wall (Wall), Krotiq Nestguard (Insect) and Pillar of War, and
// holds Animate Wall ("Enchant Wall") and Holy Strength ("Enchant creature").
// When: player 0 casts Animate Wall at the Nestguard, then at the Walking Wall; Holy Strength on
// the Pillar.
// Expect: the Nestguard is no Wall: refused as a target. The enchanted Wall and the enchanted
// Pillar can attack; the Nestguard still can't.
#[test]
fn r303_4a_animate_wall_only_on_a_wall_and_pillar_of_war_with_any_aura() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Walking Wall", "Krotiq Nestguard", "Pillar of War"]).hand(0, &["Animate Wall", "Holy Strength"]).build();
    let (wall, nestguard, pillar) = (t.find_in_battlefield("Walking Wall"), t.find_in_battlefield("Krotiq Nestguard"), t.find_in_battlefield("Pillar of War"));
    cite!(["702.3b"]; assert!(!to_attackers(&mut t.clone())));
    t.mana(0, "{W}");
    cite!(["303.4a"]; refused("it isn't a Wall"): t.clone().cast(0, "Animate Wall", vec![Tgt::Object(nestguard)], mana_pool("W")).map(|_| ()));
    t.cast(0, "Animate Wall", vec![Tgt::Object(wall)], mana_pool("W")).unwrap();
    t.pass_all();
    t.mana(0, "{W}").cast(0, "Holy Strength", vec![Tgt::Object(pillar)], mana_pool("W")).unwrap();
    t.pass_all();
    assert!(to_attackers(&mut t));
    cite!(["702.3b"]; ok: attack(&t, &[wall, pillar]));
    cite!(["702.3b"]; refused("can't attack"): attack(&t, &[nestguard]));
}

// Rules: 702.3b, 122.1
// Given: player 0 controls Demon Wall ("As long as this creature has a counter on it, it can
// attack as though it didn't have defender.").
// When: without counters; with a -1/-1 counter; with two +1/+1 counters from its ability.
// Expect: without, it can't attack; a counter of any kind lets it: the 2/2 can attack, and so does
// the 5/5.
#[test]
fn r122_1_demon_wall_attacks_with_a_counter_of_any_kind() {
    for (counter, pt) in [(None, (3, 3)), (Some("-1/-1"), (2, 2)), (Some("+1/+1"), (5, 5))] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Demon Wall"]).build();
        let wall = t.find_in_battlefield("Demon Wall");
        match counter {
            Some("+1/+1") => activate(&mut t, wall, 0, "CCCCCB", vec![]).unwrap(),
            Some(kind) => t.g.put_counters(wall, kind, 1),
            None => {}
        }
        assert_eq!((t.g.power(wall), t.g.toughness(wall)), (Some(pt.0), Some(pt.1)));
        let asked = to_attackers(&mut t);
        cite!(["702.3b", "122.1"]; case: counter.unwrap_or("none"); assert_eq!(asked && attack(&t, &[wall]).is_ok(), counter.is_some()));
    }
}
