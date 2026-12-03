//! "If a player would gain life, that player gains no life instead." (Sulfuric Vortex): the
//! gain is replaced by a gain of 0, which is no event (119.10), so nothing else then applies
//! to it and nothing triggers on it; in whichever order the player gaining applies it with an
//! addition, they gain no life (616.1).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Sulfuric Vortex", "Revitalize", "Angel of Vitality", "Ajani's Pridemate"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn board(battlefield: &[&str], hand: &[&str]) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, battlefield).hand(0, hand).build()
}

// Rules: 119.10, 614.1a
// Given: player 0's Sulfuric Vortex, Revitalize in hand.
// When: player 0 casts Revitalize ("You gain 3 life. Draw a card.").
// Expect: no life gained; the card is drawn.
#[test]
fn r119_10_a_spell_gains_no_life() {
    let mut t = board(&["Sulfuric Vortex"], &["Revitalize"]);
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{1}{W}").cast(0, "Revitalize", vec![], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    t.expect().rules(["119.10", "614.1a"]).life(0, 20).holds(|g| g.players[0].hand.len() == hand, "the card is drawn").check();
}

// Rules: 616.1, 119.10
// Given: player 0's Sulfuric Vortex, Angel of Vitality ("that much life plus 1") and Ajani's
// Pridemate; Revitalize in hand.
// When: player 0 casts Revitalize.
// Expect: nothing is asked, no life is gained, and the Pridemate does not trigger.
#[test]
fn r616_1_with_an_addition_still_no_life_and_nothing_triggers() {
    let mut t = board(&["Sulfuric Vortex", "Angel of Vitality", "Ajani's Pridemate"], &["Revitalize"]);
    t.mana(0, "{1}{W}").cast(0, "Revitalize", vec![], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    t.expect().rules(["616.1", "119.10"]).life(0, 20).counters("Ajani's Pridemate", "+1/+1", 0).stack(&[]).check();
}

// Rules: 702.15b, 119.10
// Given: player 0's Sulfuric Vortex, Angel of Vitality and Vampire Nighthawk; player 1's
// Grizzly Bears.
// When: player 0's Prey Upon has the Nighthawk fight the Bears.
// Expect: the lifelink damage gains player 0 no life.
#[test]
fn r119_10_lifelink_gains_no_life() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sulfuric Vortex", "Angel of Vitality", "Vampire Nighthawk"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Prey Upon"]).build();
    let (hawk, bears) = (t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{G}").cast(0, "Prey Upon", vec![Tgt::Object(hawk), Tgt::Object(bears)], mana_pool("{G}")).unwrap();
    t.resolve();
    t.expect().rules(["702.15b", "119.10"]).life(0, 20).check();
}
