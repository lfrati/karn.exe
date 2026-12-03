//! "When you cycle this card" means when you discard it to pay the cost of its cycling ability,
//! and triggers from whatever zone the card winds up in (702.29c): Decree of Pain, Krosan
//! Tusker, Bant Sojourners. "Whenever you cycle or discard a card" triggers once for a card
//! cycled (702.29d): Cunning Survivor. "Whenever a player cycles a card", "whenever you cycle
//! another card": Astral Slide, Drannith Healer, Valiant Rescuer, Spellpyre Phoenix.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::Part;

fn bear() -> CardDef { CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear") }
fn ogre() -> CardDef { CardDef::new("Ogre", "{2}{R}", "Creature — Ogre", "", Some((3, 3))).expect("ogre") }
fn cycler() -> CardDef { CardDef::new("Cycler", "{0}", "Creature — Bear", "Cycling {1}", Some((2, 2))).expect("cycler") }
fn swampcycler() -> CardDef { CardDef::new("Swampcycler", "{0}", "Creature — Bear", "Swampcycling {1}", Some((2, 2))).expect("swampcycler") }
fn trinket() -> CardDef { CardDef::new("Trinket", "{1}", "Artifact", "", None).expect("trinket") }

/// Libraries of Trinkets (the last definition), player 0 in their precombat main phase.
fn start(defs: Vec<CardDef>) -> Game {
    let n = defs.len();
    let mut defs = defs;
    defs.push(trinket());
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..8 { g.put(p, n, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}

/// The index of this card's cycling ability, its only activated one.
fn cycling(g: &Game, card: ObjId) -> usize {
    g.abilities(card).iter().position(|a| matches!(&**a, ir::Ability::Activated { .. })).expect("a cycling ability")
}

/// `player` cycles this card from their hand, paying `units`.
fn cycle(g: &mut Game, player: usize, card: ObjId, units: &str) {
    let ability = cycling(g, card);
    // the other player passes, leaving the stack as it is (117.3d)
    if g.priority != player { g.act(g.priority, Move::Pass).unwrap(); }
    g.players[player].pool = mana_pool(units);
    g.act(player, paid(units, Move::Activate { source: card, ability, targets: vec![], paying: vec![] })).unwrap();
}

/// Pass priority until the stack is empty or a decision is pending.
fn settle(g: &mut Game) {
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

/// Answer the pending "you may" of `player`.
fn may(g: &mut Game, player: usize, yes: bool) {
    let Some(Decision::Choose { choice: Choice::May { .. }, .. }) = &g.decision else { panic!("a may: {:?}", g.decision) };
    g.act(player, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap();
}

fn named(g: &Game, zone: &[ObjId], name: &str) -> usize { zone.iter().filter(|o| g.obj(**o).chars.name == name).count() }

#[test]
fn r702_29c_decree_of_pain_shrinks_every_creature_when_cycled() {
    let mut g = start(vec![oracle("Decree of Pain"), bear(), ogre()]);
    let bear = g.put(1, 1, Zone::Battlefield);
    let ogre = g.put(0, 2, Zone::Battlefield);
    let decree = g.put(0, 0, Zone::Hand);
    let hand = g.players[0].hand.len();
    cycle(&mut g, 0, decree, "BBBBB");
    // the trigger is above the cycling ability (603.3b): it resolves first
    cite!(["702.29c", "603.3b"]; assert_eq!(g.stack.len(), 2));
    settle(&mut g);
    cite!(["702.29c", "613.4c"]; assert!(!g.battlefield.contains(&bear) && (g.power(ogre), g.toughness(ogre)) == (Some(1), Some(1))));
    cite!(["702.29a"]; case: "and draws"; assert_eq!(g.players[0].hand.len(), hand));
    cite!(["702.29c"]; case: "not cast"; assert_eq!(named(&g, &g.players[0].graveyard, "Decree of Pain"), 1));
}

#[test]
fn r702_29c_decree_of_pain_cast_is_not_cycled() {
    let mut g = start(vec![oracle("Decree of Pain"), ogre()]);
    let ogre = g.put(1, 1, Zone::Battlefield);
    let decree = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("BBBBBBBB");
    g.act(0, paid("BBBBBBBB", Move::Cast { card: decree, targets: vec![] })).unwrap();
    settle(&mut g);
    cite!(["701.8a"]; assert!(!g.battlefield.contains(&ogre)));
    cite!(["702.29c"]; case: "a spell discards nothing"; assert!(g.stack.is_empty() && g.decision.is_none()));
}

#[test]
fn r702_29c_a_card_cycled_into_exile_still_triggers() {
    let mut g = start(vec![oracle("Decree of Pain"), oracle("Rest in Peace"), ogre()]);
    g.put(1, 0, Zone::Battlefield);
    g.put(1, 1, Zone::Battlefield);
    let ogre = g.put(1, 2, Zone::Battlefield);
    let decree = g.put(0, 0, Zone::Hand);
    cycle(&mut g, 0, decree, "BBBBB");
    cite!(["614.1a"]; assert_eq!(named(&g, &g.exile, "Decree of Pain"), 1));
    settle(&mut g);
    cite!(["702.29c"]; case: "from exile"; assert_eq!(g.power(ogre), Some(1)));
}

#[test]
fn r702_29c_krosan_tusker_searches_before_the_draw() {
    let forest = CardDef::new("Forest", "", "Basic Land — Forest", "", None).expect("forest");
    let mut g = start(vec![oracle("Krosan Tusker"), forest]);
    let land = g.put(0, 1, Zone::Library);
    let tusker = g.put(0, 0, Zone::Hand);
    cycle(&mut g, 0, tusker, "GGG");
    settle(&mut g);
    may(&mut g, 0, true);
    let Some(Decision::Choose { choice: Choice::Search { among, .. }, .. }) = g.decision.clone() else { panic!("the search: {:?}", g.decision) };
    cite!(["701.23a"]; assert_eq!(among, vec![land]));
    g.act(0, Move::Choose(Answer::Objects(vec![land]))).unwrap();
    // nothing drawn yet: the cycling ability is still on the stack
    cite!(["702.29c", "405.5"]; assert!(g.players[0].hand.len() == 1 && named(&g, &g.players[0].hand, "Forest") == 1 && g.stack.len() == 1));
    settle(&mut g);
    cite!(["702.29a"]; assert_eq!(g.players[0].hand.len(), 2));
}

#[test]
fn r702_29d_cunning_survivor_triggers_once_for_a_card_cycled() {
    let looter = CardDef::new("Looter", "{0}", "Sorcery", "Discard a card.", None).expect("looter");
    let mut g = start(vec![oracle("Cunning Survivor"), cycler(), looter]);
    let survivor = g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    cycle(&mut g, 0, card, "C");
    cite!(["702.29d"]; assert_eq!(g.stack.len(), 2));
    settle(&mut g);
    cite!(["702.29d", "613.4c"]; assert_eq!(g.power(survivor), Some(2)));
    // a discard that is no cycle triggers it too
    let spell = g.put(0, 2, Zone::Hand);
    g.act(0, Move::Cast { card: spell, targets: vec![] }).unwrap();
    settle(&mut g);
    if let Some(Decision::Choose { choice: Choice::Objects { among, .. }, .. }) = g.decision.clone() {
        g.act(0, Move::Choose(Answer::Objects(vec![among[0]]))).unwrap();
    }
    settle(&mut g);
    cite!(["701.9a"]; case: "discarded"; assert_eq!(g.power(survivor), Some(3)));
}

#[test]
fn r702_29c_drannith_healer_counts_another_card_and_typecycling() {
    let mut g = start(vec![oracle("Drannith Healer"), cycler(), swampcycler()]);
    g.put(0, 0, Zone::Battlefield);
    let card = g.put(0, 1, Zone::Hand);
    cycle(&mut g, 0, card, "C");
    settle(&mut g);
    cite!(["702.29c"]; assert_eq!(g.players[0].life, 21));
    let card = g.put(0, 2, Zone::Hand);
    cycle(&mut g, 0, card, "C");
    settle(&mut g);
    let Some(Decision::Choose { choice: Choice::Search { .. }, .. }) = &g.decision else { panic!("the Swamp search: {:?}", g.decision) };
    g.act(0, Move::Choose(Answer::Objects(vec![]))).unwrap();
    settle(&mut g);
    cite!(["702.29f"]; case: "typecycling is cycling"; assert_eq!(g.players[0].life, 22));
    // an opponent's cycle is not yours
    let card = g.put(1, 1, Zone::Hand);
    cycle(&mut g, 1, card, "C");
    settle(&mut g);
    cite!(["702.29c"]; case: "an opponent's"; assert_eq!(g.players[0].life, 22));
}

#[test]
fn r702_29c_astral_slide_sees_any_players_cycle() {
    let mut g = start(vec![oracle("Astral Slide"), cycler(), bear()]);
    g.put(0, 0, Zone::Battlefield);
    let bear = g.put(1, 2, Zone::Battlefield);
    let card = g.put(1, 1, Zone::Hand);
    cycle(&mut g, 1, card, "C");
    settle(&mut g);
    // Astral Slide's controller chooses its target as it is put on the stack (603.3d)
    cite!(["702.29c", "603.3d"]; assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. }))));
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bear)]])).unwrap();
    settle(&mut g);
    may(&mut g, 0, true);
    settle(&mut g);
    cite!(["702.29c", "406.3"]; assert!(!g.battlefield.contains(&bear)));
    while g.part != Part::End { g.act(g.priority, if matches!(g.decision, Some(Decision::Attackers { .. })) { Move::Attack(vec![]) } else { Move::Pass }).unwrap(); }
    settle(&mut g);
    cite!(["603.7b"]; assert_eq!(named(&g, &g.battlefield, "Bear"), 1));
}

#[test]
fn r603_2h_valiant_rescuer_makes_one_soldier_for_two_cycles() {
    let mut g = start(vec![oracle("Valiant Rescuer"), cycler()]);
    g.put(0, 0, Zone::Battlefield);
    for _ in 0..2 {
        let card = g.put(0, 1, Zone::Hand);
        cycle(&mut g, 0, card, "C");
        settle(&mut g);
    }
    let tokens = g.battlefield.iter().filter(|o| g.obj(**o).card.is_none()).count();
    cite!(["603.2h"]; assert_eq!(tokens, 1));
}

#[test]
fn r702_29c_spellpyre_phoenix_returns_after_two_cycles() {
    let mut g = start(vec![oracle("Spellpyre Phoenix"), cycler()]);
    let phoenix = g.put(0, 0, Zone::Graveyard);
    let card = g.put(0, 1, Zone::Hand);
    cycle(&mut g, 0, card, "C");
    settle(&mut g);
    let to_end = |g: &mut Game| {
        let turn = g.turn;
        while g.turn == turn && g.part != Part::Cleanup {
            let m = if matches!(g.decision, Some(Decision::Attackers { .. })) { Move::Attack(vec![]) } else { Move::Pass };
            g.act(g.priority, m).unwrap();
        }
    };
    to_end(&mut g);
    cite!(["603.4"]; case: "one cycle"; assert_eq!(g.obj(phoenix).zone, Zone::Graveyard));
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    // player 1's turn: player 0 cycles twice
    for _ in 0..2 {
        let card = g.put(0, 1, Zone::Hand);
        cycle(&mut g, 0, card, "C");
        settle(&mut g);
    }
    to_end(&mut g);
    cite!(["603.4", "702.29c"]; case: "two cycles"; assert_eq!(named(&g, &g.players[0].hand, "Spellpyre Phoenix"), 1));
}

#[test]
fn r702_29c_bant_sojourners_makes_a_soldier_cycled_and_dying() {
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target creature.", None).expect("unmake");
    let mut g = start(vec![oracle("Bant Sojourners"), unmake]);
    let card = g.put(0, 0, Zone::Hand);
    cycle(&mut g, 0, card, "WWW");
    settle(&mut g);
    may(&mut g, 0, true);
    settle(&mut g);
    let soldiers = |g: &Game| g.battlefield.iter().filter(|o| g.obj(**o).card.is_none()).count();
    cite!(["702.29c"]; assert_eq!(soldiers(&g), 1));
    let sojourners = g.put(0, 0, Zone::Battlefield);
    let spell = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Cast { card: spell, targets: vec![vec![Target::Object(sojourners)]] }).unwrap();
    settle(&mut g);
    may(&mut g, 0, true);
    settle(&mut g);
    cite!(["603.10a"]; case: "dies"; assert_eq!(soldiers(&g), 2));
    // in the graveyard it is no creature dying again, and a card cycled is not it
    cite!(["400.7"]; assert!(g.decision.is_none() && g.stack.is_empty()));
}

#[test]
fn r107_3f_decree_of_justice_cycled_pays_x_for_x_soldiers() {
    let mut g = start(vec![oracle("Decree of Justice")]);
    let decree = g.put(0, 0, Zone::Hand);
    cycle(&mut g, 0, decree, "WWW");
    settle(&mut g);
    // the X of the trigger's own payment, chosen as it is paid (107.3f)
    let Some(Decision::Choose { player: 0, .. }) = &g.decision else { panic!("X is asked: {:?}", g.decision) };
    g.act(0, Move::Choose(Answer::Value(game::binding::Value::Number(2)))).unwrap();
    g.players[0].pool = mana_pool("CC");
    g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("CC")), tapped: vec![] })).unwrap();
    settle(&mut g);
    let tokens = g.battlefield.iter().filter(|o| g.obj(**o).card.is_none()).count();
    cite!(["702.29c", "107.3f"]; assert_eq!(tokens, 2));
}

#[test]
fn r702_29c_resounding_thunder_cycled_deals_its_damage_from_the_graveyard() {
    let mut g = start(vec![oracle("Resounding Thunder")]);
    let card = g.put(0, 0, Zone::Hand);
    cycle(&mut g, 0, card, "BRGBRGBR");
    cite!(["603.3d"]; assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. }))));
    g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    settle(&mut g);
    cite!(["702.29c", "120.3a"]; assert_eq!(g.players[1].life, 14));
}

#[test]
fn r702_29c_fleeting_aven_returns_when_anyone_cycles() {
    let mut g = start(vec![oracle("Fleeting Aven"), cycler()]);
    let aven = g.put(0, 0, Zone::Battlefield);
    let card = g.put(1, 1, Zone::Hand);
    cycle(&mut g, 1, card, "C");
    settle(&mut g);
    cite!(["702.29c"]; assert!(!g.battlefield.contains(&aven) && named(&g, &g.players[0].hand, "Fleeting Aven") == 1));
}
