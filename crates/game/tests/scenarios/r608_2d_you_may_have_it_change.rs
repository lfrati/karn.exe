//! "You may have Ally creatures you control get +1/+0 until end of turn" (Akoum Battlesinger),
//! "you may have this artifact become a 2/2 Bird artifact creature with flying until end of
//! turn" (Glint Hawk Idol), "Then you may have it become a 0/0 Elemental creature until end of
//! turn. It's still a land." (Crawling Barrens): the controller chooses whether as the ability
//! resolves (608.2d), and the change is that of the objects named, for as long as it says
//! (611.2a).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Zone};
use game::state::{Answer, Choice, Decision};
use ir::{CardType, Part};

fn start(defs: Vec<CardDef>) -> Game {
    let n = defs.len();
    let mut defs = defs;
    defs.push(CardDef::new("Trinket", "{0}", "Artifact", "", None).expect("trinket"));
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, n, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}

/// Pass until the stack is empty or a decision is pending.
fn settle(g: &mut Game) {
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn may(g: &mut Game, yes: bool) {
    let Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) = &g.decision else { panic!("a may: {:?}", g.decision) };
    g.act(0, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap();
    settle(g);
}

fn cast(g: &mut Game, index: usize) -> ObjId {
    let card = g.put(0, index, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![] }).unwrap();
    settle(g);
    card
}

fn end_turn(g: &mut Game) {
    let turn = g.turn;
    while g.turn == turn {
        if matches!(g.decision, Some(Decision::Attackers { .. })) { g.act(g.active, Move::Attack(vec![])).unwrap(); continue; }
        g.act(g.priority, Move::Pass).unwrap();
    }
}

fn ally() -> CardDef { CardDef::new("Squire", "{0}", "Creature — Human Ally", "", Some((1, 1))).expect("ally") }
fn bear() -> CardDef { CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear") }

#[test]
fn r608_2d_akoum_battlesinger_has_allies_get_plus_one() {
    let mut g = start(vec![oracle("Akoum Battlesinger"), ally(), bear()]);
    let singer = g.put(0, 0, Zone::Battlefield);
    let bear = g.put(0, 2, Zone::Battlefield);
    cast(&mut g, 1);
    may(&mut g, true);
    let squire = g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == "Squire").expect("the Squire");
    cite!(["608.2d", "613.4c"]; assert_eq!((g.power(singer), g.power(squire)), (Some(2), Some(2))));
    cite!(["608.2d"]; case: "not an Ally"; assert_eq!(g.power(bear), Some(2)));
    end_turn(&mut g);
    cite!(["611.2a", "514.2"]; assert_eq!((g.power(singer), g.power(squire)), (Some(1), Some(1))));
}

#[test]
fn r608_2d_akoum_battlesinger_declined_changes_nothing() {
    let mut g = start(vec![oracle("Akoum Battlesinger"), ally()]);
    let singer = g.put(0, 0, Zone::Battlefield);
    cast(&mut g, 1);
    may(&mut g, false);
    cite!(["608.2d"]; assert_eq!(g.power(singer), Some(1)));
}

#[test]
fn r608_2d_glint_hawk_idol_becomes_a_bird_until_end_of_turn() {
    let mut g = start(vec![oracle("Glint Hawk Idol")]);
    let idol = g.put(0, 0, Zone::Battlefield);
    cast(&mut g, 1);
    may(&mut g, true);
    cite!(["608.2d", "613.1d"]; assert!(g.is_a(idol, CardType::Creature) && g.is_a(idol, CardType::Artifact)));
    cite!(["613.1f", "613.4b"]; assert_eq!((g.power(idol), g.has(idol, "Flying")), (Some(2), true)));
    assert!(g.seen(idol, None).subtypes.iter().any(|s| s.name() == "Bird"));
    end_turn(&mut g);
    cite!(["611.2a"]; assert!(!g.is_a(idol, CardType::Creature) && g.power(idol).is_none()));
}

#[test]
fn r608_2d_glint_hawk_idol_declined_stays_an_artifact() {
    let mut g = start(vec![oracle("Glint Hawk Idol")]);
    let idol = g.put(0, 0, Zone::Battlefield);
    cast(&mut g, 1);
    may(&mut g, false);
    cite!(["608.2d"]; assert!(!g.is_a(idol, CardType::Creature)));
}

#[test]
fn r205_1b_crawling_barrens_grows_and_may_become_a_creature_land() {
    let mut g = start(vec![oracle("Crawling Barrens")]);
    let barrens = g.put(0, 0, Zone::Battlefield);
    g.players[0].pool = mana_pool("CCCC");
    g.act(0, paid("CCCC", Move::Activate { source: barrens, ability: 1, targets: vec![], paying: vec![] })).unwrap();
    settle(&mut g);
    may(&mut g, true);
    cite!(["613.4c", "205.1b"]; assert!(g.is_a(barrens, CardType::Creature) && g.is_a(barrens, CardType::Land) && g.power(barrens) == Some(2)));
    assert!(g.seen(barrens, None).subtypes.iter().any(|s| s.name() == "Elemental"));
    end_turn(&mut g);
    cite!(["611.2a"]; assert!(!g.is_a(barrens, CardType::Creature) && g.is_a(barrens, CardType::Land)));
    cite!(["122.1a"]; assert_eq!(g.obj(barrens).counters.get("+1/+1").copied(), Some(2)));
}

#[test]
fn r608_2d_crawling_barrens_declined_keeps_its_counters_on_a_land() {
    let mut g = start(vec![oracle("Crawling Barrens")]);
    let barrens = g.put(0, 0, Zone::Battlefield);
    g.players[0].pool = mana_pool("CCCC");
    g.act(0, paid("CCCC", Move::Activate { source: barrens, ability: 1, targets: vec![], paying: vec![] })).unwrap();
    settle(&mut g);
    may(&mut g, false);
    cite!(["608.2d"]; assert!(!g.is_a(barrens, CardType::Creature)));
    cite!(["122.1a"]; assert_eq!(g.obj(barrens).counters.get("+1/+1").copied(), Some(2)));
}

/// Pass until a decision other than priority is asked.
fn until_asked(g: &mut Game) {
    while g.decision.is_none() { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r601_2c_battle_rattle_shaman_targets_as_it_triggers_and_may_decline() {
    for yes in [true, false] {
        let mut g = start(vec![oracle("Battle-Rattle Shaman"), bear()]);
        g.put(0, 0, Zone::Battlefield);
        let bear = g.put(0, 1, Zone::Battlefield);
        until_asked(&mut g);
        let Some(Decision::Targets { .. }) = &g.decision else { panic!("targets as it is put on the stack: {:?}", g.decision) };
        g.act(0, Move::ChooseTargets(vec![vec![game::Target::Object(bear)]])).unwrap();
        settle(&mut g);
        may(&mut g, yes);
        cite!(["601.2c", "608.2d"]; case: if yes { "yes" } else { "no" }; assert_eq!(g.power(bear), Some(if yes { 4 } else { 2 })));
    }
}

#[test]
fn r608_2d_shadow_puppeteers_makes_the_attacking_flier_a_dragon() {
    let bird = CardDef::new("Bird", "{0}", "Creature — Bird", "Flying", Some((1, 1))).expect("bird");
    let mut g = start(vec![oracle("Shadow Puppeteers"), bird, bear()]);
    let puppeteers = g.put(0, 0, Zone::Battlefield);
    let bird = g.put(0, 1, Zone::Battlefield);
    let bear = g.put(0, 2, Zone::Battlefield);
    // to player 0's next turn, the creatures controlled since it began (302.6)
    end_turn(&mut g);
    end_turn(&mut g);
    until_asked(&mut g);
    g.act(0, Move::Attack(vec![(bird, game::Target::Player(1)), (bear, game::Target::Player(1))])).unwrap();
    settle(&mut g);
    may(&mut g, true);
    let seen = g.seen(bird, None);
    cite!(["613.4b"]; assert_eq!((g.power(bird), g.toughness(bird)), (Some(4), Some(4))));
    cite!(["105.3", "205.1b"]; assert!(seen.colors.contains(&ir::Color::Red) && seen.subtypes.iter().any(|s| s.name() == "Dragon") && seen.subtypes.iter().any(|s| s.name() == "Bird")));
    cite!(["603.2"]; case: "not the creature without flying, nor the Puppeteers"; assert_eq!((g.power(bear), g.power(puppeteers)), (Some(2), Some(4))));
}
