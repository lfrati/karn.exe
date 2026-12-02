//! Encore (702.141a): "[Cost], Exile this card from your graveyard: For each opponent, create
//! a token that's a copy of this card that attacks that opponent this turn if able. The tokens
//! gain haste. Sacrifice them at the beginning of the next end step. Activate only as a
//! sorcery." Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::Decision;
use game::{Game, Move, ObjId, Target, Zone};

const PILFERER: usize = 0;
const MOUNTAIN: usize = 1;

/// Impulsive Pilferer ("When this creature dies, create a Treasure token. Encore {3}{R}") and
/// Mountain, in a game of `players`.
fn setup(players: usize) -> Game {
    let defs: Vec<_> = ["Impulsive Pilferer", "Mountain"].into_iter().map(oracle).collect();
    let mut g = Game::new(defs, players, 20);
    for p in 0..players { for _ in 0..5 { g.put(p, MOUNTAIN, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn resolve(g: &mut Game) { for _ in 0..g.players.len() { g.act(g.priority, Move::Pass).unwrap(); } }
fn tokens(g: &Game) -> Vec<ObjId> {
    let mut out: Vec<ObjId> = g.battlefield.iter().copied().filter(|o| g.obj(*o).card.is_none() && g.has(*o, "Encore")).collect();
    out.sort();
    out
}
/// Activates the encore of the Pilferer in player 0's graveyard and resolves it.
fn encore(g: &mut Game) -> ObjId {
    let card = g.put(0, PILFERER, Zone::Graveyard);
    g.players[0].pool = mana_pool("CCCR");
    // the encore ability: the card's one activated ability
    let ability = g.abilities(card).iter().position(|a| matches!(&**a, ir::Ability::Activated { .. })).expect("encore");
    g.act(0, paid("CCCR", Move::Activate { source: card, ability, targets: vec![], paying: vec![] })).unwrap();
    resolve(g);
    card
}
fn to_attackers(g: &mut Game) {
    while !matches!(g.decision, Some(Decision::Attackers { .. })) { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Impulsive Pilferer", "Briarblade Adept", "Kinsbaile Courier", "Fin-Clade Fugitives", "Trove Tracker"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_141a_a_hasty_token_copy_for_each_opponent_from_the_exiled_card() {
    let mut g = setup(3);
    let card = encore(&mut g);
    let made = tokens(&g);
    cite!(["702.141a"]; assert_eq!(made.len(), 2));
    cite!(["702.141a"]; assert_eq!(g.obj(card).zone, Zone::Gone));
    cite!(["702.141a", "707.2"]; assert!(made.iter().all(|t| g.has(*t, "Haste") && g.power(*t) == Some(1))));
}

#[test]
fn r702_141a_each_token_must_attack_the_opponent_it_was_made_for() {
    let mut g = setup(3);
    encore(&mut g);
    let made = tokens(&g);
    to_attackers(&mut g);
    let attack = |g: &Game, pairs: &[(ObjId, usize)]| g.clone().act(0, Move::Attack(pairs.iter().map(|(t, p)| (*t, Target::Player(*p))).collect()));
    cite!(["702.141a", "508.1d"]; refused("Impulsive Pilferer attacks if able (508.1d)"): attack(&g, &[]));
    // made for players 1 and 2, in turn order: the other way round obeys neither requirement
    cite!(["702.141a", "508.1d"]; refused("Impulsive Pilferer attacks what an effect says it attacks if able (508.1d)"): attack(&g, &[(made[0], 2), (made[1], 1)]));
    cite!(["702.141a", "508.1d"]; assert!(attack(&g, &[(made[0], 1), (made[1], 2)]).is_ok()));
}

#[test]
fn r702_141a_the_tokens_are_sacrificed_at_the_beginning_of_the_next_end_step() {
    let mut g = setup(2);
    encore(&mut g);
    let made = tokens(&g);
    cite!(["702.141a"]; assert_eq!(made.len(), 1));
    to_attackers(&mut g);
    g.act(0, Move::Attack(vec![(made[0], Target::Player(1))])).unwrap();
    while g.part != ir::Part::End || !g.stack.is_empty() || g.decision.is_some() {
        match g.decision {
            Some(Decision::Blockers { player }) => g.act(player, Move::Block(vec![])).unwrap(),
            _ => g.act(g.priority, Move::Pass).unwrap(),
        }
        if g.part == ir::Part::Cleanup { break }
    }
    cite!(["702.141a"]; assert_eq!(g.players[1].life, 19));
    cite!(["702.141a", "701.21a"]; assert!(tokens(&g).is_empty()));
}
