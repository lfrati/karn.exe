//! "If you control a creature, damage that would reduce your life total to less than 1 reduces
//! it to 1 instead." (Worship), "Damage that would reduce your life total to less than 1
//! reduces it to 1 instead." (Ali from Cairo): a replacement of the life damage makes its
//! player lose (614.1a, 120.3a). The damage is still dealt, so lifelink still gains its whole
//! amount (Worship's rulings); a life loss that is not damage is not changed.
use crate::support::{cite, oracle};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::{Ability, Part};

/// Player 1 has a 1/1 lifelink "Pinger" with "{0}: deal N damage to target player" and player
/// 0 has `defs[0]` (and a creature, when `creature`). Player 0 at `life`; player 1 pings them
/// once for `n` in player 0's main phase. The two life totals after.
fn pinged(name: &str, creature: bool, life: i32, n: u32, lose: bool) -> (i32, i32) {
    let text = if lose { format!("{{0}}: Target player loses {n} life.") } else { format!("Lifelink\n{{0}}: This creature deals {n} damage to target player.") };
    let pinger = CardDef::new("Pinger", "{0}", "Creature — Goblin", &text, Some((1, 1))).expect("pinger");
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle(name), pinger, bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    g.put(0, 0, Zone::Battlefield);
    if creature { g.put(0, 2, Zone::Battlefield); }
    let pinger: ObjId = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g.players[0].life = life;
    g.act(0, Move::Pass).unwrap();
    let ability = g.abilities(pinger).iter().position(|a| matches!(&**a, Ability::Activated { .. })).unwrap();
    g.act(1, Move::Activate { source: pinger, ability, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    (g.players[0].life, g.players[1].life)
}

#[test]
fn r614_1a_worship_keeps_its_controller_at_1_life_while_they_control_a_creature() {
    cite!(["614.1a", "120.3a"]; case: "a creature"; assert_eq!(pinged("Worship", true, 3, 5, false).0, 1));
    cite!(["614.1a", "120.3f"]; case: "lifelink still gains it all"; assert_eq!(pinged("Worship", true, 3, 5, false).1, 25));
    cite!(["614.1a"]; case: "already at 1"; assert_eq!(pinged("Worship", true, 1, 5, false).0, 1));
    cite!(["614.1a"]; case: "damage that leaves more than 1"; assert_eq!(pinged("Worship", true, 10, 5, false).0, 5));
    cite!(["611.3a"]; case: "no creature"; assert_eq!(pinged("Worship", false, 3, 5, false).0, -2));
    cite!(["119.3"]; case: "a life loss that is not damage"; assert_eq!(pinged("Worship", true, 3, 5, true).0, -2));
}

#[test]
fn r614_1a_ali_from_cairo_keeps_its_controller_at_1_life() {
    cite!(["614.1a", "120.3a"]; assert_eq!(pinged("Ali from Cairo", false, 3, 5, false).0, 1));
}

#[test]
fn r114_4_serra_the_benevolents_emblem_keeps_you_at_1_life_while_you_control_a_creature() {
    let pinger = CardDef::new("Pinger", "{0}", "Creature — Goblin", "{0}: This creature deals 5 damage to target player.", Some((1, 1))).expect("pinger");
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle("Serra the Benevolent"), pinger, bear], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    let serra = g.put(0, 0, Zone::Battlefield);
    g.put_counters(serra, "loyalty", 6);
    let pinger = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let ult = g.abilities(serra).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).nth(2).unwrap().0;
    g.act(0, Move::Activate { source: serra, ability: ult, targets: vec![], paying: vec![] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    g.put(0, 2, Zone::Battlefield);
    g.players[0].life = 3;
    g.act(0, Move::Pass).unwrap();
    let ability = g.abilities(pinger).iter().position(|a| matches!(&**a, Ability::Activated { .. })).unwrap();
    g.act(1, Move::Activate { source: pinger, ability, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["114.4", "614.1a"]; assert_eq!(g.players[0].life, 1));
}
