//! "Target opponent gains control of …", "that creature's controller gains control of this
//! land", "Each player gains control of all creatures they own": a control-changing effect
//! that gives the permanent to a player other than its controller (613.1b), the player found
//! as it resolves (608.2h). Every card is read from its Oracle text.
use crate::support::{Board, T, cite, mana_pool, on, player};
use game::legal::Asked;
use game::state::{Answer, Decision};
use game::{Move, Target, Zone};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Harmless Offering", "Donate", "Homeward Path", "Contested War Zone", "Act of Treason"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Harmless Offering: "Target opponent gains control of target permanent you control."
#[test]
fn r613_1b_target_opponent_gains_control_of_target_permanent_you_control() {
    let mut t = Board::new(3).fill(5).battlefield(0, &["Grizzly Bears"]).hand(0, &["Harmless Offering"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{R}");
    t.cast(0, "Harmless Offering", vec![player(2), on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    cite!(["613.1b", "608.2h"]; assert_eq!(t.g.controller(bears), 2));
    cite!(["613.1b"]; assert_eq!(t.g.obj(bears).owner, 0));
}

/// Donate: "Target player gains control of target permanent you control." It lasts beyond
/// the turn (611.2a).
#[test]
fn r611_2a_the_control_it_gives_lasts_indefinitely() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).hand(0, &["Donate"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{U}");
    t.cast(0, "Donate", vec![player(1), on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("{2}{U}")).unwrap();
    t.resolve();
    cite!(["613.1b"]; assert_eq!(t.g.controller(bears), 1));
    t.to_no_combat(1, ir::Part::PrecombatMain);
    cite!(["611.2a"]; assert_eq!(t.g.controller(bears), 1));
}

/// Homeward Path: "{T}: Each player gains control of all creatures they own." Player 0's
/// Bears, donated, and player 1's Hill Giant, taken with Act of Treason, go home.
#[test]
fn r613_1b_each_player_gains_control_of_all_creatures_they_own() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears", "Homeward Path"]).battlefield(1, &["Hill Giant"])
        .hand(0, &["Donate", "Act of Treason"]).build();
    let (bears, giant, path) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Homeward Path"));
    t.mana(0, "{2}{U}");
    t.cast(0, "Donate", vec![player(1), on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("{2}{U}")).unwrap();
    t.resolve();
    t.mana(0, "{2}{R}");
    t.cast(0, "Act of Treason", vec![on(1, Zone::Battlefield, "Hill Giant")], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    cite!(["613.1b"]; assert_eq!((t.g.controller(bears), t.g.controller(giant)), (1, 0)));
    t.g.act(0, Move::Activate { source: path, ability: 1, targets: vec![], paying: vec![] }).unwrap();
    t.resolve();
    cite!(["613.1b", "613.7"]; assert_eq!((t.g.controller(bears), t.g.controller(giant)), (0, 1)));
    cite!(["613.1b"]; assert_eq!(t.g.controller(path), 0));
}

/// Contested War Zone: "Whenever a creature deals combat damage to you, that creature's
/// controller gains control of this land."
#[test]
fn r608_2h_that_creatures_controller_gains_control_of_this_land() {
    let mut t = Board::new(2).fill(5).active(1).battlefield(0, &["Contested War Zone"]).battlefield(1, &["Grizzly Bears"]).build();
    let (zone, bears) = (t.find_in_battlefield("Contested War Zone"), t.find_in_battlefield("Grizzly Bears"));
    combat(&mut t, bears);
    cite!(["510.2"]; assert_eq!(t.g.players[0].life, 18));
    cite!(["613.1b", "608.2h"]; assert_eq!(t.g.controller(zone), 1));
}

/// Player 1 attacks player 0 with `attacker`, unblocked, and the game goes on to the second
/// main phase.
fn combat(t: &mut T, attacker: game::ObjId) {
    while t.g.decision != Some(Decision::Attackers { player: 1 }) { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.act(1, Move::Attack(vec![(attacker, Target::Player(0))])).unwrap();
    for _ in 0..40 {
        if t.g.part == ir::Part::PostcombatMain && t.g.stack.is_empty() { return; }
        match (t.g.asked(), t.g.decision.clone()) {
            (Some((p, Asked::Objects { among, .. })), _) => { let first = among[0]; t.answer(p, Answer::Objects(vec![first])).unwrap(); }
            (_, Some(Decision::Blockers { player })) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("never reached the second main phase");
}

/// Ghazbán Ogre: "At the beginning of your upkeep, if a player has more life than each other
/// player, the player with the most life gains control of this creature." "the player with the
/// most life" is not read yet, and would otherwise name the trigger's player.
#[test]
fn r613_1b_the_player_with_the_most_life_is_refused() {
    // Uncited (admission): refused rather than given to the wrong player.
    assert_eq!(game::play::check(&crate::support::oracle("Ghazbán Ogre")).err().map(|u| u.0).as_deref(),
        Some("gain control: a different player or a repeated quantity"));
}
