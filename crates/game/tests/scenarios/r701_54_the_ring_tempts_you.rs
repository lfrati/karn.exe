//! "The Ring tempts you.": the player gets the emblem named The Ring if they have none, then
//! chooses a creature they control as their Ring-bearer. The Ring gains an ability each of the
//! first four times it tempts them (701.54a-c). A Ring-bearer stays one only while its player
//! controls it (701.54a). Every card is read from its Oracle text.
use crate::support::{Board, T, cite, mana_pool};
use game::legal::Asked;
use game::state::{Answer, Decision};
use game::{Move, ObjId, Target, Zone};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Birthday Escape", "Soothing of Sméagol", "Act of Treason", "Relentless Rohirrim", "Claim the Precious", "Took Reaper"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Birthday Escape ("Draw a card. The Ring tempts you."), choosing `bearer`
/// if they are asked.
fn escape(t: &mut T, bearer: Option<&str>) {
    let card = t.g.players[0].hand.iter().copied().find(|o| t.g.obj(*o).chars.name == "Birthday Escape").unwrap();
    t.mana(0, "{U}");
    t.g.act(0, Move::Paying(mana_pool("{U}"), Box::new(Move::Cast { card, targets: vec![] }))).unwrap();
    t.pass_all();
    if let Some((0, Asked::Select { among, .. })) = t.g.asked() {
        let name = bearer.expect("a Ring-bearer to choose");
        let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == name).unwrap();
        t.answer(0, Answer::Objects(vec![pick])).unwrap();
    }
    let _ = t.settle();
}

fn ring(t: &T, p: usize) -> ObjId {
    t.g.command.iter().copied().find(|o| t.g.obj(*o).controller == p && t.g.obj(*o).chars.name == "The Ring").expect("the Ring")
}

fn legendary(t: &T, o: ObjId) -> bool { t.g.seen(o, None).supertypes.contains(&ir::Supertype::Legendary) }

#[test]
fn r701_54a_the_only_creature_becomes_the_ring_bearer_and_is_legendary() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).hand(0, &["Birthday Escape"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), None));
    escape(&mut t, None);
    cite!(["701.54c"]; assert_eq!(t.g.obj(ring(&t, 0)).zone, Zone::Command));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), Some(bears)));
    cite!(["701.54c"]; assert!(legendary(&t, bears)));
    cite!(["701.54c"]; assert_eq!(t.g.players[0].ring.as_ref().unwrap().tempted, 1));
}

#[test]
fn r701_54a_the_player_chooses_among_their_creatures_and_may_choose_another_later() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears", "Hill Giant"]).battlefield(1, &["Craw Wurm"])
        .hand(0, &["Birthday Escape", "Birthday Escape"]).build();
    escape(&mut t, Some("Hill Giant"));
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), Some(giant)));
    cite!(["701.54c"]; assert!(legendary(&t, giant) && !legendary(&t, bears)));
    escape(&mut t, Some("Grizzly Bears"));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), Some(bears)));
    cite!(["701.54c"]; assert!(legendary(&t, bears) && !legendary(&t, giant)));
    // one emblem, tempted twice
    let rings = t.g.command.iter().filter(|o| t.g.obj(**o).chars.name == "The Ring").count();
    cite!(["701.54c"]; assert_eq!(rings, 1));
    cite!(["701.54c"]; assert_eq!(t.g.players[0].ring.as_ref().unwrap().tempted, 2));
}

#[test]
fn r701_54d_the_ring_tempts_a_player_with_no_creature() {
    let mut t = Board::new(2).fill(5).hand(0, &["Birthday Escape"]).build();
    escape(&mut t, None);
    cite!(["701.54d"]; assert_eq!(t.g.players[0].ring.as_ref().unwrap().tempted, 1));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), None));
}

/// Soothing of Sméagol, cast by player 0 in player 1's turn ("Return target nontoken
/// creature to its owner's hand. The Ring tempts you."), then player 1's Act of Treason.
#[test]
fn r701_54a_a_creature_another_player_gains_control_of_stops_being_the_ring_bearer() {
    let mut t = Board::new(2).fill(5).active(1).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Runeclaw Bear"])
        .hand(0, &["Soothing of Sméagol"]).hand(1, &["Act of Treason"]).build();
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{1}{U}");
    t.cast(0, "Soothing of Sméagol", vec![crate::support::on(1, Zone::Battlefield, "Runeclaw Bear")], mana_pool("{1}{U}")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), Some(bears)));
    t.mana(1, "{2}{R}");
    t.cast(1, "Act of Treason", vec![crate::support::on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    cite!(["701.54a"]; assert_eq!(t.g.controller(bears), 1));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), None));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(1), None));
    cite!(["701.54c"]; assert!(!legendary(&t, bears)));
    // control returns at the cleanup step: it is no longer anyone's Ring-bearer
    t.to_no_combat(0, ir::Part::PrecombatMain);
    cite!(["701.54a"]; assert_eq!(t.g.controller(bears), 0));
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), None));
}

/// Player 0's Ring-bearer, Grizzly Bears, attacks; player 1 tries to block it with `blocker`.
fn attack(t: &mut T, blocker: &str) -> Result<(), String> {
    let bears = t.find_in_battlefield("Grizzly Bears");
    while t.g.decision != Some(Decision::Attackers { player: 0 }) { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.act(0, Move::Attack(vec![(bears, Target::Player(1))])).unwrap();
    while t.g.decision != Some(Decision::Blockers { player: 1 }) {
        match t.g.asked() {
            Some((0, Asked::Objects { among, .. })) => { let first = among[0]; t.answer(0, Answer::Objects(vec![first])).unwrap(); }
            _ => t.g.act(t.g.priority, Move::Pass).unwrap(),
        }
    }
    let by = t.find_in_battlefield(blocker);
    t.g.act(1, Move::Block(vec![(by, bears)]))
}

/// Grizzly Bears (2/2) and what may block it: Hill Giant (3/3) has greater power, Runeclaw
/// Bear (2/2) has not.
#[test]
fn r701_54c_the_ring_bearer_cant_be_blocked_by_creatures_with_greater_power() {
    let board = || Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant", "Runeclaw Bear"]).hand(0, &["Birthday Escape"]).build();
    let mut t = board();
    let (bears, giant, bear) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Runeclaw Bear"));
    cite!(["509.1a"]; assert!(!t.g.cant_block(giant, bears, &[giant])));
    escape(&mut t, None);
    cite!(["701.54c", "509.1b"]; assert!(t.g.cant_block(giant, bears, &[giant])));
    cite!(["701.54c", "509.1b"]; assert!(!t.g.cant_block(bear, bears, &[bear])));
    // the Hill Giant isn't a Ring-bearer: the Bears may block it
    cite!(["701.54c"]; assert!(!t.g.cant_block(bears, giant, &[bears])));
    // the Runeclaw Bear blocks it in combat
    cite!(["701.54c", "509.1b"]; assert!(attack(&mut t, "Runeclaw Bear").is_ok()));
}

#[test]
fn r701_54c_tempted_twice_the_ring_bearer_loots_as_it_attacks() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Runeclaw Bear"])
        .hand(0, &["Birthday Escape", "Birthday Escape"]).build();
    escape(&mut t, None);
    escape(&mut t, None);
    let hand = t.g.players[0].hand.len();
    let graveyard = t.g.players[0].graveyard.len();
    let _ = attack(&mut t, "Runeclaw Bear");
    // drew one, discarded one
    cite!(["701.54c"]; assert_eq!(t.g.players[0].hand.len(), hand));
    cite!(["701.54c"]; assert_eq!(t.g.players[0].graveyard.len(), graveyard + 1));
}

#[test]
fn r701_54c_tempted_three_times_the_blocker_is_sacrificed_at_end_of_combat() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Wall of Wood"])
        .hand(0, &["Birthday Escape"; 3]).build();
    for _ in 0..3 { escape(&mut t, None); }
    cite!(["701.54c"]; ok: attack(&mut t, "Wall of Wood"));
    t.to_no_combat(0, ir::Part::PostcombatMain);
    cite!(["701.54c"]; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Wall of Wood")));
    cite!(["701.54c"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
}

#[test]
fn r701_54c_tempted_four_times_each_opponent_loses_3_life_as_it_deals_combat_damage() {
    let mut t = Board::new(3).fill(8).battlefield(0, &["Grizzly Bears"]).hand(0, &["Birthday Escape"; 5]).build();
    for _ in 0..5 { escape(&mut t, None); }
    cite!(["701.54c"]; assert_eq!(t.g.players[0].ring.as_ref().unwrap().tempted, 5));
    let bears = t.find_in_battlefield("Grizzly Bears");
    while t.g.decision != Some(Decision::Attackers { player: 0 }) { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.act(0, Move::Attack(vec![(bears, Target::Player(1))])).unwrap();
    for _ in 0..40 {
        if t.g.part == ir::Part::PostcombatMain { break; }
        match (t.g.asked(), t.g.decision.clone()) {
            (Some((0, Asked::Objects { among, .. })), _) => { let first = among[0]; t.answer(0, Answer::Objects(vec![first])).unwrap(); }
            (_, Some(Decision::Blockers { player })) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    cite!(["701.54c"]; assert_eq!(t.g.players[1].life, 20 - 2 - 3));
    cite!(["701.54c"]; assert_eq!(t.g.players[2].life, 20 - 3));
    cite!(["701.54c"]; assert_eq!(t.g.players[0].life, 20));
}
