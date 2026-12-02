//! "can attack as though it didn't have defender" (609.4): the creature's defender says it
//! can't attack (702.3b), and this effect sets that rule aside for it, as a static ability
//! while its condition holds (611.3a) or as a resolved effect for the turn (514.2). It is a
//! rule-changing effect, so what it affects is not locked in (611.2c).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::{Ability, Part};

fn main_phase(g: &mut Game) {
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

fn activate(g: &mut Game, o: ObjId, units: &str) {
    let ability = g.abilities(o).iter().position(|a| matches!(&**a, Ability::Activated { .. })).unwrap();
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Activate { source: o, ability, targets: vec![], paying: vec![] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn to_attackers(g: &mut Game) {
    while !matches!(&g.decision, Some(game::state::Decision::Attackers { .. })) { g.act(g.priority, Move::Pass).unwrap(); }
}

/// Past the end of this turn and into the next player's main phase.
fn next_turn(g: &mut Game) {
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
}

#[test]
fn r702_3b_shipwreck_sentry_attacks_after_an_artifact_entered_under_your_control() {
    let trinket = CardDef::new("Trinket", "{0}", "Artifact", "", None).expect("trinket");
    let mut g = Game::new(vec![oracle("Shipwreck Sentry"), trinket], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let sentry = g.put(0, 0, Zone::Battlefield);
    main_phase(&mut g);
    cite!(["702.3b"]; case: "no artifact entered"; assert!(g.cant_attack(sentry, Target::Player(1))));
    let card = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["609.4", "611.3a"]; case: "an artifact entered"; assert!(!g.cant_attack(sentry, Target::Player(1))));
    to_attackers(&mut g);
    g.act(0, Move::Attack(vec![(sentry, Target::Player(1))])).unwrap();
    next_turn(&mut g);
    cite!(["510.2"]; assert_eq!(g.players[1].life, 17));
    // a new turn: no artifact has entered in it
    cite!(["611.3a"]; case: "the next turn"; assert!(g.cant_attack(sentry, Target::Player(0))));
}

#[test]
fn r514_2_krotiq_nestguard_can_attack_the_turn_its_ability_resolves() {
    let mut g = Game::new(vec![oracle("Krotiq Nestguard")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    let wall = g.put(0, 0, Zone::Battlefield);
    main_phase(&mut g);
    cite!(["702.3b"]; case: "before"; assert!(g.cant_attack(wall, Target::Player(1))));
    activate(&mut g, wall, "GGG");
    cite!(["609.4"]; case: "this turn"; assert!(!g.cant_attack(wall, Target::Player(1))));
    next_turn(&mut g);
    cite!(["514.2"]; case: "the next turn"; assert!(g.cant_attack(wall, Target::Player(0))));
}

#[test]
fn r611_2c_wakestone_gargoyle_lets_defenders_attack_that_come_under_your_control_later() {
    let wall = CardDef::new("Hasty Wall", "{0}", "Creature — Wall", "Defender, haste", Some((0, 4))).expect("wall");
    let mut g = Game::new(vec![oracle("Wakestone Gargoyle"), wall], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let gargoyle = g.put(0, 0, Zone::Battlefield);
    let theirs = g.put(1, 1, Zone::Battlefield);
    main_phase(&mut g);
    activate(&mut g, gargoyle, "WW");
    cite!(["609.4"]; case: "itself"; assert!(!g.cant_attack(gargoyle, Target::Player(1))));
    let later = g.put(0, 1, Zone::Battlefield);
    cite!(["611.2c"]; case: "a defender that came later"; assert!(!g.cant_attack(later, Target::Player(1))));
    cite!(["702.3b"]; case: "an opponent's defender"; assert!(g.cant_attack(theirs, Target::Player(0))));
}

#[test]
fn r702_94_colossus_of_akros_attacks_with_trample_once_monstrous() {
    let mut g = Game::new(vec![oracle("Colossus of Akros")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    let colossus = g.put(0, 0, Zone::Battlefield);
    main_phase(&mut g);
    cite!(["702.3b"]; case: "not monstrous"; assert!(g.cant_attack(colossus, Target::Player(1)) && !g.has(colossus, "Trample")));
    activate(&mut g, colossus, "CCCCCCCCCC");
    cite!(["702.94a", "609.4"]; case: "monstrous"; assert!(!g.cant_attack(colossus, Target::Player(1)) && g.has(colossus, "Trample")));
    cite!(["702.94a"]; assert_eq!(g.power(colossus), Some(20)));
}

#[test]
fn r609_4_rolling_stones_lets_walls_attack_and_no_other_defender() {
    let wall = CardDef::new("Wall", "{0}", "Creature — Wall", "Defender", Some((0, 4))).expect("wall");
    let golem = CardDef::new("Golem", "{0}", "Artifact Creature — Golem", "Defender", Some((3, 3))).expect("golem");
    let mut g = Game::new(vec![oracle("Rolling Stones"), wall, golem], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    g.put(0, 0, Zone::Battlefield);
    let mine = g.put(0, 1, Zone::Battlefield);
    let theirs = g.put(1, 1, Zone::Battlefield);
    let golem = g.put(0, 2, Zone::Battlefield);
    main_phase(&mut g);
    cite!(["609.4"]; case: "a Wall"; assert!(!g.cant_attack(mine, Target::Player(1))));
    cite!(["609.4"]; case: "an opponent's Wall"; assert!(!g.cant_attack(theirs, Target::Player(0))));
    cite!(["702.3b"]; case: "not a Wall"; assert!(g.cant_attack(golem, Target::Player(1))));
}
