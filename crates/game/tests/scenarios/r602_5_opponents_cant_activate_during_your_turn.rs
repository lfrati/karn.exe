//! "During your turn, your opponents can't cast spells or activate abilities of artifacts,
//! creatures, or enchantments." (Grand Abolisher, Myrel, Shield of Argive): a prohibition on
//! casting (601.3) and on activating (602.5) said of each opponent, while it is its
//! controller's turn (611.3a). A land's abilities are not among them.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use ir::{Ability, Part};

fn activate(g: &mut Game, by: usize, o: ObjId) -> Result<(), String> {
    let ability = g.abilities(o).iter().position(|a| matches!(&**a, Ability::Activated { .. })).unwrap();
    g.act(by, Move::Activate { source: o, ability, targets: vec![], paying: vec![] }).map(|_| ()).map_err(|e| format!("{e:?}"))
}

/// The abolisher's controller is player 0. In player 0's main phase, after player 0 passes,
/// what player 1 may do; then the same in player 1's own turn.
fn abolished(name: &str) {
    let relic = CardDef::new("Relic", "{0}", "Artifact", "{0}: You gain 1 life.", None).expect("relic");
    let elf = CardDef::new("Elf", "{0}", "Creature — Elf", "{T}: You gain 1 life.", Some((1, 1))).expect("elf");
    let spring = CardDef::new("Spring", "", "Land", "{T}: You gain 1 life.", None).expect("spring");
    let bolt = CardDef::new("Bolt", "{R}", "Instant", "Bolt deals 1 damage to any target.", None).expect("bolt");
    let mystic = CardDef::new("Mystic", "{0}", "Creature — Elf", "{T}: Add {G}.", Some((1, 1))).expect("mystic");
    let mut g = Game::new(vec![oracle(name), relic, elf, spring, bolt, mystic], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    g.put(0, 0, Zone::Battlefield);
    let mine = g.put(0, 1, Zone::Battlefield);
    let relic = g.put(1, 1, Zone::Battlefield);
    let elf = g.put(1, 2, Zone::Battlefield);
    let spring = g.put(1, 3, Zone::Battlefield);
    let mystic = g.put(1, 5, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    // its controller is not stopped
    cite!(["602.5"]; case: "its controller"; assert!(activate(&mut g, 0, mine).is_ok()));
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::Pass).unwrap();
    assert_eq!(g.priority, 1);
    cite!(["602.5", "611.3a"]; case: "an artifact"; refused("an effect prohibits activating that ability"): activate(&mut g, 1, relic));
    cite!(["602.5", "611.3a"]; case: "a creature"; refused("an effect prohibits activating that ability"): activate(&mut g, 1, elf));
    cite!(["602.5", "605.3a"]; case: "a creature's mana ability"; refused("an effect prohibits activating that ability"): activate(&mut g, 1, mystic));
    let card = g.put(1, 4, Zone::Hand);
    g.players[1].pool = mana_pool("R");
    cite!(["601.3", "611.3a"]; case: "a spell"; refused("an effect prohibits casting that spell"): g.act(1, paid("R", Move::Cast { card, targets: vec![vec![Target::Player(0)]] })));
    cite!(["602.5"]; case: "a land"; assert!(activate(&mut g, 1, spring).is_ok()));
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    // the opponent's own turn
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(game::state::Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
    assert_eq!(g.active, 1);
    cite!(["611.3a"]; case: "their turn: an artifact"; assert!(activate(&mut g, 1, relic).is_ok()));
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    g.players[1].pool = mana_pool("R");
    cite!(["611.3a"]; case: "their turn: a spell"; assert!(g.act(1, paid("R", Move::Cast { card, targets: vec![vec![Target::Player(0)]] })).is_ok()));
}

#[test]
fn r602_5_grand_abolisher_stops_opponents_casting_and_activating_during_your_turn() {
    abolished("Grand Abolisher");
}

#[test]
fn r602_5_myrel_stops_opponents_casting_and_activating_during_your_turn() {
    abolished("Myrel, Shield of Argive");
}
