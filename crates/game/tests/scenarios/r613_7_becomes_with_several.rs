//! "becomes a 3/3 creature with vigilance and all creature types", "becomes a Kithkin Spirit
//! Warrior Avatar with base power and toughness 8/8, flying, and first strike": each thing listed
//! after "with" is the change of its own layer (205.3m and 613.1d in layer 4, 613.1f in layer
//! 6, 613.4b in layer 7b), all with one timestamp (613.7).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::{Ability, CardType, Part};

fn main_phase(g: &mut Game) {
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

/// The index of the `n`th activated ability of the object.
fn activated(g: &Game, o: ObjId, n: usize) -> usize {
    g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).nth(n).unwrap().0
}

fn activate(g: &mut Game, o: ObjId, n: usize, units: &str) {
    let ability = activated(g, o, n);
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Activate { source: o, ability, targets: vec![], paying: vec![] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r205_3m_soulstone_sanctuary_becomes_a_vigilant_3_3_of_every_creature_type() {
    let mut g = Game::new(vec![oracle("Soulstone Sanctuary")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    main_phase(&mut g);
    let land = g.put(0, 0, Zone::Battlefield);
    activate(&mut g, land, 1, "CCCC");
    cite!(["205.1b", "613.1d"]; assert!(g.is_a(land, CardType::Creature) && g.is_a(land, CardType::Land)));
    cite!(["613.4b"]; assert_eq!((g.power(land), g.toughness(land)), (Some(3), Some(3))));
    cite!(["613.1f"]; assert!(g.has(land, "Vigilance")));
    let seen = g.seen(land, None);
    cite!(["205.3m"]; assert!(seen.subtypes.iter().any(|s| s.name() == "Goblin") && seen.subtypes.iter().any(|s| s.name() == "Elf")));
}

#[test]
fn r613_4b_figure_of_destiny_becomes_an_8_8_avatar_with_flying_and_first_strike() {
    let mut g = Game::new(vec![oracle("Figure of Destiny")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    main_phase(&mut g);
    let figure = g.put(0, 0, Zone::Battlefield);
    activate(&mut g, figure, 0, "R");
    activate(&mut g, figure, 1, "RRR");
    cite!(["613.4b"]; assert_eq!((g.power(figure), g.toughness(figure)), (Some(4), Some(4))));
    cite!(["613.1f"]; assert!(!g.has(figure, "Flying")));
    activate(&mut g, figure, 2, "RRRRRR");
    cite!(["613.4b"]; assert_eq!((g.power(figure), g.toughness(figure)), (Some(8), Some(8))));
    cite!(["613.1f"]; assert!(g.has(figure, "Flying") && g.has(figure, "First strike")));
    let seen = g.seen(figure, None);
    let names: Vec<_> = seen.subtypes.iter().map(|s| s.name()).collect();
    cite!(["205.1a"]; assert!(["Kithkin", "Spirit", "Warrior", "Avatar"].iter().all(|n| names.contains(n)), "{names:?}"));
    cite!(["205.1a"]; assert!(g.is_a(figure, CardType::Creature)));
}

fn subtypes(g: &Game, o: ObjId) -> Vec<String> {
    g.seen(o, None).subtypes.iter().map(|s| s.name().to_string()).collect()
}

#[test]
fn r205_1a_bogardan_dragonheart_becomes_a_4_4_dragon_with_flying_and_haste_until_end_of_turn() {
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Bogardan Dragonheart"), bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    main_phase(&mut g);
    let heart = g.put(0, 0, Zone::Battlefield);
    let fodder = g.put(0, 1, Zone::Battlefield);
    let ability = activated(&g, heart, 0);
    g.act(0, Move::Activate { source: heart, ability, targets: vec![], paying: vec![vec![fodder]] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["613.4b"]; assert_eq!((g.power(heart), g.toughness(heart)), (Some(4), Some(4))));
    cite!(["613.1f"]; assert!(g.has(heart, "Flying") && g.has(heart, "Haste")));
    // a new creature type replaces the old ones (205.1a)
    cite!(["205.1a"]; assert_eq!(subtypes(&g, heart), vec!["Dragon".to_string()]));
    let turn = g.turn;
    while g.turn == turn {
        let pending_attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if pending_attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
    cite!(["514.2"]; assert_eq!((g.power(heart), g.has(heart, "Flying")), (Some(2), false)));
    cite!(["514.2"]; assert_eq!(subtypes(&g, heart), vec!["Human".to_string(), "Shaman".to_string()]));
}

#[test]
fn r702_16_figure_of_fable_becomes_a_7_8_avatar_with_protection_from_each_opponent() {
    let shock = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let mut g = Game::new(vec![oracle("Figure of Fable"), shock], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    main_phase(&mut g);
    let figure = g.put(0, 0, Zone::Battlefield);
    activate(&mut g, figure, 0, "G");
    activate(&mut g, figure, 1, "GGG");
    activate(&mut g, figure, 2, "GGGGGG");
    cite!(["613.4b"]; assert_eq!((g.power(figure), g.toughness(figure)), (Some(7), Some(8))));
    cite!(["205.1a"]; assert!(subtypes(&g, figure).contains(&"Avatar".to_string())));
    // the opponent's spell can't target it (702.16b); its controller's can
    let theirs = g.put(1, 1, Zone::Hand);
    let mine = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("R");
    g.players[1].pool = mana_pool("R");
    let mut own = g.clone();
    own.act(0, paid("R", Move::Cast { card: mine, targets: vec![vec![Target::Object(figure)]] })).unwrap();
    g.act(0, Move::Pass).unwrap();
    assert_eq!(g.priority, 1);
    cite!(["702.16b"]; refused("an illegal target, Figure of Fable: it has protection from that"): g.act(1, paid("R", Move::Cast { card: theirs, targets: vec![vec![Target::Object(figure)]] })));
}

#[test]
fn r613_1f_goddric_is_a_4_4_flying_dragon_with_an_ability_after_two_nonland_permanents_entered() {
    let trinket = CardDef::new("Trinket", "{0}", "Artifact", "", None).expect("trinket");
    let mut g = Game::new(vec![oracle("Goddric, Cloaked Reveler"), trinket], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    main_phase(&mut g);
    let goddric = g.put(0, 0, Zone::Battlefield);
    cite!(["611.3a"]; assert_eq!((g.power(goddric), g.has(goddric, "Flying")), (Some(3), false)));
    for _ in 0..2 {
        let card = g.put(0, 1, Zone::Hand);
        g.act(0, Move::Cast { card, targets: vec![] }).unwrap();
        while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    }
    cite!(["613.4b"]; assert_eq!((g.power(goddric), g.toughness(goddric)), (Some(4), Some(4))));
    cite!(["613.1f"]; assert!(g.has(goddric, "Flying") && g.has(goddric, "Haste")));
    cite!(["205.1a"]; assert_eq!(subtypes(&g, goddric), vec!["Dragon".to_string()]));
    // the quoted ability it has: "{R}: Dragons you control get +1/+0 until end of turn."
    activate(&mut g, goddric, 0, "R");
    cite!(["613.1f", "613.4c"]; assert_eq!((g.power(goddric), g.toughness(goddric)), (Some(5), Some(4))));
}
