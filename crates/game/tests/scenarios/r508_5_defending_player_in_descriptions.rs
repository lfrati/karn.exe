//! "Target creature defending player controls": of an attacking creature's ability, the player
//! it is attacking (506.2, 508.5).
use crate::support;
use support::*;

/// Pass until the active player is asked to declare attackers.
fn until_attackers(t: &mut T) {
    for _ in 0..200 {
        if let Some(Decision::Attackers { .. }) = t.g.decision { return; }
        let p = t.g.decision_maker(t.g.priority);
        t.g.act(p, Move::Pass).unwrap();
    }
    panic!("never asked to declare attackers");
}

// Rules: 508.5, 115.1, 603.3d
// Given: three players; player 0 controls Fiend Binder ("Whenever this creature attacks, tap
// target creature defending player controls."); players 1 and 2 each control Grizzly Bears.
// When: the Binder attacks player 2.
// Expect: only player 2's Bears is offered; player 1's is refused; choosing player 2's taps it.
#[test]
fn r508_5_fiend_binder_targets_a_creature_the_defending_player_controls() {
    let mut t = Board::new(3).battlefield(0, &["Fiend Binder"]).battlefield(1, &["Grizzly Bears"]).battlefield(2, &["Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let binder = t.find_in_battlefield("Fiend Binder");
    let bears = |t: &T, p: usize| *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Grizzly Bears" && t.g.controller(**o) == p).unwrap();
    let (first, second) = (bears(&t, 1), bears(&t, 2));
    t.pass_all();
    until_attackers(&mut t);
    t.g.act(0, Move::Attack(vec![(binder, Target::Player(2))])).unwrap();
    let Some((_, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("target offers") };
    cite!(["508.5", "115.1"]; assert_eq!(slots[0].among, vec![Target::Object(second)]));
    cite!(["508.5", "115.1"]; refused("an illegal target"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(first)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(second)]])).unwrap();
    t.resolve();
    cite!(["508.5"]; assert!(t.g.obj(second).tapped && !t.g.obj(first).tapped));
}
