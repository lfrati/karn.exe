//! "Counter target spell unless its controller pays {1} and 1 life" (Mundungu): one payment
//! of both, offered to the spell's controller, who pays all of it or none (118.12a, 119.4).
use crate::support::{cite, oracle, mana_pool, paid};
use game::{Game, Move, Target, Zone};
use game::state::{Answer, Choice, Decision};

/// Player 1's Lightning Bolt at player 0 on the stack, and Mundungu's counter of it about to
/// resolve.
fn countering() -> (Game, game::ObjId) {
    let mut g = Game::new(vec![oracle("Mundungu"), oracle("Lightning Bolt")], 2, 20);
    let mundungu = g.put(0, 0, Zone::Battlefield);
    g.active = 1; g.priority = 1;
    let bolt = g.put(1, 1, Zone::Hand);
    g.players[1].pool = mana_pool("R");
    g.act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Player(0)]] })).unwrap();
    let spell = *g.stack.last().unwrap();
    g.act(1, Move::Pass).unwrap();
    g.act(0, Move::Activate { source: mundungu, ability: 0, targets: vec![vec![Target::Object(spell)]], paying: vec![] }).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    (g, spell)
}

#[test]
fn r118_12a_mundungu_asks_for_one_mana_and_one_life_together() {
    let (g, spell) = countering();
    let Some(Decision::Choose { player: 1, choice: Choice::Pay { cost, life, .. } }) = &g.decision else { panic!("{:?}", g.decision) };
    cite!(["118.12a"]; assert_eq!((cost.0.clone(), *life), (vec![ir::mana::ManaSymbol::Generic(1)], 1)));

    // declined: the spell is countered, and nobody pays or loses life
    let mut declined = g.clone();
    declined.act(1, Move::Choose(Answer::No)).unwrap();
    cite!(["701.6a"]; assert!(declined.stack.is_empty()));
    cite!(["118.12a"]; assert_eq!((declined.players[0].life, declined.players[1].life), (20, 20)));

    // paid: one mana and one life, and Lightning Bolt resolves
    let mut g = g;
    g.players[1].pool = mana_pool("C");
    g.act(1, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("C")), tapped: vec![] })).unwrap();
    cite!(["118.12a", "119.4"]; assert_eq!((g.stack.clone(), g.players[1].life), (vec![spell], 19)));
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["118.12a"]; assert_eq!(g.players[0].life, 17));
}
