//! "Discard a card: Switch this creature's power and toughness until end of turn"
//! (Aquamoeba), "Switch target creature's power and toughness until end of turn" (About Face):
//! applied in layer 7d, after every effect that sets or changes them and every counter
//! (613.4d), to the objects named as the effect began (611.2c).
use crate::support::{cite, oracle};
use game::{CardDef, Game, Move, Target, Zone};
use ir::Part;

fn start(defs: Vec<CardDef>) -> Game {
    let n = defs.len();
    let mut defs = defs;
    defs.push(CardDef::new("Trinket", "{0}", "Artifact", "", None).expect("trinket"));
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, n, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}

fn settle(g: &mut Game) {
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn end_turn(g: &mut Game) {
    let turn = g.turn;
    while g.turn == turn {
        if matches!(g.decision, Some(game::state::Decision::Attackers { .. })) { g.act(g.active, Move::Attack(vec![])).unwrap(); continue; }
        g.act(g.priority, Move::Pass).unwrap();
    }
}

fn pt(g: &Game, o: game::ObjId) -> (Option<i32>, Option<i32>) { (g.power(o), g.toughness(o)) }

#[test]
fn r613_4d_aquamoeba_switches_until_end_of_turn() {
    let mut g = start(vec![oracle("Aquamoeba")]);
    let moeba = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Activate { source: moeba, ability: 0, targets: vec![], paying: vec![vec![card]] }).unwrap();
    settle(&mut g);
    cite!(["613.4d"]; assert_eq!(pt(&g, moeba), (Some(3), Some(1))));
    end_turn(&mut g);
    cite!(["611.2a", "514.2"]; assert_eq!(pt(&g, moeba), (Some(1), Some(3))));
}

#[test]
fn r613_4d_switching_twice_switches_back() {
    let mut g = start(vec![oracle("Aquamoeba")]);
    let moeba = g.put(0, 0, Zone::Battlefield);
    for _ in 0..2 {
        let card = g.put(0, 1, Zone::Hand);
        g.act(0, Move::Activate { source: moeba, ability: 0, targets: vec![], paying: vec![vec![card]] }).unwrap();
        settle(&mut g);
    }
    cite!(["613.4d"]; assert_eq!(pt(&g, moeba), (Some(1), Some(3))));
}

#[test]
fn r613_4d_a_switch_applies_after_a_later_pump_and_counters() {
    let growth = CardDef::new("Growth", "{0}", "Instant", "Target creature gets +3/+0 until end of turn.", None).expect("growth");
    let face = oracle("About Face");
    let bear = CardDef::new("Wall", "{0}", "Creature — Wall", "", Some((1, 3))).expect("wall");
    let mut g = start(vec![face, growth, bear]);
    let bear = g.put(0, 2, Zone::Battlefield);
    g.put_counters(bear, "+1/+1", 1);
    g.players[0].pool = crate::support::mana_pool("R");
    let card = g.put(0, 0, Zone::Hand);
    g.act(0, crate::support::paid("R", Move::Cast { card, targets: vec![vec![Target::Object(bear)]] })).unwrap();
    settle(&mut g);
    // a 1/3 with a +1/+1 counter is 2/4, switched (613.4d)
    cite!(["613.4d", "122.1a"]; assert_eq!(pt(&g, bear), (Some(4), Some(2))));
    // a +3/+0 after the switch still applies before it: 5/4 switched is 4/5
    let card = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(bear)]] }).unwrap();
    settle(&mut g);
    cite!(["613.4c", "613.4d"]; assert_eq!(pt(&g, bear), (Some(4), Some(5))));
    end_turn(&mut g);
    cite!(["611.2a"]; assert_eq!(pt(&g, bear), (Some(2), Some(4))));
}

#[test]
fn r611_2c_mannichi_switches_each_creature_there_as_it_resolves() {
    let wall = CardDef::new("Wall", "{0}", "Creature — Wall", "", Some((0, 4))).expect("wall");
    let mut g = start(vec![oracle("Mannichi, the Fevered Dream"), wall]);
    let mannichi = g.put(0, 0, Zone::Battlefield);
    let wall = g.put(1, 1, Zone::Battlefield);
    g.players[0].pool = crate::support::mana_pool("CR");
    g.act(0, crate::support::paid("CR", Move::Activate { source: mannichi, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    settle(&mut g);
    cite!(["613.4d"]; assert_eq!((pt(&g, mannichi), pt(&g, wall)), ((Some(2), Some(1)), (Some(4), Some(0)))));
    // a creature that arrives later is not switched (611.2c)
    let late = g.put(1, 1, Zone::Battlefield);
    cite!(["611.2c"]; assert_eq!(pt(&g, late), (Some(0), Some(4))));
}
