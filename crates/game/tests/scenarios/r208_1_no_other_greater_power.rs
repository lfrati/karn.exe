//! "Destroy target creature if no other creature has greater power" (Getaway Glamer's second
//! mode): the target is destroyed when its power is the greatest among creatures on the
//! battlefield, a tie included (208.1; the card's ruling), and not otherwise.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, Target, Zone};
use ir::Part;

/// Cast the second mode at the creature of power `target` among creatures of these powers;
/// whether it was destroyed.
fn destroyed(target: i32, others: &[i32]) -> bool {
    let creature = |p: i32| CardDef::new(&format!("Creature {p}"), "{0}", "Creature — Bear", "", Some((p, 5))).expect("creature");
    let mut defs = vec![oracle("Getaway Glamer"), creature(target)];
    defs.extend(others.iter().map(|p| creature(*p)));
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let it = g.put(1, 1, Zone::Battlefield);
    for (i, _) in others.iter().enumerate() { g.put(i % 2, 2 + i, Zone::Battlefield); }
    let card = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("WWW");
    let cast = Move::Cast { card, targets: vec![vec![Target::Object(it)]] };
    g.act(0, Move::Modes(vec![1], Box::new(paid("WWW", cast)))).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    !g.battlefield.contains(&it)
}

#[test]
fn r208_1_getaway_glamer_destroys_only_a_creature_no_other_creature_outpowers() {
    cite!(["208.1", "608.2c"]; case: "greatest"; assert!(destroyed(4, &[3, 2])));
    cite!(["208.1", "608.2c"]; case: "tied"; assert!(destroyed(3, &[3, 1])));
    cite!(["208.1", "608.2c"]; case: "outpowered"; assert!(!destroyed(2, &[3])));
    cite!(["208.1", "608.2c"]; case: "outpowered by one of two"; assert!(!destroyed(2, &[1, 3])));
}
