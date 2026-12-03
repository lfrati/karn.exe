//! "Create a 1/1 green Splinter creature token. It has flying and \"Cumulative upkeep {G}.\""
//! (Splintering Wind), "… creates a 5/1 red Elemental creature token named Lightning Rager. It
//! has trample, haste, and \"…\"" (Rite of the Raging Storm): the effect that creates the token
//! defines what it has (111.3), as "with" does. And "on it", "with it" in a characteristic-
//! defining ability is the object that has it (Tidewalker, Unlicensed Hearse).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::Part;

fn resolve(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn library(g: &mut Game, card: usize) {
    for p in 0..g.players.len() { for _ in 0..5 { g.put(p, card, Zone::Library); } }
}

fn tokens(g: &Game, p: usize) -> Vec<ObjId> {
    g.battlefield.iter().copied().filter(|o| g.obj(*o).card.is_none() && g.controller(*o) == p).collect()
}

#[test]
fn r111_3_splintering_wind_makes_a_flying_splinter_that_hurts_as_it_leaves() {
    let bear = CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let ogre = CardDef::new("Ogre", "{2}{R}", "Creature — Ogre", "", Some((3, 3))).expect("ogre");
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target permanent.", None).expect("unmake");
    let mut g = Game::new(vec![oracle("Splintering Wind"), bear, ogre, unmake], 2, 20);
    library(&mut g, 1);
    let wind = g.put(0, 0, Zone::Battlefield);
    let ogre = g.put(0, 2, Zone::Battlefield);
    let bear = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g.players[0].pool = mana_pool("GRR");
    g.act(0, paid("GRR", Move::Activate { source: wind, ability: 0, targets: vec![vec![Target::Object(bear)]], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["120.3e"]; assert_eq!(g.obj(bear).damage, 1));
    let [splinter] = tokens(&g, 0)[..] else { panic!("one Splinter") };
    cite!(["111.3"]; assert!(g.has(splinter, "Flying") && g.has(splinter, "Cumulative upkeep")));
    cite!(["111.3"]; assert_eq!((g.power(splinter), g.toughness(splinter)), (Some(1), Some(1))));
    let card = g.put(0, 3, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(splinter)]] }).unwrap();
    resolve(&mut g);
    cite!(["603.7c", "120.3"]; assert_eq!((g.players[0].life, g.obj(ogre).damage), (19, 1)));
    cite!(["603.7c"]; case: "an opponent's creature"; assert_eq!(g.obj(bear).damage, 1));
}

#[test]
fn r111_3_rite_of_the_raging_storm_gives_each_upkeep_a_lightning_rager() {
    let filler = CardDef::new("Filler", "{0}", "Artifact", "", None).expect("filler");
    let mut g = Game::new(vec![oracle("Rite of the Raging Storm"), filler], 2, 20);
    library(&mut g, 1);
    g.put(0, 0, Zone::Battlefield);
    // from the start of the next turn: the other player's upkeep
    next_turn(&mut g);
    let [rager] = tokens(&g, 1)[..] else { panic!("one Lightning Rager") };
    cite!(["111.4"]; assert_eq!(g.obj(rager).chars.name, "Lightning Rager"));
    cite!(["111.3"]; assert_eq!((g.power(rager), g.toughness(rager)), (Some(5), Some(1))));
    cite!(["111.3"]; assert!(g.has(rager, "Trample") && g.has(rager, "Haste")));
    // the token's own "at the beginning of the end step, sacrifice this token"
    next_turn(&mut g);
    cite!(["111.3", "603.2"]; assert!(!g.battlefield.contains(&rager)));
    cite!(["111.2"]; case: "its controller's upkeep"; assert_eq!(tokens(&g, 0).len(), 1));
}

/// Pass until the next turn's precombat main phase, declaring no attackers.
fn next_turn(g: &mut Game) {
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
}

#[test]
fn r604_3_tidewalker_counts_the_time_counters_on_it() {
    let mut g = Game::new(vec![oracle("Tidewalker")], 2, 20);
    let walker = g.put(0, 0, Zone::Battlefield);
    g.put_counters(walker, "time", 3);
    cite!(["604.3"]; assert_eq!((g.power(walker), g.toughness(walker)), (Some(3), Some(3))));
}

#[test]
fn r604_3_unlicensed_hearse_counts_the_cards_exiled_with_it() {
    let bear = CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Unlicensed Hearse"), bear], 2, 20);
    library(&mut g, 1);
    let hearse = g.put(0, 0, Zone::Battlefield);
    let crew = g.put(0, 1, Zone::Battlefield);
    let buried: Vec<ObjId> = (0..3).map(|_| g.put(1, 1, Zone::Graveyard)).collect();
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::Activate { source: hearse, ability: 0, targets: vec![vec![Target::Object(buried[0]), Target::Object(buried[1])]], paying: vec![] }).unwrap();
    resolve(&mut g);
    cite!(["406.6"]; assert_eq!(g.players[1].graveyard.len(), 1));
    g.act(0, Move::Activate { source: hearse, ability: 3, targets: vec![], paying: vec![vec![crew]] }).unwrap();
    resolve(&mut g);
    cite!(["604.3", "607.2a"]; assert_eq!((g.power(hearse), g.toughness(hearse)), (Some(2), Some(2))));
}
