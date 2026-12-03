//! "At the beginning of the upkeep of enchanted creature's controller, … that creature": the
//! step is the upkeep of the player who controls the enchanted permanent (503.1a), and "that
//! creature" is the permanent the Aura enchants (Unstable Mutation, Lingering Death,
//! Insubordination, Paroxysm, Unnatural Hunger).
use crate::support::{cite, oracle};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::Part;

/// Player 0's Aura on player 1's 2/2 Bear; both libraries of `filler`.
fn enchanted(aura: &str, filler: CardDef) -> (Game, ObjId, ObjId) {
    let bear = CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let mut g = Game::new(vec![oracle(aura), bear, filler], 2, 20);
    for p in 0..2 { for _ in 0..6 { g.put(p, 2, Zone::Library); } }
    let aura = g.put(0, 0, Zone::Battlefield);
    let bear = g.put(1, 1, Zone::Battlefield);
    assert!(g.attach(aura, Target::Object(bear)));
    (g, aura, bear)
}

fn artifact() -> CardDef { CardDef::new("Trinket", "{1}", "Artifact", "", None).expect("trinket") }

/// Pass to the next turn's precombat main phase; `attack` declares the Bear when it may.
fn next_turn(g: &mut Game, attack: Option<ObjId>) {
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) {
        if let Some(Decision::Attackers { .. }) = &g.decision {
            let who = g.priority;
            let attackers = attack.filter(|a| g.controller(*a) == who).map(|a| vec![(a, Target::Player(1 - who))]).unwrap_or_default();
            g.act(who, Move::Attack(attackers)).unwrap();
        } else {
            g.act(g.priority, Move::Pass).unwrap();
        }
    }
}

#[test]
fn r503_1a_unstable_mutation_counts_on_the_enchanted_creatures_controllers_upkeep() {
    let (mut g, _, bear) = enchanted("Unstable Mutation", artifact());
    cite!(["613.4c"]; assert_eq!(g.power(bear), Some(5)));
    // still player 0's turn: the next upkeep is player 1's
    next_turn(&mut g, None);
    cite!(["503.1a", "122.1"]; case: "the controller's upkeep"; assert_eq!(g.power(bear), Some(4)));
    next_turn(&mut g, None);
    cite!(["503.1a"]; case: "the Aura's controller's upkeep"; assert_eq!(g.power(bear), Some(4)));
}

#[test]
fn r503_1a_lingering_death_sacrifices_at_its_controllers_end_step() {
    let (mut g, aura, bear) = enchanted("Lingering Death", artifact());
    // player 0's end step this turn is not the Bear's controller's
    next_turn(&mut g, None);
    cite!(["513.1a"]; case: "the Aura's controller's end step"; assert!(g.battlefield.contains(&bear)));
    next_turn(&mut g, None);
    cite!(["513.1a", "701.21a"]; assert!(!g.battlefield.contains(&bear) && g.obj(bear).owner == 1));
    cite!(["303.4c"]; case: "the Aura goes"; assert!(!g.battlefield.contains(&aura)));
}

#[test]
fn r508_insubordination_hurts_unless_that_creature_attacked() {
    let (mut g, _, bear) = enchanted("Insubordination", artifact());
    next_turn(&mut g, None);
    next_turn(&mut g, None);
    cite!(["513.1a"]; case: "did not attack"; assert_eq!(g.players[1].life, 18));
    // its next turn: it attacks
    next_turn(&mut g, None);
    let before = g.players[1].life;
    next_turn(&mut g, Some(bear));
    cite!(["508.1"]; case: "attacked"; assert_eq!(g.players[1].life, before));
}

#[test]
fn r701_20_paroxysm_destroys_for_a_land_and_grows_it_otherwise() {
    let forest = CardDef::new("Forest", "", "Basic Land — Forest", "({T}: Add {G}.)", None).expect("forest");
    let (mut g, _, bear) = enchanted("Paroxysm", forest);
    next_turn(&mut g, None);
    cite!(["701.20a", "701.8a"]; case: "a land"; assert!(!g.battlefield.contains(&bear)));

    let (mut g, _, bear) = enchanted("Paroxysm", artifact());
    next_turn(&mut g, None);
    cite!(["613.4c"]; case: "not a land: that creature gets +3/+3"; assert_eq!((g.power(bear), g.toughness(bear)), (Some(5), Some(5))));
}

/// Pass until player 1 is asked whether to sacrifice; answer it.
fn answer_hunger(g: &mut Game, yes: bool) {
    while !matches!(g.decision, Some(Decision::Choose { player: 1, choice: Choice::May { .. } })) {
        g.act(g.priority, Move::Pass).unwrap();
    }
    g.act(1, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap();
}

#[test]
fn r118_12_unnatural_hunger_deals_that_creatures_power_unless_another_is_sacrificed() {
    let (mut g, _, _) = enchanted("Unnatural Hunger", artifact());
    answer_hunger(&mut g, false);
    next_turn(&mut g, None);
    cite!(["120.3", "118.12"]; case: "declined"; assert_eq!(g.players[1].life, 18));

    let (mut g, _, bear) = enchanted("Unnatural Hunger", artifact());
    let other = g.put(1, 1, Zone::Battlefield);
    answer_hunger(&mut g, true);
    if let Some(Decision::Choose { player: 1, choice: Choice::Objects { among, .. } }) = g.decision.clone() {
        // "another": other than the Aura, which is no creature; the enchanted one may go too
        cite!(["118.12"]; case: "another creature"; assert!(among.contains(&other) && among.contains(&bear)));
        g.act(1, Move::Choose(Answer::Objects(vec![other]))).unwrap();
    }
    next_turn(&mut g, None);
    cite!(["701.21a", "118.12"]; case: "sacrificed another"; assert!(g.players[1].life == 20 && !g.battlefield.contains(&other) && g.battlefield.contains(&bear)));
}
