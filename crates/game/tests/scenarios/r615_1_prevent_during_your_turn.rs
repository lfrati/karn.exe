//! "During your turn, prevent all damage that would be dealt to you." (Personal Sanctuary): a
//! static prevention (615.1) that applies only while its condition holds (611.3a).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, Target, Zone};
use ir::Part;

fn shock(g: &mut Game, by: usize, card: game::ObjId) {
    g.players[by].pool = mana_pool("R");
    g.act(by, paid("R", Move::Cast { card, targets: vec![vec![Target::Player(0)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r615_1_personal_sanctuary_prevents_damage_to_you_only_during_your_turn() {
    let shock_def = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let mut g = Game::new(vec![oracle("Personal Sanctuary"), shock_def], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g.put(0, 0, Zone::Battlefield);
    let mine = g.put(0, 1, Zone::Hand);
    shock(&mut g, 0, mine);
    cite!(["615.1", "611.3a"]; case: "your turn"; assert_eq!(g.players[0].life, 20));
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
    assert_eq!(g.active, 1);
    let theirs = g.put(1, 1, Zone::Hand);
    shock(&mut g, 1, theirs);
    cite!(["611.3a"]; case: "an opponent's turn"; assert_eq!(g.players[0].life, 18));
}

/// The creature on its controller's battlefield, Shocked in its controller's turn and then in
/// the opponent's: the damage marked on it after each.
fn shocked_in_each_turn(name: &str) -> (i32, i32) {
    let shock_def = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let mut g = Game::new(vec![oracle(name), shock_def], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let naga = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("R");
    g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(naga)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    let mine = g.obj(naga).damage;
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
    let card = g.put(1, 1, Zone::Hand);
    g.players[1].pool = mana_pool("R");
    g.act(1, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(naga)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    (mine, g.obj(naga).damage)
}

#[test]
fn r615_1_guardian_naga_and_frodo_are_dealt_no_damage_during_your_turn() {
    cite!(["615.1", "611.3a"]; case: "Guardian Naga"; assert_eq!(shocked_in_each_turn("Guardian Naga // Banishing Coils"), (0, 2)));
    cite!(["615.1", "611.3a"]; case: "Frodo, Determined Hero"; assert_eq!(shocked_in_each_turn("Frodo, Determined Hero"), (0, 2)));
}

/// Sanwell, a 3/1, and Shock at it in the declare attackers step, with an artifact creature of
/// its controller's attacking: whether Sanwell is still on the battlefield.
fn sanwell_survives_with_an_artifact_attacking() -> bool {
    let shock_def = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let construct = CardDef::new("Construct", "{0}", "Artifact Creature — Construct", "", Some((1, 1))).expect("construct");
    let mut g = Game::new(vec![oracle("Sanwell, Avenger Ace"), shock_def, construct], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let sanwell = g.put(0, 0, Zone::Battlefield);
    let attacker = g.put(0, 2, Zone::Battlefield);
    while !matches!(&g.decision, Some(game::state::Decision::Attackers { .. })) { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::Attack(vec![(attacker, Target::Player(1))])).unwrap();
    let card = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("R");
    g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(sanwell)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    g.battlefield.contains(&sanwell)
}

#[test]
fn r615_1_sanwell_is_dealt_no_damage_while_an_artifact_creature_you_control_attacks() {
    cite!(["615.1", "611.3a"]; case: "an artifact creature attacking"; assert!(sanwell_survives_with_an_artifact_attacking()));
    // in the main phase, with nothing attacking, Shock kills it
    let shock_def = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let mut g = Game::new(vec![oracle("Sanwell, Avenger Ace"), shock_def], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let sanwell = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("R");
    g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(sanwell)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["611.3a", "704.5g"]; case: "nothing attacking"; assert!(!g.battlefield.contains(&sanwell)));
}
