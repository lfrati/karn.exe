//! "deals 1 damage to any target and 1 damage to any target of an opponent's choice": as the
//! ability is activated, an opponent chooses that target (601.2c), and the ability's controller
//! still controls it (the Cuombajj Witches ruling). The announcement waits for that choice.
use crate::support::*;
use game::legal::Asked;

/// Cuombajj Witches activated by player 0, its first target player 1 and its second left for
/// the opponent to choose.
fn witches() -> (T, ObjId) {
    let mut t = Board::new(2).battlefield(0, &["Cuombajj Witches"]).battlefield(1, &["Grizzly Bears"]).build();
    let witches = t.find_in_battlefield("Cuombajj Witches");
    t.g.act(0, Move::Activate { source: witches, ability: 0, targets: vec![vec![Target::Player(1)], Vec::new()], paying: Vec::new() }).unwrap();
    (t, witches)
}

// Rules: 601.2c
// Given: player 0's Cuombajj Witches, player 1's Grizzly Bears.
// When: player 0 activates it aiming the first damage at player 1.
// Expect: player 1, not player 0, is asked for the second target, among every target the
// ability could have; player 1 chooses player 0, and the ability, player 0's, deals 1 damage
// to each player.
#[test]
fn r601_2c_cuombajj_witches_has_the_opponent_choose_the_second_target() {
    let (mut t, witches) = witches();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let Some((1, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("player 1 chooses the second target: {:?}", t.g.asked()) };
    cite!(["601.2c"]; assert!(slots.len() == 1 && [Target::Player(0), Target::Player(1), Target::Object(witches), Target::Object(bears)].iter().all(|t| slots[0].among.contains(t)), "{slots:?}"));
    cite!(["601.2c"]; refused("that decision is another player's"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])));
    cite!(["601.2c"]; refused("not targets that could be chosen"): t.g.act(1, Move::ChooseTargets(vec![vec![Target::Player(0), Target::Player(1)]])));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Player(0)]])).unwrap();
    cite!(["601.2c"]; assert_eq!(t.g.controller(t.g.stack[0]), 0, "player 0 controls the ability"));
    cite!(["602.2b"]; assert!(t.g.obj(witches).tapped, "its cost is paid once its targets are chosen"));
    t.pass_all();
    t.expect().rules(["601.2c"]).life(0, 19).life(1, 19).check();
}

// Rules: 601.2c
// Given: player 0's Cuombajj Witches.
// When: player 0 activates it naming both targets.
// Expect: refused: the second is the opponent's to choose.
#[test]
fn r601_2c_the_controller_cannot_choose_the_opponents_target() {
    let mut t = Board::new(2).battlefield(0, &["Cuombajj Witches"]).build();
    let witches = t.find_in_battlefield("Cuombajj Witches");
    let both = vec![vec![Target::Player(1)], vec![Target::Player(1)]];
    cite!(["601.2c"]; refused("an opponent chooses those targets"): t.g.act(0, Move::Activate { source: witches, ability: 0, targets: both, paying: Vec::new() }));
}

// Rules: 601.2c
// Given: player 0 has activated Cuombajj Witches, and player 1 is asked for its second target.
// When: player 1 chooses the Grizzly Bears.
// Expect: the ability goes on the stack with both targets, and nothing else waits.
#[test]
fn r601_2c_the_opponents_choice_completes_the_activation() {
    let (mut t, _) = witches();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    cite!(["601.2c"]; assert!(t.g.decision.is_none() && t.g.stack.len() == 1 && t.g.priority == 0, "{:?}", t.g.decision));
    t.pass_all();
    t.expect().rules(["601.2c"]).life(1, 19).zone(1, Zone::Graveyard, &[]).check();
}

// Rules: 601.2c
// Given: player 0 holds Evangelize and controls Hill Giant; player 1 controls Grizzly Bears.
// When: player 0 casts it, and player 1 is asked for its target.
// Expect: "target creature of an opponent's choice they control": player 1 chooses among the
// creatures player 1 controls; the spell, player 0's, gains player 0 control of the one chosen.
#[test]
fn r601_2c_evangelize_has_the_opponent_choose_a_creature_they_control() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Evangelize"]).build();
    let card = t.find_in(0, Zone::Hand, "Evangelize");
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{4}{W}");
    t.g.act(0, Move::Paying(mana_pool("CCCCW"), Box::new(Move::Cast { card, targets: vec![Vec::new()] }))).unwrap();
    let Some((1, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("player 1 chooses the target: {:?}", t.g.asked()) };
    cite!(["601.2c"]; assert_eq!(slots[0].among, vec![Target::Object(bears)], "only a creature player 1 controls"));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    cite!(["601.2c"]; assert_eq!(t.g.controller(t.g.stack[0]), 0, "player 0 cast it"));
    t.pass_all();
    cite!(["601.2c"]; assert_eq!(t.g.controller(bears), 0));
}
