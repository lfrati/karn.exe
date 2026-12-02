//! Michiko Konda, Truth Seeker: "Whenever a source an opponent controls deals damage to you,
//! that player sacrifices a permanent of their choice." "That player" is the opponent who
//! controls the source, never "you" (608.2c); it once made Michiko's controller sacrifice. Who
//! controlled the source as it dealt the damage, when control changes before the trigger
//! resolves, is left to #45.
//! Ruin Processor's "a card an opponent owns ... into that player's graveyard" has no such
//! reading yet and is refused (#45). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Michiko Konda, Truth Seeker", "Shock", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 608.2c
// Given: Ruin Processor ("you may put a card an opponent owns from exile into that player's
// graveyard").
// Expect: refused: "that player" would name the caster, the one player its trigger names.
#[test]
fn r608_2c_ruin_processors_that_player_is_refused() {
    cite!(["608.2c"]; refused("nothing before it supplies the required participant"): game::play::check(&oracle_read("Ruin Processor")).map_err(|e| e.0));
}

fn drive_all(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
fn controls(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == name && t.g.controller(**o) == p).count() }

// Rules: 608.2c, 603.2, 800.4g
// Given: three players; player 0 controls Michiko Konda, Truth Seeker ("Whenever a source an
// opponent controls deals damage to you, that player sacrifices a permanent of their choice.");
// players 1 and 2 each control Grizzly Bears; player 1 holds Shock.
// When: player 1 Shocks player 0.
// Expect: "that player" is the opponent who controls the source: player 1 sacrifices their Bears;
// player 2's Bears and Michiko stay.
#[test]
fn r608_2c_michiko_konda_makes_the_sources_controller_sacrifice() {
    let mut t = Board::new(3).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Michiko Konda, Truth Seeker"]).battlefield(1, &["Grizzly Bears"])
        .battlefield(2, &["Grizzly Bears"]).hand(1, &["Shock"]).build();
    t.mana(1, "{R}").cast(1, "Shock", vec![Tgt::Player(0)], mana_pool("R")).unwrap();
    drive_all(&mut t);
    cite!(["608.2c"]; assert_eq!((t.g.players[0].life, controls(&t, 0, "Michiko Konda, Truth Seeker"), controls(&t, 1, "Grizzly Bears"), controls(&t, 2, "Grizzly Bears")), (18, 1, 0, 1)));
}

// Rules: 603.2
// Given: player 0 controls Michiko and Grizzly Bears and holds Shock.
// When: player 0 Shocks themselves.
// Expect: their own source is no opponent's: no trigger, nobody sacrifices.
#[test]
fn r603_2_michiko_konda_ignores_your_own_source() {
    let mut t = Board::new(3).fill(5).at(Part::PrecombatMain).battlefield(0, &["Michiko Konda, Truth Seeker", "Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Shock"]).build();
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(0)], mana_pool("R")).unwrap();
    drive_all(&mut t);
    cite!(["603.2"]; assert_eq!((t.g.players[0].life, controls(&t, 0, "Michiko Konda, Truth Seeker"), controls(&t, 0, "Grizzly Bears"), controls(&t, 1, "Grizzly Bears")), (18, 1, 1, 1)));
}

