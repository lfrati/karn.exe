//! "This creature gets +1/+1 and becomes the color of your choice until end of turn" (Wild
//! Mongrel), "Target spell or permanent becomes the color of your choice until end of turn"
//! (Blind Seer): the color is chosen as the ability resolves (608.2d), one of the five colors
//! (105.1), and replaces the object's colors for as long as the effect lasts (105.3, 613.1e).
use crate::support::{cite, mana_pool, oracle, paid};
use game::binding::Value;
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Decision};
use ir::{Color, Part};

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

fn choose(g: &mut Game, color: Color) {
    assert!(matches!(g.decision, Some(Decision::Choose { player: 0, .. })), "a choice: {:?}", g.decision);
    g.act(0, Move::Choose(Answer::Value(Value::Color(color)))).unwrap();
    settle(g);
}

fn colors(g: &Game, o: ObjId) -> Vec<Color> { g.seen(o, None).colors }

fn end_turn(g: &mut Game) {
    let turn = g.turn;
    while g.turn == turn {
        if matches!(g.decision, Some(Decision::Attackers { .. })) { g.act(g.active, Move::Attack(vec![])).unwrap(); continue; }
        g.act(g.priority, Move::Pass).unwrap();
    }
}

#[test]
fn r105_3_wild_mongrel_gets_bigger_and_becomes_the_chosen_color() {
    let mut g = start(vec![oracle("Wild Mongrel")]);
    let mongrel = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Activate { source: mongrel, ability: 0, targets: vec![], paying: vec![vec![card]] }).unwrap();
    settle(&mut g);
    choose(&mut g, Color::Blue);
    cite!(["105.3", "613.1e"]; assert_eq!(colors(&g, mongrel), vec![Color::Blue]));
    cite!(["613.4c"]; assert_eq!(g.power(mongrel), Some(3)));
    end_turn(&mut g);
    cite!(["611.2a"]; assert_eq!((colors(&g, mongrel), g.power(mongrel)), (vec![Color::Green], Some(2))));
}

#[test]
fn r608_2d_two_activations_each_choose_and_the_later_wins() {
    let mut g = start(vec![oracle("Wild Mongrel")]);
    let mongrel = g.put(0, 0, Zone::Battlefield);
    for color in [Color::Red, Color::White] {
        let card = g.put(0, 1, Zone::Hand);
        g.act(0, Move::Activate { source: mongrel, ability: 0, targets: vec![], paying: vec![vec![card]] }).unwrap();
        settle(&mut g);
        choose(&mut g, color);
    }
    cite!(["613.7"]; assert_eq!(colors(&g, mongrel), vec![Color::White]));
    cite!(["613.4c"]; assert_eq!(g.power(mongrel), Some(4)));
}

#[test]
fn r105_3_spiritmonger_becomes_the_chosen_color() {
    let mut g = start(vec![oracle("Spiritmonger")]);
    let monger = g.put(0, 0, Zone::Battlefield);
    g.players[0].pool = mana_pool("G");
    g.act(0, paid("G", Move::Activate { source: monger, ability: 2, targets: vec![], paying: vec![] })).unwrap();
    settle(&mut g);
    choose(&mut g, Color::Black);
    cite!(["105.3"]; assert_eq!(colors(&g, monger), vec![Color::Black]));
}

#[test]
fn r105_3_blind_seer_makes_target_permanent_the_chosen_color() {
    let bear = CardDef::new("Bear", "{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = start(vec![oracle("Blind Seer"), bear]);
    let seer = g.put(0, 0, Zone::Battlefield);
    let bear = g.put(1, 1, Zone::Battlefield);
    g.players[0].pool = mana_pool("CU");
    g.act(0, paid("CU", Move::Activate { source: seer, ability: 0, targets: vec![vec![Target::Object(bear)]], paying: vec![] })).unwrap();
    settle(&mut g);
    choose(&mut g, Color::Red);
    cite!(["105.3", "613.1e"]; assert_eq!(colors(&g, bear), vec![Color::Red]));
    end_turn(&mut g);
    cite!(["611.2a"]; assert_eq!(colors(&g, bear), vec![Color::Green]));
}

#[test]
fn r400_7a_blind_seer_on_a_creature_spell_keeps_the_color_on_the_permanent() {
    let bear = CardDef::new("Bear", "{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = start(vec![oracle("Blind Seer"), bear]);
    let seer = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("GCU");
    g.act(0, paid("G", Move::Cast { card, targets: vec![] })).unwrap();
    let spell = *g.stack.last().expect("the Bear on the stack");
    g.act(0, paid("CU", Move::Activate { source: seer, ability: 0, targets: vec![vec![Target::Object(spell)]], paying: vec![] })).unwrap();
    g.act(g.priority, Move::Pass).unwrap();
    g.act(g.priority, Move::Pass).unwrap();
    choose(&mut g, Color::White);
    let bear = g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == "Bear").expect("the Bear resolved");
    cite!(["400.7a", "112.4"]; assert_eq!(colors(&g, bear), vec![Color::White]));
    end_turn(&mut g);
    cite!(["611.2a"]; assert_eq!(colors(&g, bear), vec![Color::Green]));
}
