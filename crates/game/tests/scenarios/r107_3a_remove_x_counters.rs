//! "Remove X <kind> counters from this permanent" in an activation cost: X is announced as the
//! ability is activated (107.3a, 602.2b), the cost removes that many counters, and the effect
//! reads the same X. More counters than the permanent has can't be removed (118.3). Every card
//! is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Skullmane Baku", "Talon of Pain", "Calciform Pools", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn with_counters(t: &mut T, name: &str, kind: &str, n: u32) -> ObjId {
    let o = t.find_in_battlefield(name);
    t.g.put_counters(o, kind, n);
    o
}

// Rules: 107.3a, 602.2b, 118.3
// Given: player 0's Skullmane Baku with three ki counters ("{1}, {T}, Remove X ki counters from
// this creature: Target creature gets -X/-X until end of turn."); player 1's Hill Giant (3/3).
// When: they activate it with X = 2, and then, on another board, with X = 4.
// Expect: X = 2 leaves one ki counter and the Giant a 1/1; X = 4 is more counters than the Baku
// has and can't be paid.
#[test]
fn r107_3a_skullmane_baku_removes_x_ki_counters_for_minus_x() {
    let board = || {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Skullmane Baku"]).battlefield(1, &["Hill Giant"]).build();
        let baku = with_counters(&mut t, "Skullmane Baku", "ki", 3);
        let giant = t.find_in_battlefield("Hill Giant");
        (t, baku, giant)
    };
    let (mut t, baku, giant) = board();
    t.g.players[0].pool = mana_pool("C");
    t.g.act(0, Move::WithX(2, Box::new(paid("C", Move::Activate { source: baku, ability: 1, targets: vec![vec![Target::Object(giant)]], paying: vec![] })))).unwrap();
    cite!(["107.3a", "602.2b"]; assert_eq!(t.g.counters(baku).get("ki").copied(), Some(1), "the cost is paid as it is activated"));
    t.resolve();
    cite!(["107.3a"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(1), Some(1))));

    let (mut t, baku, giant) = board();
    t.g.players[0].pool = mana_pool("C");
    cite!(["118.3"]; refused("Skullmane Baku can't have 4 ki counters removed to pay this cost"): t.g.act(0, Move::WithX(4, Box::new(paid("C", Move::Activate { source: baku, ability: 1, targets: vec![vec![Target::Object(giant)]], paying: vec![] })))));
    cite!(["118.3"]; assert_eq!(t.g.counters(baku).get("ki").copied(), Some(3)));
}

// Rules: 107.3a, 602.2b
// Given: player 0's Talon of Pain with two charge counters ("{X}, {T}, Remove X charge counters
// from this artifact: It deals X damage to any target.").
// When: they activate it with X = 2, paying {2}, targeting player 1.
// Expect: no charge counters are left and player 1 is at 18.
#[test]
fn r107_3a_talon_of_pain_pays_x_mana_and_removes_x_counters() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Talon of Pain"]).build();
    let talon = with_counters(&mut t, "Talon of Pain", "charge", 2);
    t.g.players[0].pool = mana_pool("CC");
    t.g.act(0, Move::WithX(2, Box::new(paid("CC", Move::Activate { source: talon, ability: 1, targets: vec![vec![Target::Player(1)]], paying: vec![] })))).unwrap();
    cite!(["107.3a"]; assert_eq!(t.g.counters(talon).get("charge").copied().unwrap_or(0), 0));
    t.resolve();
    t.expect().rules(["107.3a", "120.3"]).life(1, 18).check();
}
