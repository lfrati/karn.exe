//! "Any opponent may sacrifice a creature of their choice. If a player does, …": the offer goes
//! to each of those players in turn order (101.4) until one of them takes it; the players after
//! are not asked, and what follows "If a player does" happens once one did.
use crate::support::*;

/// Pass until a player is asked whether they will, declaring no attackers or blockers.
fn to_may(t: &mut T) -> usize {
    for _ in 0..2000 {
        match t.g.decision.clone() {
            Some(Decision::Choose { player, choice: Choice::May { .. } }) => return player,
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("no player was offered the choice");
}

/// Player 0's Desecration Demon; players 1 and 2 each control Grizzly Bears.
fn demon() -> T {
    Board::new(3).fill(10).battlefield(0, &["Desecration Demon"]).battlefield(1, &["Grizzly Bears"]).battlefield(2, &["Grizzly Bears"]).build()
}

// Rules: 101.4
// Given: player 0's Desecration Demon; players 1 and 2 each control Grizzly Bears.
// When: player 0's combat begins, and player 1 sacrifices their Bears.
// Expect: player 2 is never asked; the Demon is tapped and gets a +1/+1 counter.
#[test]
fn r101_4_the_first_opponent_who_sacrifices_is_the_only_one() {
    let mut t = demon();
    let first = to_may(&mut t);
    cite!(["101.4"]; assert_eq!(first, 1, "the first opponent in turn order is asked first"));
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    t.g.act(1, Move::Choose(Answer::Yes)).unwrap();
    if matches!(t.g.decision, Some(Decision::Choose { player: 1, choice: Choice::Objects { .. } })) {
        t.g.act(1, Move::Choose(Answer::Objects(vec![bears]))).unwrap();
    }
    cite!(["101.4"]; assert!(!matches!(t.g.decision, Some(Decision::Choose { player: 2, choice: Choice::May { .. } })), "player 2 is not asked: {:?}", t.g.decision));
    let demon = t.find_in_battlefield("Desecration Demon");
    cite!(["101.4"]; assert!(t.g.obj(demon).tapped && t.g.power(demon) == Some(7)));
    t.expect().rules(["101.4"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(2, Zone::Graveyard, &[]).check();
}

// Rules: 101.4
// Given: player 0's Desecration Demon; players 1 and 2 each control Grizzly Bears.
// When: player 0's combat begins, and both opponents decline in turn.
// Expect: player 2 is asked after player 1 declines; no one sacrifices, and the Demon stays
// untapped with no counter.
#[test]
fn r101_4_each_opponent_is_asked_in_turn_until_one_does() {
    let mut t = demon();
    assert_eq!(to_may(&mut t), 1);
    t.g.act(1, Move::Choose(Answer::No)).unwrap();
    cite!(["101.4"]; assert!(matches!(t.g.decision, Some(Decision::Choose { player: 2, choice: Choice::May { .. } })), "{:?}", t.g.decision));
    t.g.act(2, Move::Choose(Answer::No)).unwrap();
    let demon = t.find_in_battlefield("Desecration Demon");
    cite!(["101.4"]; assert!(!t.g.obj(demon).tapped && t.g.power(demon) == Some(6)));
}
