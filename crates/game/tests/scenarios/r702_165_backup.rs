//! Backup (702.165): "When this creature enters, put N +1/+1 counters on target creature. If
//! that's another creature, it gains the non-backup abilities of this creature printed below
//! this one until end of turn." Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::Decision;
use game::{Game, Move, ObjId, Target, Zone};

const BEARS: usize = 0;
const CRYPTOMANCER: usize = 1;
const MAULER: usize = 2;
const BERSERKER: usize = 3;
const THRILLSEEKER: usize = 4;
const ISLAND: usize = 5;
const SLINGER: usize = 6;
const KAVU: usize = 7;

/// Grizzly Bears; Saiba Cryptomancer (Backup 1, then Hexproof); Gloomfang Mauler
/// (Swampcycling {2}, then Backup 2, then Menace); Scorn-Blade Berserker (Backup 1, then "{1},
/// Sacrifice this creature: Draw a card."); Voldaren Thrillseeker (Backup 2, then "{1},
/// Sacrifice this creature: It deals damage equal to its power to any target."); Island; Bola
/// Slinger (Backup 1, then "Whenever this creature attacks, tap target artifact or creature an
/// opponent controls."); Chomping Kavu (Backup 1, then "This creature can't be blocked by
/// creatures with power 2 or less.").
fn setup() -> Game {
    let defs: Vec<_> = ["Grizzly Bears", "Saiba Cryptomancer", "Gloomfang Mauler", "Scorn-Blade Berserker", "Voldaren Thrillseeker", "Island", "Bola Slinger", "Chomping Kavu"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, ISLAND, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn resolve(g: &mut Game) { for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); } }

/// Casts the backup creature and resolves its trigger targeting `on` (None: the new creature).
fn backup(g: &mut Game, def: usize, cost: &str, on: Option<ObjId>) -> ObjId {
    let card = g.put(0, def, Zone::Hand);
    g.players[0].pool = mana_pool(cost);
    g.act(0, paid(cost, Move::Cast { card, targets: vec![] })).unwrap();
    resolve(g);
    assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. })), "{:?}", g.decision);
    let creature = g.battlefield.iter().copied().find(|o| g.obj(*o).card == Some(def)).expect("the creature entered");
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(on.unwrap_or(creature))]])).unwrap();
    resolve(g);
    creature
}
fn plus(g: &Game, o: ObjId) -> u32 { g.counters(o).get("+1/+1").copied().unwrap_or(0) }

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Saiba Cryptomancer", "Gloomfang Mauler", "Scorn-Blade Berserker", "Voldaren Thrillseeker", "Serpent-Blade Assailant", "Boon-Bringer Valkyrie", "Bola Slinger"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_165a_another_creature_gets_the_counters_and_the_abilities_below_until_end_of_turn() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let cryptomancer = backup(&mut g, CRYPTOMANCER, "CU", Some(bears));
    cite!(["702.165a"]; assert_eq!((plus(&g, bears), g.has(bears, "Hexproof")), (1, true)));
    // the creature with backup keeps its own abilities (ruling)
    cite!(["702.165a"]; assert_eq!((plus(&g, cryptomancer), g.has(cryptomancer, "Hexproof")), (0, true)));
    let turn = g.turn;
    while g.turn == turn {
        let mv = if matches!(g.decision, Some(Decision::Attackers { .. })) { Move::Attack(vec![]) } else { Move::Pass };
        g.act(g.priority, mv).unwrap();
    }
    cite!(["702.165a", "514.2"]; assert_eq!((plus(&g, bears), g.has(bears, "Hexproof")), (1, false)));
}

#[test]
fn r702_165a_only_the_abilities_printed_below_backup_and_counters_by_its_number() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    backup(&mut g, MAULER, "CCCCCBB", Some(bears));
    // Swampcycling is printed above Backup 2
    cite!(["702.165a"]; assert_eq!((plus(&g, bears), g.has(bears, "Menace"), g.has(bears, "Swampcycling")), (2, true, false)));
}

#[test]
fn r702_165a_on_itself_it_gets_only_the_counters() {
    let mut g = setup();
    let berserker = backup(&mut g, BERSERKER, "B", None);
    cite!(["702.165a"]; assert_eq!(plus(&g, berserker), 1));
    // its two printed abilities, backup and the activated one, and no third: none was gained
    // (ruling: "that creature will get +1/+1 counters, but it won't gain additional abilities")
    let hand = g.players[0].hand.len();
    g.players[0].pool = mana_pool("C");
    cite!(["702.165a"]; refused("that is not an activated ability of that permanent"): g.act(0, paid("C", Move::Activate { source: berserker, ability: 2, targets: vec![], paying: vec![] })));
    g.players[0].pool = mana_pool("C");
    g.act(0, paid("C", Move::Activate { source: berserker, ability: 1, targets: vec![], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["702.165a"]; assert_eq!((g.obj(berserker).zone, g.players[0].hand.len()), (Zone::Gone, hand + 1)));
}

#[test]
fn r702_165a_a_gained_activated_ability_is_the_gaining_creatures() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let berserker = backup(&mut g, BERSERKER, "B", Some(bears));
    let hand = g.players[0].hand.len();
    // "Sacrifice this creature" sacrifices the creature that has the gained ability (113.2c)
    g.players[0].pool = mana_pool("C");
    g.act(0, paid("C", Move::Activate { source: bears, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["702.165a", "113.2c"]; assert_eq!((g.obj(bears).zone, g.battlefield.contains(&berserker), g.players[0].hand.len()), (Zone::Gone, true, hand + 1)));
}

#[test]
fn r702_165a_a_gained_ability_reads_the_gaining_creatures_power() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    backup(&mut g, THRILLSEEKER, "CCR", Some(bears));
    cite!(["702.165a"]; assert_eq!(g.power(bears), Some(4)));
    // "It deals damage equal to its power": the sacrificed Bears' last power, 4 (608.2h)
    g.players[0].pool = mana_pool("C");
    g.act(0, paid("C", Move::Activate { source: bears, ability: 0, targets: vec![vec![Target::Player(1)]], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["702.165a", "608.2h"]; assert_eq!(g.players[1].life, 16));
}

#[test]
fn r702_165a_a_gained_triggered_ability_triggers_on_the_gaining_creature() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let theirs = g.put(1, BEARS, Zone::Battlefield);
    let slinger = backup(&mut g, SLINGER, "CCCW", Some(bears));
    while !matches!(g.decision, Some(Decision::Attackers { .. })) { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::Attack(vec![(bears, Target::Player(1))])).unwrap();
    // "Whenever this creature attacks": the Bears, which has the ability (113.2c, 508.1m)
    cite!(["702.165a", "603.2"]; assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. })), "{:?}", g.decision));
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(theirs)]])).unwrap();
    resolve(&mut g);
    cite!(["702.165a"]; assert_eq!((g.obj(theirs).tapped, g.obj(slinger).tapped), (true, false)));
}

#[test]
fn r702_165a_a_gained_static_ability_restricts_the_gaining_creature() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let theirs = g.put(1, BEARS, Zone::Battlefield);
    let kavu = backup(&mut g, KAVU, "CCCG", Some(bears));
    // the Bears, 3/3 with its counter, can't be blocked by a 2/2; the Kavu, 4/4, keeps its own
    cite!(["702.165a", "509.1b"]; assert_eq!((g.cant_block(theirs, bears, &[theirs]), g.cant_block(theirs, kavu, &[theirs])), (true, true)));
    let turn = g.turn;
    while g.turn == turn {
        let mv = if matches!(g.decision, Some(Decision::Attackers { .. })) { Move::Attack(vec![]) } else { Move::Pass };
        g.act(g.priority, mv).unwrap();
    }
    cite!(["702.165a", "514.2"]; assert!(!g.cant_block(theirs, bears, &[theirs])));
}
