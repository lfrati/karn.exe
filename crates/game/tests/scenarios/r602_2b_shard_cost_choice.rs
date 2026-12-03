//! The Shards: "{3}, {T} or {R}, {T}: …", one activated ability with a choice of two costs.
//!
//! 601.2b (via 602.2b): the player announces which of the alternative costs they will pay.
//! Crystal Shard's ruling: "You can pay either of the two costs (but not both at the same
//! time) to activate the ability." Both costs tap the Shard, so it is activated once until it
//! untaps (602.5a, 107.5).
use crate::support::{cite, paid};
use game::state::Decision;
use game::{CardDef, Game, Move, Target, Zone};
use ir::Part;

fn game(names: &[&str]) -> Game {
    let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
    let catalog = CardDef::catalog(&faces);
    let mut defs: Vec<CardDef> = names.iter().map(|n| CardDef::from_faces(&catalog[*n]).unwrap()).collect();
    defs.push(CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).unwrap());
    defs.push(CardDef::new("Wastes", "", "Basic Land", "{T}: Add {C}.", None).unwrap());
    for d in &defs { game::play::check(d).unwrap_or_else(|e| panic!("{}: {}", d.name(), e.0)); }
    let mut g = Game::new(defs, 2, 20);
    let wastes = names.len() + 1;
    for p in 0..2 { for _ in 0..8 { g.put(p, wastes, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn resolve(g: &mut Game) {
    for _ in 0..40 {
        if g.stack.is_empty() && g.decision.is_none() { return; }
        assert!(!matches!(g.decision, Some(Decision::Choose { .. })), "unexpected question {:?}", g.decision);
        g.act(g.priority, Move::Pass).unwrap();
    }
    panic!("the stack did not empty");
}
fn activate(arm: usize, mana: &str, source: game::ObjId, target: Target) -> Move {
    Move::WithCostChoice(vec![arm], Box::new(paid(mana, Move::Activate { source, ability: 0, targets: vec![vec![target]], paying: vec![] })))
}

#[test]
fn r602_2b_granite_shard_pays_either_cost_and_taps_once() {
    // Granite Shard {3}: "{3}, {T} or {R}, {T}: This artifact deals 1 damage to any target."
    for (arm, mana) in [(0, "CCC"), (1, "R")] {
        let mut g = game(&["Granite Shard"]);
        let shard = g.put(0, 0, Zone::Battlefield);
        g.players[0].pool.colors[3] = 1;
        g.players[0].pool.colorless = 3;
        cite!(["601.2b", "602.2b"]; ok: g.act(0, activate(arm, mana, shard, Target::Player(1))));
        cite!(["602.2b", "107.5"]; assert!(g.obj(shard).tapped));
        cite!(["601.2h"]; assert_eq!((g.players[0].pool.colorless, g.players[0].pool.colors[3]), if arm == 0 { (0, 1) } else { (3, 0) }));
        // tapped, it can't be activated again for the other cost
        g.players[0].pool.colors[3] = 1;
        g.players[0].pool.colorless = 3;
        let other = 1 - arm;
        cite!(["602.5a", "107.5"]; refused("can't pay {T}"): g.clone().act(0, activate(other, if other == 0 { "CCC" } else { "R" }, shard, Target::Player(1))));
        resolve(&mut g);
        cite!(["120.3a"]; assert_eq!(g.players[1].life, 19));
    }
}

#[test]
fn r601_2b_granite_shard_refuses_the_cost_not_chosen() {
    // {R} in the pool pays the {R} arm only; choosing {3} with it is refused
    let mut g = game(&["Granite Shard"]);
    let shard = g.put(0, 0, Zone::Battlefield);
    g.players[0].pool.colors[3] = 1;
    cite!(["601.2h"]; refused("the supplied mana does not pay that cost, all of it and no more"): g.clone().act(0, activate(0, "R", shard, Target::Player(1))));
    cite!(["601.2h"]; ok: g.act(0, activate(1, "R", shard, Target::Player(1))));
}

#[test]
fn r602_2b_crystal_shard_bounces_for_blue() {
    // Crystal Shard {3}: "{3}, {T} or {U}, {T}: Return target creature to its owner's hand
    // unless its controller pays {1}." Its controller has no mana, so it can't pay.
    let mut g = game(&["Crystal Shard"]);
    let shard = g.put(0, 0, Zone::Battlefield);
    let bear = g.put(1, 1, Zone::Battlefield);
    g.players[0].pool.colors[1] = 1;
    cite!(["601.2b", "602.2b"]; ok: g.act(0, activate(1, "U", shard, Target::Object(bear))));
    assert!(g.obj(shard).tapped);
    for _ in 0..40 {
        if g.stack.is_empty() && g.decision.is_none() { break; }
        match &g.decision {
            Some(Decision::Choose { player, .. }) => { let p = *player; g.act(p, Move::Choose(game::state::Answer::No)).unwrap(); }
            _ => g.act(g.priority, Move::Pass).unwrap(),
        }
    }
    cite!(["608.2c"]; assert_eq!(g.players[1].hand.iter().filter(|o| g.obj(**o).chars.name == "Bear").count(), 1));
}
