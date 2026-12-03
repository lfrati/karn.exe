//! "When this creature dies this turn, return it …" (Golden Guardian), "When this creature
//! leaves the battlefield this turn, sacrifice that creature" (Phantasmal Mount), "Until end of
//! turn, whenever Lyra deals combat damage to a player, draw two cards" (Lyra, Tolarian
//! Archangel): a delayed triggered ability made by the source's ability, of the source itself
//! (603.7c), for as long as it says (603.7b).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::Decision;
use ir::Part;

fn resolve(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn named(g: &Game, name: &str) -> Option<ObjId> {
    g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == name)
}

fn start(defs: Vec<CardDef>, filler: usize) -> Game {
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, filler, Zone::Library); } }
    g
}

fn main_phase(g: &mut Game) {
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r603_7c_golden_guardian_returns_transformed_when_it_dies_fighting() {
    let giant = CardDef::new("Giant", "{4}", "Creature — Giant", "", Some((6, 6))).expect("giant");
    let mut g = start(vec![oracle("Golden Guardian"), giant], 1);
    let guardian = g.put(0, 0, Zone::Battlefield);
    let giant = g.put(0, 1, Zone::Battlefield);
    main_phase(&mut g);
    g.players[0].pool = mana_pool("RR");
    g.act(0, paid("RR", Move::Activate { source: guardian, ability: 1, targets: vec![vec![Target::Object(giant)]], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["701.14a"]; assert_eq!(g.obj(giant).damage, 4));
    let garrison = named(&g, "Gold-Forge Garrison");
    cite!(["603.7c", "712.14"]; assert!(garrison.is_some_and(|o| g.controller(o) == 0)));
    cite!(["603.7c"]; case: "not the other creature"; assert!(g.battlefield.contains(&giant)));
}

#[test]
fn r603_7c_phantasmal_mount_leaving_sacrifices_the_creature_it_boosted() {
    let sprite = CardDef::new("Sprite", "{U}", "Creature — Faerie", "", Some((1, 1))).expect("sprite");
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target permanent.", None).expect("unmake");
    let mut g = start(vec![oracle("Phantasmal Mount"), sprite, unmake], 1);
    let mount = g.put(0, 0, Zone::Battlefield);
    let sprite = g.put(0, 1, Zone::Battlefield);
    main_phase(&mut g);
    g.act(0, Move::Activate { source: mount, ability: 1, targets: vec![vec![Target::Object(sprite)]], paying: vec![] }).unwrap();
    resolve(&mut g);
    cite!(["613.4c"]; assert_eq!((g.power(sprite), g.has(sprite, "Flying")), (Some(2), true)));
    let card = g.put(0, 2, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(mount)]] }).unwrap();
    resolve(&mut g);
    cite!(["603.7c"]; assert!(!g.battlefield.contains(&sprite)));
}

#[test]
fn r603_7c_phantasmal_mount_is_sacrificed_when_the_creature_leaves() {
    let sprite = CardDef::new("Sprite", "{U}", "Creature — Faerie", "", Some((1, 1))).expect("sprite");
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target permanent.", None).expect("unmake");
    let mut g = start(vec![oracle("Phantasmal Mount"), sprite, unmake], 1);
    let mount = g.put(0, 0, Zone::Battlefield);
    let sprite = g.put(0, 1, Zone::Battlefield);
    main_phase(&mut g);
    g.act(0, Move::Activate { source: mount, ability: 1, targets: vec![vec![Target::Object(sprite)]], paying: vec![] }).unwrap();
    resolve(&mut g);
    let card = g.put(0, 2, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(sprite)]] }).unwrap();
    resolve(&mut g);
    cite!(["603.7c"]; assert!(!g.battlefield.contains(&mount)));
}

#[test]
fn r603_7b_lyra_draws_two_for_each_combat_damage_this_turn() {
    let mut g = start(vec![oracle("Lyra, Tolarian Archangel")], 0);
    let lyra = g.put(0, 0, Zone::Battlefield);
    main_phase(&mut g);
    g.players[0].pool = mana_pool("UUUUU");
    g.act(0, paid("UUUUU", Move::Activate { source: lyra, ability: 2, targets: vec![], paying: vec![] })).unwrap();
    resolve(&mut g);
    let hand = g.players[0].hand.len();
    while !matches!(g.decision, Some(Decision::Attackers { .. })) { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::Attack(vec![(lyra, Target::Player(1))])).unwrap();
    while g.part != Part::PostcombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["510.2", "603.7b"]; assert_eq!((g.players[1].life, g.players[0].hand.len()), (17, hand + 2)));
}
