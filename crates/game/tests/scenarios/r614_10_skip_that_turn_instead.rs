//! "If you would begin your turn while this artifact is tapped, you may skip that turn instead.
//! If you do, untap this artifact." (Time Vault): a replacement of a turn's beginning (614.10),
//! its player choosing before the turn begins whether to apply it (616.1).
use crate::support::*;
use game::legal::Asked;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Time Vault"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 1's turn ends; player 0's would begin.
fn to_next_turn(t: &mut T) {
    for _ in 0..200 {
        match t.asked() {
            Some((0, Asked::Select { .. })) => return,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((p, Asked::Attackers(_))) => { t.g.act(p, Move::Attack(vec![])).unwrap(); }
            other => panic!("unexpected question {other:?}"),
        }
        if t.g.active == 0 { return; }
    }
    panic!("player 1's turn never ended");
}

fn board(tapped: bool) -> T {
    let board = Board::new(2).fill(10).active(1).at(Part::End);
    if tapped { board.tapped(0, &["Time Vault"]).build() } else { board.battlefield(0, &["Time Vault"]).build() }
}

// Rules: 614.10, 616.1
// Given: player 0's tapped Time Vault; player 1's turn.
// When: player 1's turn ends and player 0 skips their turn.
// Expect: they are asked before it begins; the Vault untaps and player 1 takes the next turn.
#[test]
fn r614_10_time_vault_skips_its_controllers_turn_and_untaps() {
    let mut t = board(true);
    let vault = t.find_in_battlefield("Time Vault");
    let turn = t.g.turn;
    to_next_turn(&mut t);
    let Some((0, Asked::Select { among, min, max })) = t.asked() else { panic!("expected the choice to skip, got {:?}", t.asked()) };
    cite!(["616.1"]; assert_eq!((among, min, max), (vec![vault], 0, 1)));
    t.answer(0, Answer::Objects(vec![vault])).unwrap();
    t.expect().rules(["614.10"]).holds(|g| g.active == 1 && g.turn == turn + 1, "player 1 takes the next turn")
        .holds(|g| !g.obj(vault).tapped, "the Vault untapped").check();
}

// Rules: 614.10, 502.3
// Given: player 0's tapped Time Vault; player 1's turn.
// When: player 0 declines to skip.
// Expect: player 0's turn begins; the Vault stays tapped through their untap step.
#[test]
fn r614_10_time_vault_declined_the_turn_begins() {
    let mut t = board(true);
    let vault = t.find_in_battlefield("Time Vault");
    to_next_turn(&mut t);
    t.answer(0, Answer::Objects(vec![])).unwrap();
    t.expect().rules(["614.10", "502.3"]).holds(|g| g.active == 0, "player 0's turn began")
        .holds(|g| g.obj(vault).tapped, "the Vault doesn't untap during its controller's untap step").check();
}

// Rules: 614.10
// Given: player 0's untapped Time Vault.
// When: player 1's turn ends.
// Expect: nothing is asked: player 0's turn begins.
#[test]
fn r614_10_untapped_time_vault_offers_no_skip() {
    let mut t = board(false);
    to_next_turn(&mut t);
    t.expect().rules(["614.10"]).holds(|g| g.active == 0, "player 0's turn began").check();
}
