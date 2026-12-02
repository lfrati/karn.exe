//! "The monarch" names a player: the one who has the monarch designation now, if anyone does
//! (725.1). Every card is read from its Oracle text.
use crate::support::*;
use game::state::Decision;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Azure Fleet Admiral", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's Azure Fleet Admiral attacks player 1, who controls Grizzly Bears; then, with
/// `monarch` the monarch, blockers are to be declared.
fn admiral_attacks(monarch: Option<usize>) -> (T, ObjId, ObjId) {
    let mut t = Board::new(2).battlefield(0, &["Azure Fleet Admiral"]).battlefield(1, &["Grizzly Bears"]).fill(10).build();
    let (admiral, bears) = (t.find_in_battlefield("Azure Fleet Admiral"), t.find_in_battlefield("Grizzly Bears"));
    for _ in 0..200 {
        match t.g.decision.clone() {
            Some(Decision::Attackers { player: 0 }) => { t.g.act(0, Move::Attack(vec![(admiral, Target::Player(1))])).unwrap(); }
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            // set now: as the Admiral entered, its controller became the monarch
            Some(Decision::Blockers { .. }) => { t.g.monarch = monarch; return (t, admiral, bears); }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    panic!("never reached a declare blockers step");
}

// Rules: 725.1, 509.1b
// Given: player 0's Azure Fleet Admiral ("This creature can't be blocked by creatures the
// monarch controls.") attacks player 1, who controls Grizzly Bears.
// When: player 1 is the monarch, player 0 is, or no one is, and player 1 blocks with the Bears.
// Expect: the block is refused only while player 1 is the monarch.
#[test]
fn r725_1_azure_fleet_admiral_cant_be_blocked_by_the_monarchs_creatures() {
    let (t, admiral, bears) = admiral_attacks(Some(1));
    cite!(["725.1", "509.1b"]; refused("Grizzly Bears can't block Azure Fleet Admiral: Azure Fleet Admiral says it can't, or not that way (509.1b)"):
        t.g.clone().act(1, Move::Block(vec![(bears, admiral)])));
    for monarch in [Some(0), None] {
        let (t, admiral, bears) = admiral_attacks(monarch);
        cite!(["725.1", "509.1b"]; ok: t.g.clone().act(1, Move::Block(vec![(bears, admiral)])));
    }
}
