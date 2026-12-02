//! "Gains protection from colorless or from the color of your choice", "… from artifacts or
//! from the color of your choice": one choice among the qualities, made by the effect's
//! controller as it resolves (608.2d; Jeweled Spirit ruling: "You choose the color (or
//! artifacts) on resolution"), and kept by the effect (608.2h). Every card is read from its
//! Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::binding::{Besides, Value};
use game::select::Ctx;
use game::state::{Answer, Choice, Decision};
use game::{Game, Move, Target, Zone};
use ir::Color;

const GIVER: usize = 0;
const BARRIER: usize = 1;
const BEARS: usize = 2;
const ORNITHOPTER: usize = 3;
const RESHAPER: usize = 4;
const SHOCK: usize = 5;
const CANONIST: usize = 6;
const PLAINS: usize = 7;
const SPIRIT: usize = 8;
const INTERVENTION: usize = 9;

/// Giver of Runes, Razor Barrier, Grizzly Bears (green), Ornithopter (a colorless artifact),
/// Matter Reshaper (a colorless Eldrazi, no artifact), Shock (red) and Ethersworn Canonist (a
/// white artifact creature), Plains, Jeweled Spirit ("Sacrifice two lands: This creature gains
/// protection from artifacts or from the color of your choice until end of turn.") and Angelic
/// Intervention ("… gains protection from colorless or from the color of your choice until end
/// of turn. If it's a creature, put a +1/+1 counter on it.").
fn setup() -> Game {
    let defs: Vec<_> = ["Giver of Runes", "Razor Barrier", "Grizzly Bears", "Ornithopter", "Matter Reshaper", "Shock", "Ethersworn Canonist", "Plains", "Jeweled Spirit", "Angelic Intervention"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, 7, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn resolve(g: &mut Game) { for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); } }
fn target(g: &Game, source: game::ObjId, of: game::ObjId) -> bool {
    g.can_target(&Ctx::new(g.controller(source), source), Target::Object(of))
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Giver of Runes", "Razor Barrier", "Apostle's Blessing", "Angelic Intervention", "Jeweled Spirit"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r608_2d_colorless_or_a_color_is_one_choice_made_as_it_resolves() {
    let mut g = setup();
    let giver = g.put(0, GIVER, Zone::Battlefield);
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let (thopter, reshaper) = (g.put(1, ORNITHOPTER, Zone::Battlefield), g.put(1, RESHAPER, Zone::Battlefield));
    g.act(0, Move::Activate { source: giver, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }).unwrap();
    resolve(&mut g);
    let options = [Value::Besides(Besides::Colorless), Value::Color(Color::White), Value::Color(Color::Blue),
        Value::Color(Color::Black), Value::Color(Color::Red), Value::Color(Color::Green)];
    cite!(["608.2d"]; assert_eq!(g.decision, Some(Decision::Choose { player: 0, choice: Choice::Quality(Besides::Colorless) })));
    cite!(["608.2d"]; assert_eq!(game::binding::options(game::binding::Domain::quality(Besides::Colorless)), options));
    cite!(["608.2d"]; refused("choose colorless or one of the five colors (105.2c, 105.4)"): g.act(0, Move::Choose(Answer::Value(Value::Besides(Besides::Artifacts)))));
    g.act(0, Move::Choose(Answer::Value(Value::Besides(Besides::Colorless)))).unwrap();
    assert!(g.resolving().is_none());
    // the colorless sources: an artifact and an Eldrazi; not a colored one
    cite!(["702.16b", "105.2c"]; assert!(!target(&g, thopter, bears) && !target(&g, reshaper, bears)));
    cite!(["702.16f"]; assert!(g.cant_block(thopter, bears, &[thopter]) && g.cant_block(reshaper, bears, &[reshaper])));
    let shock = g.put(1, SHOCK, Zone::Battlefield);
    cite!(["702.16b"]; assert!(target(&g, shock, bears)));
}

#[test]
fn r702_16a_a_color_chosen_instead_protects_from_that_color_only() {
    let mut g = setup();
    let giver = g.put(0, GIVER, Zone::Battlefield);
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let thopter = g.put(1, ORNITHOPTER, Zone::Battlefield);
    g.act(0, Move::Activate { source: giver, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }).unwrap();
    resolve(&mut g);
    g.act(0, Move::Choose(Answer::Value(Value::Color(Color::Red)))).unwrap();
    g.players[1].pool = mana_pool("R");
    g.priority = 1;
    let shock = g.put(1, SHOCK, Zone::Hand);
    cite!(["702.16b"]; refused("an illegal target, Grizzly Bears: it has protection from that (702.16b)"):
        g.act(1, paid("R", Move::Cast { card: shock, targets: vec![vec![Target::Object(bears)]] })));
    cite!(["702.16b"]; assert!(target(&g, thopter, bears), "not from colorless"));
}

#[test]
fn r702_16a_artifacts_is_a_card_type_whatever_its_colors() {
    // Razor Barrier: "Target permanent you control gains protection from artifacts or from the
    // color of your choice until end of turn."
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let (canonist, reshaper) = (g.put(1, CANONIST, Zone::Battlefield), g.put(1, RESHAPER, Zone::Battlefield));
    g.players[0].pool = mana_pool("WW");
    let barrier = g.put(0, BARRIER, Zone::Hand);
    g.act(0, paid("WW", Move::Cast { card: barrier, targets: vec![vec![Target::Object(bears)]] })).unwrap();
    resolve(&mut g);
    cite!(["608.2d"]; assert_eq!(g.decision, Some(Decision::Choose { player: 0, choice: Choice::Quality(Besides::Artifacts) })));
    g.act(0, Move::Choose(Answer::Value(Value::Besides(Besides::Artifacts)))).unwrap();
    cite!(["702.16a", "702.16b"]; assert!(!target(&g, canonist, bears), "a white artifact"));
    cite!(["702.16b"]; assert!(target(&g, reshaper, bears), "colorless, but no artifact"));
    g.damage(canonist, Target::Object(bears), 2);
    cite!(["702.16e"]; assert_eq!(g.obj(bears).damage, 0));
    // until end of turn (514.2)
    while g.turn == 1 { g.act(g.priority, Move::Pass).unwrap_or_else(|_| { let _ = g.act(g.priority, Move::Attack(vec![])); }); }
    cite!(["514.2"]; assert!(target(&g, canonist, bears)));
}

#[test]
fn r608_2d_a_creature_that_gives_itself_the_choice() {
    let mut g = setup();
    let spirit = g.put(0, SPIRIT, Zone::Battlefield);
    let lands = [g.put(0, PLAINS, Zone::Battlefield), g.put(0, PLAINS, Zone::Battlefield)];
    let thopter = g.put(1, ORNITHOPTER, Zone::Battlefield);
    g.act(0, Move::Activate { source: spirit, ability: 1, targets: vec![], paying: vec![lands.to_vec()] }).unwrap();
    loop {
        match g.decision.clone() {
            // the sacrificed lands' order in the graveyard (404.3)
            Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) => g.act(player, Move::Choose(Answer::Objects(cards))).unwrap(),
            Some(Decision::Choose { .. }) => break,
            _ => g.act(g.priority, Move::Pass).unwrap(),
        }
    }
    cite!(["608.2d"]; assert_eq!(g.decision, Some(Decision::Choose { player: 0, choice: Choice::Quality(Besides::Artifacts) })));
    g.act(0, Move::Choose(Answer::Value(Value::Besides(Besides::Artifacts)))).unwrap();
    cite!(["702.16b"]; assert!(!target(&g, thopter, spirit)));
    cite!(["702.16f"]; assert!(g.cant_block(thopter, spirit, &[thopter])));
}

#[test]
fn r608_2c_the_choice_then_the_counter() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let reshaper = g.put(1, RESHAPER, Zone::Battlefield);
    g.players[0].pool = mana_pool("WW");
    let spell = g.put(0, INTERVENTION, Zone::Hand);
    g.act(0, paid("WW", Move::Cast { card: spell, targets: vec![vec![Target::Object(bears)]] })).unwrap();
    resolve(&mut g);
    g.act(0, Move::Choose(Answer::Value(Value::Besides(Besides::Colorless)))).unwrap();
    assert!(g.resolving().is_none());
    cite!(["702.16b"]; assert!(!target(&g, reshaper, bears)));
    cite!(["608.2c"]; assert_eq!((g.power(bears), g.toughness(bears)), (Some(3), Some(3))));
}
