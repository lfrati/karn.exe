//! Mimeofacture: "Choose target permanent an opponent controls. Search that player's library
//! for a card with the same name and put it onto the battlefield under your control. Then that
//! player shuffles." The search is of the target's controller's library (701.23a), for cards
//! named as that permanent is (201.4).
use crate::support::{cite, oracle, paid};
use game::state::{Answer, Choice, Decision};
use game::{Game, Move, Target, Zone};

#[test]
fn r701_23a_mimeofacture_finds_a_card_named_as_the_target_in_its_controllers_library() {
    let mut g = Game::new(vec![oracle("Mimeofacture"), oracle("Grizzly Bears"), oracle("Ornithopter"), oracle("Island")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 3, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let bears = g.put(1, 1, Zone::Battlefield);
    let wanted = g.put(1, 1, Zone::Library);
    let other = g.put(1, 2, Zone::Library);
    let mine = g.put(0, 1, Zone::Library);
    let spell = g.put(0, 0, Zone::Hand);
    g.players[0].pool.colors = [0, 4, 0, 0, 0];
    g.act(0, paid("UUUU", Move::Cast { card: spell, targets: vec![vec![Target::Object(bears)]] })).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    let Some(Decision::Choose { player: 0, choice: Choice::Search { cards, among, .. } }) = g.decision.clone() else { panic!("the search: {:?}", g.decision) };
    cite!(["701.23a"]; assert!(cards.contains(&wanted) && cards.contains(&other) && !cards.contains(&mine), "that player's library: {cards:?}"));
    cite!(["201.4"]; assert_eq!(among, vec![wanted], "only a card with the target's name"));
    g.act(0, Move::Choose(Answer::Objects(vec![wanted]))).unwrap();
    let found = g.battlefield.iter().copied().find(|o| *o != bears && g.obj(*o).chars.name == "Grizzly Bears").expect("the found card is on the battlefield");
    cite!(["701.23a"]; assert_eq!(g.obj(found).controller, 0, "under your control"));
    assert_eq!(g.obj(bears).controller, 1);
    assert_eq!(g.players[1].library.len(), 4);
}
