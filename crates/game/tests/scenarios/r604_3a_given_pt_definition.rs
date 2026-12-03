//! "This creature's power and toughness are each equal to …" given to a permanent by an effect
//! (Chimeric Mass, Svogthos, Myth Realized) is no characteristic-defining ability (604.3a): it
//! sets power and toughness in layer 7b, in timestamp order with other effects that set them
//! (613.4b, 613.7a). Given to a token by the effect that creates it (Ajani Goldmane, Daxos the
//! Returned, Elephant Resurgence), it is one: the token's own, and copied with it (707.2).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::{CardType, Part};

fn resolve(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn main_phase(g: &mut Game) {
    for p in 0..g.players.len() { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

/// Player 0 activates `ability` of `source` with this mana and lets it resolve.
fn activate(g: &mut Game, source: ObjId, ability: usize, units: &str) {
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Activate { source, ability, targets: vec![], paying: vec![] })).unwrap();
    resolve(g);
}

/// Player 0 casts this card at `target` with this mana and lets it resolve.
fn cast(g: &mut Game, card: usize, units: &str, target: ObjId) {
    let spell = g.put(0, card, Zone::Hand);
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Cast { card: spell, targets: vec![vec![Target::Object(target)]] })).unwrap();
    resolve(g);
}

fn pt(g: &Game, o: ObjId) -> (Option<i32>, Option<i32>) { (g.power(o), g.toughness(o)) }

/// The tokens player `p` controls.
fn tokens(g: &Game, p: usize) -> Vec<ObjId> {
    g.battlefield.iter().copied().filter(|o| g.obj(*o).card.is_none() && g.controller(*o) == p).collect()
}

#[test]
fn r613_4b_chimeric_mass_sets_its_power_and_toughness_in_timestamp_order() {
    let growth = CardDef::new("Growth", "{G}", "Instant", "Target creature gets +3/+3 until end of turn.", None).expect("growth");
    let diminish = CardDef::new("Diminish", "{U}", "Instant", "Target creature has base power and toughness 1/1 until end of turn.", None).expect("diminish");
    let mut g = Game::new(vec![oracle("Chimeric Mass"), growth, diminish], 2, 20);
    main_phase(&mut g);
    let mass = g.put(0, 0, Zone::Battlefield);
    g.put_counters(mass, "charge", 3);
    cite!(["208.3"]; case: "an artifact"; assert_eq!(pt(&g, mass), (None, None)));
    activate(&mut g, mass, 1, "R");
    cite!(["613.4b"]; case: "three counters"; assert!(g.is_a(mass, CardType::Creature) && pt(&g, mass) == (Some(3), Some(3))));
    g.put_counters(mass, "charge", 1);
    cite!(["613.4b"]; case: "four counters"; assert_eq!(pt(&g, mass), (Some(4), Some(4))));
    // the card's ruling: Giant Growth, then Diminish, then the ability again
    cast(&mut g, 1, "G", mass);
    cite!(["613.4c"]; case: "+3/+3"; assert_eq!(pt(&g, mass), (Some(7), Some(7))));
    cast(&mut g, 2, "U", mass);
    cite!(["613.4b", "613.7b"]; case: "a later 1/1"; assert_eq!(pt(&g, mass), (Some(4), Some(4))));
    activate(&mut g, mass, 1, "R");
    cite!(["613.4b", "613.7a"]; case: "the ability again"; assert_eq!(pt(&g, mass), (Some(7), Some(7))));
}

#[test]
fn r613_4b_chimeric_mass_with_no_counters_is_a_0_0_and_dies() {
    let mut g = Game::new(vec![oracle("Chimeric Mass")], 2, 20);
    main_phase(&mut g);
    let mass = g.put(0, 0, Zone::Battlefield);
    activate(&mut g, mass, 1, "R");
    cite!(["704.5f"]; assert!(!g.battlefield.contains(&mass)));
}

#[test]
fn r613_4b_svogthos_counts_creature_cards_in_your_graveyard() {
    let bear = CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Svogthos, the Restless Tomb"), bear], 2, 20);
    main_phase(&mut g);
    let tomb = g.put(0, 0, Zone::Battlefield);
    g.put(0, 1, Zone::Graveyard);
    g.put(0, 1, Zone::Graveyard);
    g.put(1, 1, Zone::Graveyard);
    activate(&mut g, tomb, 1, "BGRRR");
    cite!(["205.1b"]; assert!(g.is_a(tomb, CardType::Creature) && g.is_a(tomb, CardType::Land)));
    cite!(["613.4b"]; case: "two"; assert_eq!(pt(&g, tomb), (Some(2), Some(2))));
    g.put(0, 1, Zone::Graveyard);
    cite!(["613.4b"]; case: "three"; assert_eq!(pt(&g, tomb), (Some(3), Some(3))));
}

#[test]
fn r613_4b_myth_realized_counts_the_lore_counters_on_it() {
    let mut g = Game::new(vec![oracle("Myth Realized")], 2, 20);
    main_phase(&mut g);
    let myth = g.put(0, 0, Zone::Battlefield);
    g.put_counters(myth, "lore", 2);
    activate(&mut g, myth, 2, "W");
    cite!(["613.4b"]; assert!(g.is_a(myth, CardType::Creature) && pt(&g, myth) == (Some(2), Some(2))));
    let seen = g.seen(myth, None);
    cite!(["205.1b"]; assert!(g.is_a(myth, CardType::Enchantment) && seen.subtypes.iter().any(|s| s.name() == "Avatar")));
}

#[test]
fn r604_3a_ajanis_avatar_is_as_large_as_your_life_total() {
    let mut g = Game::new(vec![oracle("Ajani Goldmane")], 2, 20);
    main_phase(&mut g);
    let ajani = g.put(0, 0, Zone::Battlefield);
    g.put_counters(ajani, "loyalty", 6);
    g.act(0, Move::Activate { source: ajani, ability: 2, targets: vec![], paying: vec![] }).unwrap();
    resolve(&mut g);
    let [avatar] = tokens(&g, 0)[..] else { panic!("one Avatar") };
    cite!(["604.3a"]; case: "20 life"; assert_eq!(pt(&g, avatar), (Some(20), Some(20))));
    g.players[0].life = 7;
    cite!(["604.3a"]; case: "7 life"; assert_eq!(pt(&g, avatar), (Some(7), Some(7))));
}

#[test]
fn r707_2_a_copy_of_a_daxos_spirit_has_its_defining_ability() {
    let copier = CardDef::new("Copier", "{0}", "Sorcery", "Create a token that's a copy of target creature you control.", None).expect("copier");
    let mut g = Game::new(vec![oracle("Daxos the Returned"), copier], 2, 20);
    main_phase(&mut g);
    let daxos = g.put(0, 0, Zone::Battlefield);
    g.put_counters(Target::Player(0), "experience", 2);
    activate(&mut g, daxos, 1, "WBR");
    let [spirit] = tokens(&g, 0)[..] else { panic!("one Spirit") };
    cite!(["604.3a"]; assert_eq!(pt(&g, spirit), (Some(2), Some(2))));
    let card = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(spirit)]] }).unwrap();
    resolve(&mut g);
    let copy = tokens(&g, 0).into_iter().find(|t| *t != spirit).expect("the copy");
    cite!(["707.2", "604.3a"]; case: "the copy"; assert_eq!(pt(&g, copy), (Some(2), Some(2))));
    g.put_counters(Target::Player(0), "experience", 1);
    cite!(["604.3a"]; case: "three counters"; assert_eq!((pt(&g, spirit), pt(&g, copy)), ((Some(3), Some(3)), (Some(3), Some(3)))));
}

#[test]
fn r604_3a_elephant_resurgence_counts_each_controllers_graveyard() {
    let bear = CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Elephant Resurgence"), bear], 2, 20);
    main_phase(&mut g);
    for _ in 0..3 { g.put(0, 1, Zone::Graveyard); }
    g.put(1, 1, Zone::Graveyard);
    let spell = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("GR");
    g.act(0, paid("GR", Move::Cast { card: spell, targets: vec![] })).unwrap();
    resolve(&mut g);
    let ([mine], [theirs]) = (&tokens(&g, 0)[..], &tokens(&g, 1)[..]) else { panic!("an Elephant each") };
    cite!(["604.3a"]; case: "three"; assert_eq!(pt(&g, *mine), (Some(3), Some(3))));
    cite!(["604.3a"]; case: "one"; assert_eq!(pt(&g, *theirs), (Some(1), Some(1))));
}
