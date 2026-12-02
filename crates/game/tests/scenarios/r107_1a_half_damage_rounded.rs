//! "half X damage, rounded down, to any target, and half X damage, rounded up, to you"
//! (Banshee), "X damage to target opponent or planeswalker and half X damage, rounded up, to
//! you" (Eternal Flame): each half rounded as its own text says (107.1a).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{Game, Move, Target, Zone};

fn main_phase(g: &mut Game) {
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
}

#[test]
fn r107_1a_banshee_rounds_the_targets_half_down_and_yours_up() {
    for (x, to_target, to_you) in [(5u32, 2, 3), (1, 0, 1), (4, 2, 2)] {
        let mut g = Game::new(vec![oracle("Banshee"), oracle("Island")], 2, 20);
        for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
        main_phase(&mut g);
        let banshee = g.put(0, 0, Zone::Battlefield);
        let units = "C".repeat(x as usize);
        g.players[0].pool = mana_pool(&units);
        g.act(0, paid(&units, Move::WithX(x, Box::new(Move::Activate { source: banshee, ability: 0, targets: vec![vec![Target::Player(1)]], paying: vec![] })))).unwrap();
        for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
        cite!(["107.1a"]; case: format!("X={x}"); assert_eq!((g.players[1].life, g.players[0].life), (20 - to_target, 20 - to_you)));
    }
}

#[test]
fn r107_1a_eternal_flame_deals_you_half_rounded_up() {
    let mut g = Game::new(vec![oracle("Eternal Flame"), oracle("Mountain")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    main_phase(&mut g);
    for _ in 0..3 { g.put(0, 1, Zone::Battlefield); }
    let flame = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("CCRR");
    g.act(0, paid("CCRR", Move::Cast { card: flame, targets: vec![vec![Target::Player(1)]] })).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    cite!(["107.1a"]; assert_eq!((g.players[1].life, g.players[0].life), (17, 18)));
}
