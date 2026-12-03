//! "Creatures target player controls get +2/+0 until end of turn": the player is a target
//! announced with the spell's other targets (601.2c, 115.1), and what the effect changes is
//! the creatures that player controls as it resolves (611.2c). Every card is read from its
//! Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["How to Start a Riot", "Grizzly Bears", "Ember Gale", "Overwhelming Forces", "Seismic Wave", "Savannah Lions", "Wind Drake", "Ornithopter", "Hurkyl's Recall", "Act of Treason", "Millstone", "Sol Ring"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 601.2c, 611.2c
// Given: each player controls a Grizzly Bears; player 0 holds How to Start a Riot ("Target
// creature gains menace until end of turn. Creatures target player controls get +2/+0 until
// end of turn.").
// When: player 0 casts it at player 1's Bears and at player 0.
// Expect: player 1's Bears gains menace and stays 2/2; player 0's Bears is 4/2.
#[test]
fn r601_2c_how_to_start_a_riot_pumps_the_target_players_creatures() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["How to Start a Riot"])
        .battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).build();
    let (mine, theirs) = (t.find_in(0, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Grizzly Bears"));
    let card = t.find_in(0, Zone::Hand, "How to Start a Riot");
    t.g.players[0].pool = mana_pool("CCR");
    t.g.act(0, paid("CCR", Move::Cast { card, targets: vec![vec![Target::Object(theirs)], vec![Target::Player(0)]] })).unwrap();
    t.resolve();
    cite!(["611.2c"]; assert!(t.g.has(theirs, "Menace")));
    cite!(["601.2c", "611.2c"]; assert_eq!((t.g.power(mine), t.g.power(theirs)), (Some(4), Some(2))));
    cite!(["611.2c"]; assert!(!t.g.has(mine, "Menace")));
}

// Rules: 601.2c, 608.2c
// Given: player 1 controls Savannah Lions, Wind Drake and Grizzly Bears; player 0 controls
// Savannah Lions and holds Ember Gale ("Creatures target player controls can't block this
// turn. Ember Gale deals 1 damage to each white and/or blue creature that player controls.").
// When: player 0 casts it at player 1.
// Expect: "that player" is the target: player 1's Lions die, their Drake has 1 damage, their
// Bears and player 0's Lions are untouched.
#[test]
fn r608_2c_ember_gale_damages_the_white_and_blue_creatures_of_the_target_player() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Ember Gale"])
        .battlefield(0, &["Savannah Lions"]).battlefield(1, &["Savannah Lions", "Wind Drake", "Grizzly Bears"]).build();
    let mine = t.find_in(0, Zone::Battlefield, "Savannah Lions");
    let (drake, bears) = (t.find_in(1, Zone::Battlefield, "Wind Drake"), t.find_in(1, Zone::Battlefield, "Grizzly Bears"));
    t.mana(0, "{3}{R}").cast(0, "Ember Gale", vec![Tgt::Player(1)], mana_pool("{3}{R}")).unwrap();
    t.resolve();
    cite!(["608.2c"]; assert_eq!(t.g.players[1].graveyard.len(), 1));
    cite!(["608.2c"]; assert_eq!((t.g.obj(drake).damage, t.g.obj(bears).damage, t.g.obj(mine).damage), (1, 0, 0)));
}

// Rules: 601.2c, 608.2c
// Given: player 1 controls two Grizzly Bears; player 0 controls one and holds Overwhelming
// Forces ("Destroy all creatures target opponent controls. Draw a card for each creature
// destroyed this way.").
// When: player 0 casts it at player 1.
// Expect: player 1's two Bears are destroyed, player 0's is not, and player 0 draws two cards.
#[test]
fn r608_2c_overwhelming_forces_draws_for_each_creature_of_the_opponent_destroyed() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Overwhelming Forces"])
        .battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears", "Grizzly Bears"]).build();
    t.mana(0, "{6}{B}{B}").cast(0, "Overwhelming Forces", vec![Tgt::Player(1)], mana_pool("{6}{B}{B}")).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(1, Asked::OrderCards { cards, .. }) => { t.g.act(1, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["608.2c"]; assert_eq!((t.g.players[0].graveyard.len(), t.g.players[1].graveyard.len()), (1, 2)));
    cite!(["608.2c"]; assert_eq!(t.g.players[0].hand.len(), 2));
}

// Rules: 601.2c
// Given: player 1 controls Savannah Lions and Ornithopter; player 0 holds Seismic Wave
// ("Seismic Wave deals 2 damage to any target and 1 damage to each nonartifact creature
// target opponent controls.").
// When: player 0 casts it with player 1 as both targets.
// Expect: player 1 loses 2 life; their Lions die, the artifact Ornithopter is undamaged.
#[test]
fn r601_2c_seismic_wave_has_a_target_and_a_target_opponent() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Seismic Wave"])
        .battlefield(1, &["Savannah Lions", "Ornithopter"]).build();
    let thopter = t.find_in(1, Zone::Battlefield, "Ornithopter");
    t.mana(0, "{2}{R}").cast(0, "Seismic Wave", vec![Tgt::Player(1), Tgt::Player(1)], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    cite!(["601.2c"]; assert_eq!(t.g.players[1].life, 18));
    cite!(["601.2c"]; assert_eq!((t.g.players[1].graveyard.len(), t.g.obj(thopter).damage), (1, 0)));
}

// Rules: 601.2c, 108.3
// Given: player 1 owns Ornithopter and Millstone; player 0 owns Sol Ring and holds Act of
// Treason and Hurkyl's Recall ("Return all artifacts target player owns to their hand.").
// When: player 0 takes Ornithopter with Act of Treason, then casts Hurkyl's Recall at player 1.
// Expect: Ornithopter, which player 0 controls, and Millstone go to player 1's hand; Sol Ring,
// which player 0 owns, stays.
#[test]
fn r108_3_hurkyls_recall_returns_the_artifacts_the_target_player_owns() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sol Ring"])
        .battlefield(1, &["Ornithopter", "Millstone"]).hand(0, &["Act of Treason", "Hurkyl's Recall"]).build();
    let thopter = t.find_in(1, Zone::Battlefield, "Ornithopter");
    t.mana(0, "{2}{R}").cast(0, "Act of Treason", vec![Tgt::Object(thopter)], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(thopter), 0);
    let hand = t.g.players[1].hand.len();
    t.mana(0, "{1}{U}").cast(0, "Hurkyl's Recall", vec![Tgt::Player(1)], mana_pool("{1}{U}")).unwrap();
    t.resolve();
    let names = |p: usize| t.g.battlefield.iter().filter(|o| t.g.controller(**o) == p).map(|o| t.g.obj(*o).chars.name.clone()).collect::<Vec<_>>();
    cite!(["108.3"]; assert_eq!(t.g.players[1].hand.len(), hand + 2));
    cite!(["108.3"]; assert_eq!((names(0), names(1)), (vec!["Sol Ring".to_owned()], vec![])));
}
