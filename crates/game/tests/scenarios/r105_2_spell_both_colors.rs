//! "Whenever you cast a spell that's both red and white" (Battlegate Mimic): a spell of each
//! of the two colors (105.2, 202.2a); a spell of only one of them does not trigger it.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, Zone};
use ir::Part;

fn mimic_after(cost: &str, units: &str) -> (Option<i32>, Option<i32>, bool) {
    let spell = CardDef::new("Spell", cost, "Instant", "You gain 1 life.", None).expect("spell");
    let filler = CardDef::new("Filler", "{0}", "Creature — Bear", "", Some((2, 2))).expect("filler");
    let mut g = Game::new(vec![oracle("Battlegate Mimic"), spell, filler], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let mimic = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Cast { card, targets: vec![] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    (g.power(mimic), g.toughness(mimic), g.has(mimic, "First strike"))
}

#[test]
fn r105_2_battlegate_mimic_triggers_on_a_red_and_white_spell_only() {
    cite!(["105.2", "603.2"]; case: "red and white"; assert_eq!(mimic_after("{R}{W}", "RW"), (Some(4), Some(2), true)));
    cite!(["105.2", "603.2"]; case: "red only"; assert_eq!(mimic_after("{R}", "R"), (Some(2), Some(1), false)));
    cite!(["105.2", "603.2"]; case: "white only"; assert_eq!(mimic_after("{W}", "W"), (Some(2), Some(1), false)));
}
