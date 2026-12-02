//! Review of "their own, said of the acting player" (7c35632) past the r701_24 and r701_9a checks:
//! Time Spiral exiles itself and untaps lands of any player (its ruling); Echo of Eons through
//! flashback is exiled, not shuffled; a player with an empty hand discards nothing and still draws;
//! Jace's −8 has only its controller draw; a stolen Mindslicer goes to its owner's graveyard and
//! empties every hand; and a copy of Timetwister resolves first and leaves no card behind. Every
//! card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Time Spiral", "Echo of Eons", "Wheel of Fortune", "Jace, the Living Guildpact", "Mindslicer", "Timetwister", "Twincast", "Act of Treason",
        "Fling", "Island", "Forest", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The cards player `p` owns outside the battlefield, the stack and exile.
fn held(t: &T, p: usize) -> usize { let pl = &t.g.players[p]; pl.hand.len() + pl.graveyard.len() + pl.library.len() }
fn owned_where_they_are(t: &T, p: usize) -> bool {
    let pl = &t.g.players[p];
    pl.hand.iter().chain(&pl.graveyard).chain(&pl.library).all(|o| t.g.obj(*o).owner == p)
}

// Rules: 701.24a, 608.2c
// Given: player 0 controls four tapped Islands and holds Time Spiral ("Exile Time Spiral. Each
// player shuffles their hand and graveyard into their library, then draws seven cards. You untap
// up to six lands.") and Grizzly Bears; player 1 controls three tapped Forests and has Hill Giant
// in the graveyard.
// When: player 0 casts it and untaps the four Islands and two of the Forests.
// Expect: the lands offered are both players' (its ruling); the six chosen untap and the third
// Forest stays tapped; Time Spiral is in exile, not a library; each player holds seven and keeps
// every card they owned.
#[test]
fn r701_24a_time_spiral_exiles_itself_and_untaps_any_players_lands() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).tapped(0, &["Island", "Island", "Island", "Island"]).tapped(1, &["Forest", "Forest", "Forest"])
        .hand(0, &["Time Spiral", "Grizzly Bears"]).graveyard(1, &["Hill Giant"]).build();
    let before = (held(&t, 0) - 1, held(&t, 1));
    let lands: Vec<ObjId> = t.g.battlefield.clone();
    let forests: Vec<ObjId> = lands.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Forest").collect();
    let chosen: Vec<ObjId> = lands.iter().copied().filter(|o| *o != forests[2]).collect();
    t.mana(0, "{4}{U}{U}").cast(0, "Time Spiral", vec![], mana_pool("CCCCUU")).unwrap();
    let mut offered = None;
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Select { among, .. } | Asked::Objects { among, .. }) => {
                let mut a = among.clone(); a.sort(); offered = Some(a);
                t.answer(0, Answer::Objects(chosen.clone())).unwrap();
            }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    let mut all = lands.clone(); all.sort();
    cite!(["608.2c"]; assert_eq!(offered, Some(all)));
    cite!(["608.2c"]; assert!(chosen.iter().all(|o| !t.g.obj(*o).tapped)));
    cite!(["608.2c"]; assert!(t.g.obj(forests[2]).tapped));
    t.expect().rules(["701.24a"]).zone(0, Zone::Exile, &["Time Spiral"]).check();
    cite!(["701.24a"]; assert_eq!((held(&t, 0), held(&t, 1)), before));
    for p in 0..2 {
        cite!(["121.2"]; case: p; assert_eq!(t.g.players[p].hand.len(), 7));
        cite!(["400.3"]; case: p; assert!(owned_where_they_are(&t, p)));
    }
}

// Rules: 702.34a, 701.24a
// Given: player 0 has Echo of Eons and Hill Giant in the graveyard and holds Grizzly Bears;
// player 1 holds Grizzly Bears.
// When: player 0 casts Echo of Eons with flashback ({2}{U}).
// Expect: it is exiled, not shuffled in; the Giant and the Bears are in player 0's library or hand;
// each draws seven and keeps every card they owned.
#[test]
fn r702_34a_echo_of_eons_with_flashback_is_exiled_not_shuffled() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Echo of Eons", "Hill Giant"]).hand(0, &["Grizzly Bears"]).hand(1, &["Grizzly Bears"]).build();
    let before = (held(&t, 0) - 1, held(&t, 1));
    let echo = t.find_in(0, Zone::Graveyard, "Echo of Eons");
    t.mana(0, "{2}{U}");
    t.g.act(0, paid("CCU", Move::CastVia(game::announcement::CastRoute::Flashback, Box::new(Move::Cast { card: echo, targets: vec![] })))).unwrap();
    t.resolve();
    t.expect().rules(["702.34a"]).zone(0, Zone::Exile, &["Echo of Eons"]).check();
    cite!(["701.24a"]; assert!(t.g.players[0].graveyard.is_empty() && t.g.players[1].graveyard.is_empty()));
    cite!(["701.24a"]; assert_eq!((held(&t, 0), held(&t, 1)), before));
    cite!(["121.2"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (7, 7)));
}

// Rules: 701.9a, 121.2
// Given: player 0 holds Wheel of Fortune ("Each player discards their hand, then draws seven
// cards.") and two Grizzly Bears; player 1's hand is empty.
// When: player 0 casts it.
// Expect: player 0's Bears go to their graveyard; player 1 discards nothing; each draws seven.
#[test]
fn r701_9a_wheel_of_fortune_with_an_empty_hand_discards_nothing_and_draws() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Wheel of Fortune", "Grizzly Bears", "Grizzly Bears"]).build();
    t.mana(0, "{2}{R}").cast(0, "Wheel of Fortune", vec![], mana_pool("CCR")).unwrap();
    while let Boundary::Question(p, Asked::OrderCards { cards, .. }) = t.settle() { t.answer(p, Answer::Objects(cards)).unwrap(); }
    t.expect().rules(["701.9a"]).zone(0, Zone::Graveyard, &["Grizzly Bears", "Grizzly Bears", "Wheel of Fortune"]).zone(1, Zone::Graveyard, &[]).check();
    cite!(["121.2"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (7, 7)));
}

// Rules: 701.24a, 121.1
// Given: player 0 controls Jace, the Living Guildpact with 9 loyalty and has Hill Giant in the
// graveyard; each player holds Grizzly Bears.
// When: player 0 activates −8 ("Each player shuffles their hand and graveyard into their library.
// You draw seven cards.").
// Expect: player 0 draws seven; player 1 draws nothing and holds nothing; both graveyards empty;
// each keeps every card they owned; Jace stays at 1.
#[test]
fn r701_24a_jaces_minus_eight_has_only_its_controller_draw() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Jace, the Living Guildpact"]).counters("Jace, the Living Guildpact", "loyalty", 9)
        .graveyard(0, &["Hill Giant"]).hand(0, &["Grizzly Bears"]).hand(1, &["Grizzly Bears"]).build();
    let before = (held(&t, 0), held(&t, 1));
    let jace = t.find_in_battlefield("Jace, the Living Guildpact");
    let minus_eight = t.g.abilities(jace).iter().enumerate().filter(|(_, a)| matches!(&***a, ir::Ability::Activated { .. })).nth(2).expect("−8").0;
    t.g.act(0, Move::Activate { source: jace, ability: minus_eight, targets: vec![], paying: vec![] }).unwrap();
    t.resolve();
    cite!(["121.1"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (7, 0)));
    cite!(["701.24a"]; assert!(t.g.players[0].graveyard.is_empty() && t.g.players[1].graveyard.is_empty()));
    cite!(["701.24a"]; assert_eq!((held(&t, 0), held(&t, 1)), before));
    assert_eq!(t.g.counters(Target::Object(jace)).get("loyalty").copied(), Some(1));
}

// Rules: 701.9a, 400.3, 603.3a
// Given: player 0 controls Mindslicer ("When this creature dies, each player discards their
// hand.") and holds Hill Giant; player 1 holds Act of Treason, Fling and Grizzly Bears.
// When: on player 1's turn, player 1 gains control of Mindslicer and Flings it at player 0.
// Expect: Mindslicer goes to player 0's graveyard (its owner's); its trigger, player 1's, empties
// both hands: the Giant to player 0's graveyard, the Bears to player 1's; player 0 at 16.
#[test]
fn r400_3_a_stolen_mindslicer_dies_to_its_owners_graveyard_and_empties_every_hand() {
    let mut t = Board::new(2).fill(10).active(1).battlefield(0, &["Mindslicer"]).hand(0, &["Hill Giant"]).hand(1, &["Act of Treason", "Fling", "Grizzly Bears"]).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let slicer = t.find_in_battlefield("Mindslicer");
    let treason = t.find_in(1, Zone::Hand, "Act of Treason");
    t.mana(1, "{2}{R}");
    t.g.act(1, paid("CCR", Move::Cast { card: treason, targets: vec![vec![Target::Object(slicer)]] })).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(slicer), 1);
    let fling = t.find_in(1, Zone::Hand, "Fling");
    t.mana(1, "{1}{R}");
    t.g.act(1, paid("CR", Move::WithCosts(vec![vec![slicer]], Box::new(Move::Cast { card: fling, targets: vec![vec![Target::Player(0)]] })))).unwrap();
    t.resolve();
    t.expect().rules(["400.3", "701.9a"]).zone(0, Zone::Graveyard, &["Hill Giant", "Mindslicer"]).zone(1, Zone::Graveyard, &["Act of Treason", "Fling", "Grizzly Bears"]).life(0, 16).check();
    cite!(["701.9a"]; assert!(t.g.players[0].hand.is_empty() && t.g.players[1].hand.is_empty()));
}

// Rules: 707.10, 701.24a
// Given: player 0 holds Timetwister, Twincast and Grizzly Bears; player 1 holds Grizzly Bears and
// has Hill Giant in the graveyard.
// When: player 0 casts Timetwister and copies it with Twincast.
// Expect: Twincast resolves into the graveyard, and the copy, resolving next, shuffles it in with
// the rest; then Timetwister: only Timetwister is left in a graveyard, no copy is left in any
// zone, and each player holds seven and keeps every card they owned.
#[test]
fn r707_10_a_copy_of_timetwister_leaves_no_card_behind() {
    let mut t = Board::new(2).fill(15).at(Part::PrecombatMain).hand(0, &["Timetwister", "Twincast", "Grizzly Bears"]).hand(1, &["Grizzly Bears"])
        .graveyard(1, &["Hill Giant"]).build();
    let before = (held(&t, 0), held(&t, 1));
    t.mana(0, "{2}{U}").cast(0, "Timetwister", vec![], mana_pool("CCU")).unwrap();
    let spell = t.g.stack[0];
    let twincast = t.find_in(0, Zone::Hand, "Twincast");
    t.mana(0, "{U}{U}");
    t.g.act(0, paid("UU", Move::Cast { card: twincast, targets: vec![vec![Target::Object(spell)]] })).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::No).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["608.2n"]).zone(0, Zone::Graveyard, &["Timetwister"]).zone(1, Zone::Graveyard, &[]).check();
    cite!(["707.10", "701.24a"]; assert_eq!((held(&t, 0), held(&t, 1)), before));
    assert!(t.g.exile.is_empty() && t.g.stack.is_empty());
    for p in 0..2 {
        cite!(["121.2"]; case: p; assert_eq!(t.g.players[p].hand.len(), 7));
        cite!(["400.3"]; case: p; assert!(owned_where_they_are(&t, p)));
    }
}
