//! "with mana value 4 or 5", "with power 4, 5, or 6": one stat equal to any of several values
//! (202.3, 208.1). Transit Mage finds only an artifact card of mana value 4 or 5; Sarkhan's
//! Unsealing triggers on a creature spell of power 5, not on one of power 3.
use crate::support::{cite, oracle, oracle_read, paid};
use game::state::{Answer, Choice, Decision};
use game::{Game, Move, Zone};

fn main_phase(g: &mut Game) {
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r208_1_transit_mage_searches_for_an_artifact_card_of_mana_value_4_or_5() {
    let defs = vec![oracle("Transit Mage"), oracle_read("Ornithopter"), oracle_read("Solemn Simulacrum"), oracle_read("Precursor Golem"), oracle_read("Wurmcoil Engine"), oracle_read("Island")];
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 5, Zone::Library); } }
    main_phase(&mut g);
    let [zero, four, five, six] = [1, 2, 3, 4].map(|d| g.put(0, d, Zone::Library));
    let mage = g.put(0, 0, Zone::Hand);
    g.players[0].pool.colors = [0, 3, 0, 0, 0];
    g.act(0, paid("UUU", Move::Cast { card: mage, targets: vec![] })).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    for _ in 0..2 { if g.decision.is_none() { g.act(g.priority, Move::Pass).unwrap(); } }
    if matches!(g.decision, Some(Decision::Choose { choice: Choice::May { .. }, .. })) {
        g.act(0, Move::Choose(Answer::Yes)).unwrap();
    }
    let Some(Decision::Choose { player: 0, choice: Choice::Search { among, .. } }) = g.decision.clone() else { panic!("the search: {:?}", g.decision) };
    cite!(["208.1", "701.23a"]; assert!(among.contains(&four) && among.contains(&five), "{among:?}"));
    cite!(["208.1"]; assert!(!among.contains(&zero) && !among.contains(&six), "{among:?}"));
    g.act(0, Move::Choose(Answer::Objects(vec![five]))).unwrap();
    // the found card is a new object in hand (400.7)
    let names: Vec<_> = g.players[0].hand.iter().map(|o| g.obj(*o).chars.name.clone()).collect();
    cite!(["701.23a", "400.7"]; assert_eq!(names, vec!["Precursor Golem".to_string()]));
}

#[test]
fn r208_1_sarkhans_unsealing_triggers_on_power_5_not_on_power_3() {
    for (creature, triggers) in [("Spined Wurm", true), ("Hill Giant", false)] {
        let defs = vec![oracle("Sarkhan's Unsealing"), oracle_read(creature), oracle_read("Island")];
        let mut g = Game::new(defs, 2, 20);
        for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
        main_phase(&mut g);
        g.put(0, 0, Zone::Battlefield);
        let card = g.put(0, 1, Zone::Hand);
        g.players[0].pool.colors = [0, 0, 0, 5, 5];
        let spent = if creature == "Spined Wurm" { "GGGGG" } else { "RRRR" };
        g.act(0, paid(spent, Move::Cast { card, targets: vec![] })).unwrap();
        let pending = g.stack.len() > 1 || g.decision.is_some();
        cite!(["603.2", "208.1"]; case: creature; assert_eq!(pending, triggers, "{:?} {:?}", g.stack, g.decision));
    }
}
