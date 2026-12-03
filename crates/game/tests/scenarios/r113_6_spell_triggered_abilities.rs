//! A triggered ability of an instant or sorcery functions where its text says (113.6): "When
//! you cast this spell" on the stack (113.6k), "return this card from your graveyard" in the
//! graveyard (113.6m). It is not one of the spell's instructions. "Copy it" said by its own cast
//! trigger copies the spell on the stack (707.10).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::Part;

fn bear() -> CardDef { CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear") }

fn start(defs: Vec<CardDef>) -> Game {
    let filler = CardDef::new("Trinket", "{1}", "Artifact", "", None).expect("trinket");
    let n = defs.len();
    let mut defs = defs;
    defs.push(filler);
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..8 { g.put(p, n, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}

/// Player 0 casts `card` (put into their hand) paying `units`.
fn cast(g: &mut Game, card: usize, units: &str, targets: Vec<Vec<Target>>) -> ObjId {
    let spell = g.put(0, card, Zone::Hand);
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Cast { card: spell, targets })).unwrap();
    spell
}

/// Pass priority until the stack is empty or a decision is pending.
fn settle(g: &mut Game) {
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r113_6m_punishing_fire_returns_from_the_graveyard_when_an_opponent_gains_life() {
    let heal = CardDef::new("Heal", "{0}", "Instant", "Target player gains 3 life.", None).expect("heal");
    let mut g = start(vec![oracle("Punishing Fire"), heal]);
    // in the hand it does not function
    let fire = g.put(0, 0, Zone::Hand);
    cast(&mut g, 1, "", vec![vec![Target::Player(1)]]);
    settle(&mut g);
    cite!(["113.6"]; case: "in a hand"; assert!(g.decision.is_none() && g.players[1].life == 23));
    let buried = g.put(0, 0, Zone::Graveyard);
    cast(&mut g, 1, "", vec![vec![Target::Player(1)]]);
    settle(&mut g);
    let Some(Decision::Choose { player: 0, choice: Choice::Pay { .. } }) = &g.decision else { panic!("asks to pay {{R}}: {:?}", g.decision) };
    g.players[0].pool = mana_pool("R");
    g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("R")), tapped: vec![] })).unwrap();
    settle(&mut g);
    cite!(["113.6m", "603.2"]; assert_eq!(g.obj(buried).zone, Zone::Gone));
    let fires = g.players[0].hand.iter().filter(|c| g.obj(**c).chars.name == "Punishing Fire").count();
    cite!(["400.7"]; assert!(fires == 2 && g.players[0].hand.contains(&fire)));
    // a gain of your own is not an opponent's
    let before = g.players[0].hand.len();
    g.put(0, 0, Zone::Graveyard);
    cast(&mut g, 1, "", vec![vec![Target::Player(0)]]);
    settle(&mut g);
    cite!(["603.2"]; case: "your own gain"; assert!(g.decision.is_none() && g.players[0].hand.len() == before));
}

#[test]
fn r113_6m_reach_of_branches_returns_when_a_forest_enters() {
    let forest = CardDef::new("Forest", "", "Basic Land — Forest", "", None).expect("forest");
    let mut g = start(vec![oracle("Reach of Branches"), forest]);
    let reach = g.put(0, 0, Zone::Graveyard);
    let land = g.put(0, 1, Zone::Hand);
    g.act(0, Move::PlayLand(land)).unwrap();
    settle(&mut g);
    let Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) = &g.decision else { panic!("may return: {:?}", g.decision) };
    g.act(0, Move::Choose(Answer::Yes)).unwrap();
    settle(&mut g);
    cite!(["113.6m"]; assert!(g.players[0].hand.iter().any(|c| g.obj(*c).chars.name == "Reach of Branches") && g.obj(reach).zone != Zone::Graveyard));
}

fn giant() -> CardDef { CardDef::new("Giant", "{5}{G}", "Creature — Giant", "", Some((6, 6))).expect("giant") }
fn eldrazi(cost: &str) -> CardDef { CardDef::new("Eldrazi", cost, "Creature — Eldrazi", "", Some((7, 7))).expect("eldrazi") }

/// Answer a "you may" of player 0.
fn may(g: &mut Game, yes: bool) {
    settle(g);
    let Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) = &g.decision else { panic!("a may: {:?}", g.decision) };
    g.act(0, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap();
}

#[test]
fn r113_6m_kozileks_return_is_exiled_from_the_graveyard_to_deal_five() {
    let mut g = start(vec![oracle("Kozilek's Return"), bear(), giant(), eldrazi("{7}"), eldrazi("{6}")]);
    let ret = g.put(0, 0, Zone::Graveyard);
    let bear = g.put(1, 1, Zone::Battlefield);
    let giant = g.put(0, 2, Zone::Battlefield);
    // mana value 6: no trigger
    cast(&mut g, 4, "CCCCCC", vec![]);
    settle(&mut g);
    cite!(["603.2"]; case: "mana value 6"; assert!(g.decision.is_none() && g.obj(ret).zone == Zone::Graveyard));
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cast(&mut g, 3, "CCCCCCC", vec![]);
    may(&mut g, true);
    settle(&mut g);
    cite!(["113.6m", "406.3"]; assert!(g.players[0].graveyard.iter().all(|c| g.obj(*c).chars.name != "Kozilek's Return") && g.obj(ret).zone != Zone::Graveyard));
    cite!(["120.3"]; assert!(!g.battlefield.contains(&bear) && g.obj(giant).damage == 5));
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["603.3"]; case: "the Eldrazi resolves after"; assert!(g.battlefield.iter().any(|o| g.obj(*o).chars.name == "Eldrazi" && g.obj(*o).damage == 0 && g.power(*o) == Some(7) && g.controller(*o) == 0)));
}

#[test]
fn r603_12_ugins_binding_returns_what_you_dont_control_when_you_exile_it() {
    let mut g = start(vec![oracle("Ugin's Binding"), bear(), eldrazi("{7}")]);
    g.put(0, 0, Zone::Graveyard);
    let theirs = g.put(1, 1, Zone::Battlefield);
    let mine = g.put(0, 1, Zone::Battlefield);
    cast(&mut g, 2, "CCCCCCC", vec![]);
    may(&mut g, true);
    settle(&mut g);
    while !g.stack.is_empty() && g.decision.is_none() { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["603.12"]; assert!(!g.battlefield.contains(&theirs) && g.players[1].hand.len() == 1));
    cite!(["603.12"]; case: "yours stays"; assert!(g.battlefield.contains(&mine)));
}

#[test]
fn r603_4_rekindled_flame_returns_if_an_opponent_has_no_cards_in_hand() {
    let forest = CardDef::new("Forest", "", "Basic Land — Forest", "", None).expect("forest");
    let mut g = Game::new(vec![oracle("Rekindled Flame"), forest], 2, 20);
    for p in 0..2 { for _ in 0..8 { g.put(p, 1, Zone::Library); } }
    let flame = g.put(0, 0, Zone::Graveyard);
    // player 1 plays the land they draw, and has none in hand at player 0's upkeep
    let turn = g.turn;
    while !(g.turn != turn && g.part == Part::PrecombatMain) { g.act(g.priority, Move::Pass).unwrap(); }
    let drawn = g.players[1].hand[0];
    g.act(1, Move::PlayLand(drawn)).unwrap();
    let turn = g.turn;
    while g.decision.is_none() && g.turn == turn || g.decision.is_none() && g.part != Part::Upkeep {
        if let Some(Decision::Attackers { .. }) = &g.decision { g.act(g.priority, Move::Attack(vec![])).unwrap(); } else { g.act(g.priority, Move::Pass).unwrap(); }
    }
    may(&mut g, true);
    settle(&mut g);
    cite!(["603.4"]; assert!(g.obj(flame).zone != Zone::Graveyard && g.players[0].hand.iter().any(|c| g.obj(*c).chars.name == "Rekindled Flame")));
}

/// Pass until the stack is empty, keeping each copy's targets and answering player 0's "may"s.
fn resolve_keeping(g: &mut Game, yes: bool) {
    loop {
        match &g.decision {
            Some(Decision::Choose { player, choice: Choice::Retarget { .. } }) => { let p = *player; g.act(p, Move::Choose(Answer::No)).unwrap(); }
            Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) => g.act(0, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap(),
            Some(other) => panic!("unexpected decision {other:?}"),
            None if g.stack.is_empty() => return,
            None => g.act(g.priority, Move::Pass).unwrap(),
        }
    }
}

fn ogre() -> CardDef { CardDef::new("Ogre", "{2}{R}", "Creature — Ogre", "", Some((3, 3))).expect("ogre") }

#[test]
fn r707_10_malicious_affliction_copies_itself_if_a_creature_died() {
    let mut g = start(vec![oracle("Malicious Affliction"), bear()]);
    let a = g.put(1, 1, Zone::Battlefield);
    let b = g.put(1, 1, Zone::Battlefield);
    let c = g.put(1, 1, Zone::Battlefield);
    // nothing died this turn: the trigger does nothing (603.4)
    cast(&mut g, 0, "BB", vec![vec![Target::Object(a)]]);
    settle(&mut g);
    cite!(["603.4"]; case: "nothing died: not asked"; assert!(g.decision.is_none()));
    resolve_keeping(&mut g, true);
    cite!(["603.4"]; case: "nothing died"; assert!(!g.battlefield.contains(&a) && g.battlefield.contains(&b) && g.battlefield.contains(&c)));
    // a died: the copy, with a new target
    cast(&mut g, 0, "BB", vec![vec![Target::Object(b)]]);
    settle(&mut g);
    let Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) = &g.decision else { panic!("may copy: {:?}", g.decision) };
    g.act(0, Move::Choose(Answer::Yes)).unwrap();
    let Some(Decision::Choose { player: 0, choice: Choice::Retarget { .. } }) = &g.decision else { panic!("a new target: {:?}", g.decision) };
    g.act(0, Move::Choose(Answer::Targets(vec![vec![Target::Object(c)]]))).unwrap();
    resolve_keeping(&mut g, true);
    cite!(["707.10", "707.10c"]; assert!(!g.battlefield.contains(&b) && !g.battlefield.contains(&c)));
}

#[test]
fn r707_10_photon_blast_barrage_is_copied_x_times() {
    let mut g = start(vec![oracle("Photon Blast Barrage"), ogre()]);
    let ogre = g.put(1, 1, Zone::Battlefield);
    let spell = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("RRRR");
    g.act(0, paid("RRRR", Move::WithX(2, Box::new(Move::Cast { card: spell, targets: vec![vec![Target::Object(ogre)]] })))).unwrap();
    settle(&mut g);
    resolve_keeping(&mut g, true);
    cite!(["107.3", "707.10"]; assert!(!g.battlefield.contains(&ogre)));
    cite!(["707.10"]; assert_eq!(g.players[0].graveyard.len(), 1));
}

#[test]
fn r707_10_lumarets_favor_copies_itself_if_you_gained_life() {
    let heal = CardDef::new("Heal", "{0}", "Instant", "You gain 1 life.", None).expect("heal");
    let mut g = start(vec![oracle("Lumaret's Favor"), bear(), heal]);
    let bear = g.put(0, 1, Zone::Battlefield);
    cast(&mut g, 0, "GG", vec![vec![Target::Object(bear)]]);
    resolve_keeping(&mut g, true);
    cite!(["603.4"]; case: "no life gained"; assert_eq!((g.power(bear), g.toughness(bear)), (Some(4), Some(6))));
    cast(&mut g, 2, "", vec![]);
    resolve_keeping(&mut g, true);
    cast(&mut g, 0, "GG", vec![vec![Target::Object(bear)]]);
    resolve_keeping(&mut g, true);
    cite!(["707.10"]; case: "after a life gain"; assert_eq!((g.power(bear), g.toughness(bear)), (Some(8), Some(14))));
}

#[test]
fn r707_10_bygone_marvels_copies_itself_twice_with_eight_permanent_cards() {
    let mut g = start(vec![oracle("Bygone Marvels"), bear()]);
    let buried: Vec<ObjId> = (0..8).map(|_| g.put(0, 1, Zone::Graveyard)).collect();
    let spell = cast(&mut g, 0, "GG", vec![vec![Target::Object(buried[0])]]);
    settle(&mut g);
    for new in [buried[1], buried[2]] {
        let Some(Decision::Choose { player: 0, choice: Choice::Retarget { .. } }) = &g.decision else { panic!("a new target: {:?}", g.decision) };
        g.act(0, Move::Choose(Answer::Targets(vec![vec![Target::Object(new)]]))).unwrap();
    }
    resolve_keeping(&mut g, true);
    cite!(["707.10", "707.10c"]; assert_eq!(g.players[0].hand.len(), 3));
    cite!(["707.10"]; case: "the card itself is exiled"; assert!(g.exile.iter().any(|c| g.obj(*c).chars.name == "Bygone Marvels") && g.obj(spell).zone != Zone::Hand));
}

#[test]
fn r707_10_bygone_marvels_is_not_copied_with_seven() {
    let mut g = start(vec![oracle("Bygone Marvels"), bear()]);
    let buried: Vec<ObjId> = (0..7).map(|_| g.put(0, 1, Zone::Graveyard)).collect();
    cast(&mut g, 0, "GG", vec![vec![Target::Object(buried[0])]]);
    settle(&mut g);
    cite!(["603.4"]; assert!(g.decision.is_none()));
    resolve_keeping(&mut g, true);
    cite!(["603.4"]; assert_eq!(g.players[0].hand.len(), 1));
}

#[test]
fn r707_10_sage_of_the_skies_copied_is_a_token() {
    let heal = CardDef::new("Heal", "{0}", "Instant", "You gain 1 life.", None).expect("heal");
    let mut g = start(vec![oracle("Sage of the Skies"), heal]);
    cast(&mut g, 0, "WWW", vec![]);
    resolve_keeping(&mut g, true);
    let sages = |g: &Game| g.battlefield.iter().filter(|o| g.obj(**o).chars.name == "Sage of the Skies").count();
    cite!(["603.4"]; case: "first spell"; assert_eq!(sages(&g), 1));
    cast(&mut g, 1, "", vec![]);
    resolve_keeping(&mut g, true);
    cast(&mut g, 0, "WWW", vec![]);
    resolve_keeping(&mut g, true);
    cite!(["707.10f"]; assert_eq!(sages(&g), 3));
    cite!(["707.10f"]; assert_eq!(g.battlefield.iter().filter(|o| g.obj(**o).chars.name == "Sage of the Skies" && g.obj(**o).card.is_none()).count(), 1));
}
