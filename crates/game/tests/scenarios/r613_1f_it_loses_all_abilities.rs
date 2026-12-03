//! "Tap target creature an opponent controls. It loses all abilities until end of turn."
//! (Merfolk Trickster), "… It loses all abilities for as long as The Wondrous Wasp remains on
//! the battlefield.": "it" is the permanent the ability targeted, and the effect removes its
//! abilities in layer 6 (613.1f) for as long as it says (611.2a, 611.2b).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::Decision;
use ir::Part;

/// Player 0 casts `name` in its main phase and targets player 1's flying lord with its
/// trigger; the game, the lord and the caster's creature.
fn entered(name: &str, cost: &str) -> (Game, ObjId, ObjId) {
    let drake = CardDef::new("Drake", "{0}", "Creature — Drake", "Flying\n{T}: You gain 1 life.", Some((2, 2))).expect("drake");
    let mut g = Game::new(vec![oracle(name), drake], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let drake = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool(cost);
    g.act(0, paid(cost, Move::Cast { card, targets: vec![] })).unwrap();
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. })), "{:?}", g.decision);
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(drake)]])).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    let mine = g.battlefield.iter().copied().find(|o| g.controller(*o) == 0).expect("caster's creature");
    (g, drake, mine)
}

/// Pass until the next turn's precombat main phase.
fn next_turn(g: &mut Game) {
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        let attack = matches!(&g.decision, Some(Decision::Attackers { .. }));
        g.act(g.priority, if attack { Move::Attack(vec![]) } else { Move::Pass }).unwrap();
    }
}

#[test]
fn r613_1f_merfolk_trickster_taps_and_removes_abilities_until_end_of_turn() {
    let (mut g, drake, _) = entered("Merfolk Trickster", "UU");
    cite!(["701.26a"]; assert!(g.obj(drake).tapped));
    cite!(["613.1f", "611.2a"]; case: "this turn"; assert!(!g.has(drake, "Flying") && g.abilities(drake).is_empty()));
    next_turn(&mut g);
    cite!(["611.2a", "514.2"]; case: "the next turn"; assert!(g.has(drake, "Flying")));
}

#[test]
fn r611_2b_the_wondrous_wasp_removes_abilities_while_it_remains() {
    let (mut g, drake, wasp) = entered("The Wondrous Wasp", "UU");
    cite!(["613.1f"]; case: "it remains"; assert!(!g.has(drake, "Flying")));
    next_turn(&mut g);
    cite!(["611.2b"]; case: "a later turn"; assert!(!g.has(drake, "Flying")));
    g.move_object(wasp, Zone::Graveyard);
    cite!(["611.2b"]; case: "it left"; assert!(g.has(drake, "Flying")));
}

#[test]
fn r611_2b_opportunistic_dragon_takes_a_human_that_loses_its_abilities_while_it_remains() {
    let squire = CardDef::new("Squire", "{0}", "Creature — Human Soldier", "Vigilance\n{T}: You gain 1 life.", Some((1, 2))).expect("squire");
    let mut g = Game::new(vec![oracle("Opportunistic Dragon"), squire], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let squire = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("RRRR");
    g.act(0, paid("RRRR", Move::Cast { card, targets: vec![] })).unwrap();
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(squire)]])).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["613.1b", "613.1f"]; case: "it remains"; assert!(g.controller(squire) == 0 && !g.has(squire, "Vigilance") && g.abilities(squire).is_empty()));
    let dragon = g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == "Opportunistic Dragon").expect("dragon");
    g.move_object(dragon, Zone::Graveyard);
    cite!(["611.2b"]; case: "it left"; assert!(g.controller(squire) == 1 && g.has(squire, "Vigilance")));
}
