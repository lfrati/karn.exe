//! "target land card in a graveyard that was milled this turn" (Tato Farmer's ability): a card put into
//! a graveyard by milling this turn (701.17a), as the new object it is there (400.7). A land
//! card that went there another way is not one.
use crate::support::cite;
use game::{CardDef, Game, Move, Target, Zone};
use ir::Ability;
use ir::Part;

fn defs() -> Vec<CardDef> {
    let c = |name, types, text, pt| CardDef::new(name, "{0}", types, text, pt).expect(name);
    vec![
        // Tato Farmer's activated ability; its landfall rad counters are refused
        c("Farmer", "Creature — Human", "{T}: Put target land card in a graveyard that was milled this turn onto the battlefield tapped under your control.", Some((2, 2))),
        c("Milled Land", "Land", "", None),
        c("Buried Land", "Land", "", None),
        c("Mill One", "Sorcery", "Mill a card.", None),
        c("Filler", "Creature — Bear", "", Some((2, 2))),
    ]
}

#[test]
fn r701_17a_tato_farmer_returns_only_a_land_card_milled_this_turn() {
    let mut g = Game::new(defs(), 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 4, Zone::Library); } }
    let farmer = g.put(0, 0, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let buried = g.put(0, 2, Zone::Graveyard);
    g.put(0, 1, Zone::Library);
    let mill = g.put(0, 3, Zone::Hand);
    g.act(0, Move::Cast { card: mill, targets: vec![] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    let milled = *g.players[0].graveyard.iter().find(|o| g.obj(**o).chars.name == "Milled Land").expect("milled");
    let ability = g.abilities(farmer).iter().position(|a| matches!(&**a, Ability::Activated { .. })).unwrap();
    let activate = |t| Move::Activate { source: farmer, ability, targets: vec![vec![Target::Object(t)]], paying: vec![] };
    // a land card not milled is no target
    cite!(["701.17a", "115.1"]; refused("an illegal target, Buried Land: it doesn't match the target's description"): g.clone().act(0, activate(buried)));
    g.act(0, activate(milled)).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    let land = *g.battlefield.iter().find(|o| g.obj(**o).chars.name == "Milled Land").expect("put onto the battlefield");
    cite!(["701.17a", "400.7"]; assert!(g.obj(land).tapped && g.controller(land) == 0));
}
