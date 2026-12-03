//! "When this card is put into your graveyard from your library" (Narcomoeba, Creeping Chill,
//! Gaea's Blessing) and "… into a graveyard from anywhere" (Kozilek, Butcher of Truth) can't
//! trigger from the battlefield: they function in the graveyard the card was put into (113.6k),
//! and may move it out of there (113.6m). "Whenever one or more creature cards are put into
//! your graveyard from your library" (Sidisi, Brood Tyrant, Hedge Shredder, Devourer of Memory,
//! Pedantic Learning) watches for that zone change of other cards.
use crate::support::{cite, mana_pool, oracle};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::Part;

fn bear() -> CardDef { CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).expect("bear") }
fn forest() -> CardDef { CardDef::new("Forest", "", "Basic Land — Forest", "", None).expect("forest") }
fn trinket() -> CardDef { CardDef::new("Trinket", "{1}", "Artifact", "", None).expect("trinket") }
fn mill(n: usize) -> CardDef {
    let text = ["Mill a card.", "Mill two cards.", "Mill three cards."][n - 1];
    CardDef::new("Mill", "{0}", "Sorcery", text, None).expect("mill")
}

/// Player 0 in their precombat main phase, each library of five Trinkets (the definition after
/// `defs`, then a Mill of `milled` cards), with `top` put on player 0's library above them.
fn start(defs: Vec<CardDef>, top: &[usize], milled: usize) -> Game {
    let n = defs.len();
    let mut defs = defs;
    defs.push(trinket());
    defs.push(mill(milled));
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, n, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    for card in top { g.put(0, *card, Zone::Library); }
    g
}

/// Player 0 casts the Mill (the last definition) and everything resolves, but a decision.
fn cast_mill(g: &mut Game) {
    let card = g.put(0, g.defs.len() - 1, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![] }).unwrap();
    settle(g);
}

/// Pass priority until the stack is empty or a decision is pending; cards milled together are
/// kept in the order offered (404.3).
fn settle(g: &mut Game) {
    loop {
        if let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = g.decision.clone() {
            g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
            continue;
        }
        if g.decision.is_some() || g.stack.is_empty() { break; }
        g.act(g.priority, Move::Pass).unwrap();
    }
}

fn may(g: &mut Game, yes: bool) {
    let Some(Decision::Choose { player: 0, choice: Choice::May { .. } }) = &g.decision else { panic!("a may: {:?}", g.decision) };
    g.act(0, Move::Choose(if yes { Answer::Yes } else { Answer::No })).unwrap();
    settle(g);
}

fn named(g: &Game, zone: &[ObjId], name: &str) -> usize { zone.iter().filter(|o| g.obj(**o).chars.name == name).count() }

#[test]
fn r113_6k_narcomoeba_milled_may_be_put_onto_the_battlefield() {
    let mut g = start(vec![oracle("Narcomoeba")], &[0], 1);
    cast_mill(&mut g);
    may(&mut g, true);
    cite!(["113.6k", "603.6c"]; assert_eq!(named(&g, &g.battlefield, "Narcomoeba"), 1));
    cite!(["113.6m"]; assert_eq!(named(&g, &g.players[0].graveyard, "Narcomoeba"), 0));
}

#[test]
fn r603_2_narcomoeba_from_elsewhere_does_not_trigger() {
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target creature.", None).expect("unmake");
    let discard = CardDef::new("Discard", "{0}", "Sorcery", "Discard a card.", None).expect("discard");
    let mut g = start(vec![oracle("Narcomoeba"), unmake, discard], &[], 1);
    let moeba = g.put(0, 0, Zone::Battlefield);
    let spell = g.put(0, 1, Zone::Hand);
    g.act(0, Move::Cast { card: spell, targets: vec![vec![Target::Object(moeba)]] }).unwrap();
    settle(&mut g);
    cite!(["603.2"]; case: "died"; assert!(g.decision.is_none() && named(&g, &g.players[0].graveyard, "Narcomoeba") == 1));
    g.put(0, 0, Zone::Hand);
    let spell = g.put(0, 2, Zone::Hand);
    g.act(0, Move::Cast { card: spell, targets: vec![] }).unwrap();
    settle(&mut g);
    if let Some(Decision::Choose { choice: Choice::Objects { among, .. }, .. }) = g.decision.clone() {
        let moeba = among.into_iter().find(|o| g.obj(*o).chars.name == "Narcomoeba").expect("the Narcomoeba in hand");
        g.act(0, Move::Choose(Answer::Objects(vec![moeba]))).unwrap();
        settle(&mut g);
    }
    cite!(["603.2"]; case: "discarded"; assert!(g.decision.is_none() && named(&g, &g.players[0].graveyard, "Narcomoeba") == 2));
}

#[test]
fn r113_6m_creeping_chill_milled_exiles_itself_to_drain() {
    let mut g = start(vec![oracle("Creeping Chill")], &[0], 1);
    cast_mill(&mut g);
    may(&mut g, true);
    cite!(["113.6k", "120.3a"]; assert_eq!((g.players[0].life, g.players[1].life), (23, 17)));
    cite!(["113.6m"]; assert_eq!(named(&g, &g.exile, "Creeping Chill"), 1));
}

#[test]
fn r113_6m_creeping_chill_declined_stays_and_does_nothing() {
    let mut g = start(vec![oracle("Creeping Chill")], &[0], 1);
    cast_mill(&mut g);
    may(&mut g, false);
    cite!(["603.5"]; assert_eq!((g.players[0].life, g.players[1].life), (20, 20)));
    assert_eq!(named(&g, &g.players[0].graveyard, "Creeping Chill"), 1);
}

#[test]
fn r113_6k_gaeas_blessing_milled_shuffles_the_graveyard_back() {
    let mut g = start(vec![oracle("Gaea's Blessing"), bear()], &[0], 1);
    g.put(0, 1, Zone::Graveyard);
    let library = g.players[0].library.len();
    cast_mill(&mut g);
    // the Mill, put into the graveyard as it finished resolving (608.2n), the Bear and the Blessing
    cite!(["113.6k", "701.24a"]; assert!(g.players[0].graveyard.is_empty()));
    cite!(["113.6k", "608.2n"]; assert_eq!(g.players[0].library.len(), library + 2));
}

#[test]
fn r603_6c_kozilek_put_into_a_graveyard_from_anywhere_shuffles_it_back() {
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target creature.", None).expect("unmake");
    let mut g = start(vec![oracle("Kozilek, Butcher of Truth"), bear(), unmake], &[], 1);
    let kozilek = g.put(0, 0, Zone::Battlefield);
    g.put(0, 1, Zone::Graveyard);
    let library = g.players[0].library.len();
    let spell = g.put(0, 2, Zone::Hand);
    g.act(0, Move::Cast { card: spell, targets: vec![vec![Target::Object(kozilek)]] }).unwrap();
    settle(&mut g);
    // Kozilek, the Bear and Unmake
    cite!(["603.6c", "113.6k"]; assert!(g.players[0].graveyard.is_empty() && g.players[0].library.len() == library + 3));
    // and from the library: milled
    let mut g = start(vec![oracle("Kozilek, Butcher of Truth")], &[0], 1);
    let library = g.players[0].library.len();
    cast_mill(&mut g);
    cite!(["603.6c"]; case: "milled"; assert!(g.players[0].graveyard.is_empty() && g.players[0].library.len() == library + 1));
}

#[test]
fn r603_2c_sidisi_makes_one_zombie_for_creature_cards_milled_together() {
    let mut g = start(vec![oracle("Sidisi, Brood Tyrant"), bear()], &[1, 1], 3);
    g.put(0, 0, Zone::Battlefield);
    cast_mill(&mut g);
    let zombies = |g: &Game| g.battlefield.iter().filter(|o| g.obj(**o).card.is_none()).count();
    cite!(["603.2c"]; assert_eq!(zombies(&g), 1));
    // a mill of no creature card makes none
    cast_mill(&mut g);
    cite!(["603.2"]; case: "Trinkets"; assert_eq!(zombies(&g), 1));
}

#[test]
fn r603_2c_hedge_shredder_puts_the_milled_lands_onto_the_battlefield_tapped() {
    let mut g = start(vec![oracle("Hedge Shredder"), forest()], &[1, 1], 3);
    g.put(0, 0, Zone::Battlefield);
    cast_mill(&mut g);
    let forests: Vec<ObjId> = g.battlefield.iter().copied().filter(|o| g.obj(*o).chars.name == "Forest").collect();
    cite!(["603.2c", "603.10"]; assert!(forests.len() == 2 && forests.iter().all(|o| g.obj(*o).tapped && g.controller(*o) == 0)));
    cite!(["603.2c"]; case: "not the Trinket"; assert_eq!(named(&g, &g.players[0].graveyard, "Trinket"), 1));
}

#[test]
fn r603_2c_devourer_of_memory_grows_once_per_mill() {
    let mut g = start(vec![oracle("Devourer of Memory")], &[], 2);
    let devourer = g.put(0, 0, Zone::Battlefield);
    cast_mill(&mut g);
    // a 2/1: +1/+0 once for both cards
    cite!(["603.2c", "613.4c"]; assert_eq!(g.power(devourer), Some(3)));
}

#[test]
fn r603_2_pedantic_learning_pays_to_draw_for_a_land_milled() {
    let mut g = start(vec![oracle("Pedantic Learning"), forest()], &[1], 1);
    g.put(0, 0, Zone::Battlefield);
    let hand = g.players[0].hand.len();
    cast_mill(&mut g);
    let Some(Decision::Choose { player: 0, choice: Choice::Pay { .. } }) = &g.decision else { panic!("asks to pay {{1}}: {:?}", g.decision) };
    g.players[0].pool = mana_pool("C");
    g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("C")), tapped: vec![] })).unwrap();
    settle(&mut g);
    cite!(["603.2", "121.1"]; assert_eq!(g.players[0].hand.len(), hand + 1));
}
