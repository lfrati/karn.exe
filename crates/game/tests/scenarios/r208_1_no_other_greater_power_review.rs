//! Review of "if no other creature has greater power" (5ff63bc) past the r208_1 check, with real
//! cards: the power is checked as Getaway Glamer resolves, after its first mode exiled the
//! creature with greater power (ruling); a Giant Growth in response decides it either way; the
//! caster's own creature counts. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Getaway Glamer", "Giant Growth", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn on_battlefield(t: &T, name: &str) -> bool { t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == name) }

// Rules: 608.2c, 700.2
// Given: player 1 controls Grizzly Bears (2/2) and Hill Giant (3/3); player 0 holds Getaway Glamer.
// When: player 0 casts both modes: exile the Giant, destroy the Bears.
// Expect: the instructions in order (ruling): the Giant is exiled first, so no other creature has
// greater power than the Bears: they are destroyed. The Giant returns at the next end step.
#[test]
fn r608_2c_the_first_mode_exiles_the_greater_power_before_the_second_checks() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears", "Hill Giant"]).hand(0, &["Getaway Glamer"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    let card = t.find_in(0, Zone::Hand, "Getaway Glamer");
    t.mana(0, "{3}{W}");
    t.g.act(0, Move::Modes(vec![0, 1], Box::new(paid("CCCW", Move::Cast { card, targets: vec![vec![Target::Object(giant)], vec![Target::Object(bears)]] })))).unwrap();
    t.resolve();
    cite!(["608.2c"]; assert!(!on_battlefield(&t, "Grizzly Bears") && !on_battlefield(&t, "Hill Giant")));
    t.expect().rules(["608.2c"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(1, Zone::Exile, &["Hill Giant"]).check();
    t.to_no_combat(0, Part::End);
    t.resolve();
    cite!(["603.7"]; assert!(on_battlefield(&t, "Hill Giant")));
}

// Rules: 608.2c, 208.1
// Given: player 1 controls Grizzly Bears; player 0 controls Hill Giant and holds Getaway Glamer
// and Giant Growth.
// When: player 0 casts the second mode at the Bears, the caster's own Giant having greater power;
// on another board, player 1 gives the Bears +3/+3 with Giant Growth in response.
// Expect: the caster's own creature counts: the Bears survive. Pumped in response, the Bears are
// the greatest as the spell resolves: destroyed.
#[test]
fn r208_1_the_power_is_compared_as_it_resolves() {
    for pumped in [false, true] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).battlefield(0, &["Hill Giant"])
            .hand(0, &["Getaway Glamer"]).hand(1, &["Giant Growth"]).build();
        let bears = t.find_in_battlefield("Grizzly Bears");
        let card = t.find_in(0, Zone::Hand, "Getaway Glamer");
        t.mana(0, "{2}{W}");
        t.g.act(0, Move::Modes(vec![1], Box::new(paid("CCW", Move::Cast { card, targets: vec![vec![Target::Object(bears)]] })))).unwrap();
        if pumped {
            t.g.act(0, Move::Pass).unwrap();
            t.mana(1, "{G}").cast(1, "Giant Growth", vec![Tgt::Object(bears)], mana_pool("G")).unwrap();
            t.resolve();
        }
        t.resolve();
        cite!(["608.2c", "208.1"]; case: pumped; assert_eq!(on_battlefield(&t, "Grizzly Bears"), !pumped));
        assert!(on_battlefield(&t, "Hill Giant"));
    }
}
