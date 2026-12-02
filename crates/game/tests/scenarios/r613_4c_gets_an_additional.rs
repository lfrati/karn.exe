//! "As long as equipped creature is a Human, it gets an additional +1/+1." (Heavy Mattock):
//! a second change to power and toughness (613.4c), beside the one the card's other ability
//! makes, while its condition holds (611.3a).
use crate::support::{cite, oracle};
use game::{CardDef, Game, Move, Target, Zone};
use ir::Part;

/// The equipped creature's power and toughness, a 2/2 of this creature type wearing `name`.
fn wearing(name: &str, kind: &str) -> (Option<i32>, Option<i32>) {
    let bear = CardDef::new("Bearer", "{0}", &format!("Creature — {kind}"), "", Some((2, 2))).expect("bearer");
    let mut g = Game::new(vec![oracle(name), bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let gear = g.put(0, 0, Zone::Battlefield);
    let bearer = g.put(0, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    assert!(g.attach(gear, Target::Object(bearer)));
    (g.power(bearer), g.toughness(bearer))
}

#[test]
fn r613_4c_an_additional_bonus_for_a_human() {
    cite!(["613.4c", "611.3a"]; case: "Heavy Mattock, Human"; assert_eq!(wearing("Heavy Mattock", "Human Soldier"), (Some(4), Some(4))));
    cite!(["613.4c", "611.3a"]; case: "Heavy Mattock, not Human"; assert_eq!(wearing("Heavy Mattock", "Bear"), (Some(3), Some(3))));
    cite!(["613.4c"]; case: "Silver-Inlaid Dagger, Human"; assert_eq!(wearing("Silver-Inlaid Dagger", "Human"), (Some(5), Some(2))));
    cite!(["613.4c"]; case: "Silver-Inlaid Dagger, not Human"; assert_eq!(wearing("Silver-Inlaid Dagger", "Elf"), (Some(4), Some(2))));
    cite!(["613.4c"]; case: "True-Faith Censer, Human"; assert_eq!(wearing("True-Faith Censer", "Human"), (Some(4), Some(3))));
}

#[test]
fn r613_4c_divine_sacrament_gives_white_creatures_more_with_threshold() {
    let knight = CardDef::new("Knight", "{W}", "Creature — Human Knight", "", Some((2, 2))).expect("knight");
    let filler = CardDef::new("Filler", "{0}", "Artifact", "", None).expect("filler");
    let mut g = Game::new(vec![oracle("Divine Sacrament"), knight, filler], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    g.put(0, 0, Zone::Battlefield);
    let knight = g.put(0, 1, Zone::Battlefield);
    for _ in 0..6 { g.put(0, 2, Zone::Graveyard); }
    cite!(["613.4c"]; case: "six cards"; assert_eq!(g.power(knight), Some(3)));
    g.put(0, 2, Zone::Graveyard);
    cite!(["613.4c", "702.40a"]; case: "seven cards"; assert_eq!((g.power(knight), g.toughness(knight)), (Some(4), Some(4))));
}

/// A spell cast by player 0 with this mana, at no target or at `target`.
fn cast(g: &mut Game, card: game::ObjId, units: &str, targets: Vec<Vec<Target>>) {
    g.players[0].pool = crate::support::mana_pool(units);
    g.act(0, crate::support::paid(units, Move::Cast { card, targets })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r613_4c_glistening_deluge_gives_green_and_white_creatures_an_additional_minus_2() {
    let green = CardDef::new("Elf", "{G}", "Creature — Elf", "", Some((4, 4))).expect("elf");
    let red = CardDef::new("Goblin", "{R}", "Creature — Goblin", "", Some((4, 4))).expect("goblin");
    let mut g = Game::new(vec![oracle("Glistening Deluge"), green, red], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    let elf = g.put(1, 1, Zone::Battlefield);
    let goblin = g.put(1, 2, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    cast(&mut g, card, "BBB", vec![]);
    cite!(["613.4c"]; case: "green"; assert_eq!(g.power(elf), Some(1)));
    cite!(["613.4c"]; case: "red"; assert_eq!(g.power(goblin), Some(3)));
}

#[test]
fn r608_2h_growth_cycle_counts_the_growth_cycles_in_your_graveyard() {
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Growth Cycle"), bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let bear = g.put(0, 1, Zone::Battlefield);
    g.put(0, 0, Zone::Graveyard);
    g.put(0, 0, Zone::Graveyard);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    cast(&mut g, card, "GG", vec![vec![Target::Object(bear)]]);
    // +3/+3, and +2/+2 for each of the two
    cite!(["613.4c", "608.2h"]; assert_eq!((g.power(bear), g.toughness(bear)), (Some(9), Some(9))));
}

#[test]
fn r613_4c_take_to_the_streets_gives_citizens_an_additional_plus_1_and_vigilance() {
    let citizen = CardDef::new("Citizen", "{0}", "Creature — Human Citizen", "", Some((1, 1))).expect("citizen");
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Take to the Streets"), citizen, bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    let citizen = g.put(0, 1, Zone::Battlefield);
    let bear = g.put(0, 2, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    cast(&mut g, card, "GGGGG", vec![]);
    cite!(["613.4c"]; case: "Citizen"; assert_eq!((g.power(citizen), g.has(citizen, "Vigilance")), (Some(4), true)));
    cite!(["613.4c"]; case: "not a Citizen"; assert_eq!((g.power(bear), g.has(bear, "Vigilance")), (Some(4), false)));
}

#[test]
fn r613_4c_taste_for_mayhem_gives_more_while_you_have_no_cards_in_hand() {
    let bear = CardDef::new("Bearer", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bearer");
    let mut g = Game::new(vec![oracle("Taste for Mayhem"), bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let aura = g.put(0, 0, Zone::Battlefield);
    let bearer = g.put(0, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    assert!(g.attach(aura, Target::Object(bearer)));
    assert!(g.players[0].hand.is_empty());
    cite!(["613.4c", "702.40a"]; case: "no cards in hand"; assert_eq!((g.power(bearer), g.toughness(bearer)), (Some(6), Some(2))));
    g.put(0, 1, Zone::Hand);
    cite!(["613.4c"]; case: "a card in hand"; assert_eq!((g.power(bearer), g.toughness(bearer)), (Some(4), Some(2))));
}

#[test]
fn r613_4c_akawalli_gets_an_additional_plus_2_with_descend_8() {
    let rock = CardDef::new("Rock", "{0}", "Artifact", "", None).expect("rock");
    let mut g = Game::new(vec![oracle("Akawalli, the Seething Tower"), rock], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let akawalli = g.put(0, 0, Zone::Battlefield);
    cite!(["613.4c"]; case: "none"; assert_eq!(g.power(akawalli), Some(3)));
    for _ in 0..4 { g.put(0, 1, Zone::Graveyard); }
    cite!(["613.4c"]; case: "four"; assert_eq!((g.power(akawalli), g.has(akawalli, "Trample")), (Some(5), true)));
    for _ in 0..4 { g.put(0, 1, Zone::Graveyard); }
    cite!(["613.4c"]; case: "eight"; assert_eq!((g.power(akawalli), g.toughness(akawalli)), (Some(7), Some(7))));
}

#[test]
fn r608_2h_deserts_due_gives_an_additional_minus_1_for_each_desert() {
    let desert = CardDef::new("Desert", "", "Land — Desert", "", None).expect("desert");
    let giant = CardDef::new("Giant", "{0}", "Creature — Giant", "", Some((5, 5))).expect("giant");
    let mut g = Game::new(vec![oracle("Desert's Due"), desert, giant], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    g.put(0, 1, Zone::Battlefield);
    g.put(1, 1, Zone::Battlefield);
    let giant = g.put(1, 2, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    cast(&mut g, card, "BB", vec![vec![Target::Object(giant)]]);
    // -2/-2, and -1/-1 for the one Desert player 0 controls, not the opponent's
    cite!(["613.4c", "608.2h"]; assert_eq!(g.power(giant), Some(2)));
}
