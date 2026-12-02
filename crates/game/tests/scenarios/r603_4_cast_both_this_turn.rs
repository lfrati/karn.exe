//! "At the beginning of each end step, if you've cast both a creature spell and a noncreature
//! spell this turn, create a Clue token, a Food token, and a Treasure token." (Fae Offering):
//! an intervening "if" (603.4) asking that each of the two kinds was cast this turn.
use crate::support::{cite, oracle, oracle_read, paid};
use game::{Game, Move, Target, Zone};
use ir::Part;

fn pass_until_empty(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

/// The tokens Fae Offering made, after player 0's turn in which these were cast.
fn offering(creature: bool, shock: bool) -> usize {
    let mut g = Game::new(vec![oracle("Fae Offering"), oracle_read("Grizzly Bears"), oracle_read("Shock"), oracle_read("Island")], 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, 3, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let turn = g.turn;
    g.put(0, 0, Zone::Battlefield);
    if creature {
        let bears = g.put(0, 1, Zone::Hand);
        g.players[0].pool.colors = [0, 0, 0, 0, 2];
        g.act(0, paid("GG", Move::Cast { card: bears, targets: vec![] })).unwrap();
        pass_until_empty(&mut g);
    }
    if shock {
        let card = g.put(0, 2, Zone::Hand);
        g.players[0].pool.colors = [0, 0, 0, 1, 0];
        g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Player(1)]] })).unwrap();
        pass_until_empty(&mut g);
    }
    while !(g.turn == turn && g.part == Part::End) { g.act(g.priority, Move::Pass).unwrap(); }
    pass_until_empty(&mut g);
    g.battlefield.iter().filter(|o| ["Clue Token", "Food Token", "Treasure Token"].contains(&g.obj(**o).chars.name.as_str())).count()
}

#[test]
fn r603_4_fae_offering_needs_both_a_creature_and_a_noncreature_spell() {
    cite!(["603.4"]; assert_eq!(offering(true, true), 3));
    cite!(["603.4"]; assert_eq!(offering(true, false), 0));
    cite!(["603.4"]; assert_eq!(offering(false, true), 0));
}
