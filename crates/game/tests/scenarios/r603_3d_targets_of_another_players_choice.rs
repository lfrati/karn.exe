//! "At the beginning of each player's upkeep, destroy target nonartifact creature that player
//! controls of their choice.": the player whose upkeep it is chooses the target as the
//! triggered ability is put on the stack (603.3d, 601.2c), though the ability's controller
//! controls it (the Magus of the Abyss ruling).
use crate::support::*;
use game::legal::Asked;
use game::state::Decision;

/// Pass until a triggered ability waits for its targets, declaring no attackers or blockers.
fn to_targets(t: &mut T) -> usize {
    for _ in 0..2000 {
        match t.g.decision.clone() {
            Some(Decision::Targets { player, .. }) => return player,
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("no triggered ability waited for its targets");
}

// Rules: 603.3d, 601.2c
// Given: player 0's Magus of the Abyss; player 1's Grizzly Bears, Hill Giant and Ornithopter.
// When: player 1's upkeep begins.
// Expect: player 1, not player 0, chooses the target, among player 1's nonartifact creatures;
// the one chosen is destroyed.
#[test]
fn r603_3d_magus_of_the_abyss_has_the_upkeep_player_choose_the_target() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Magus of the Abyss"]).battlefield(1, &["Grizzly Bears", "Hill Giant", "Ornithopter"]).build();
    t.to_no_combat(0, Part::End);
    let chooser = to_targets(&mut t);
    cite!(["603.3d"]; assert_eq!((chooser, t.g.active), (1, 1)));
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| t.find_in_battlefield(n));
    let Some((1, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("player 1 is asked for the target: {:?}", t.g.asked()) };
    let among = &slots[0].among;
    cite!(["601.2c"]; assert!(among.len() == 2 && among.contains(&Target::Object(bears)) && among.contains(&Target::Object(giant)), "{among:?}"));
    cite!(["603.3d"]; refused("that decision is another player's"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(giant)]])));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    cite!(["603.3d"]; assert_eq!(t.g.controller(t.g.stack[0]), 0, "player 0 controls the ability on the stack"));
    t.pass_all();
    t.expect().rules(["603.3d"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}
