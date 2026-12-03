//! "If a nontoken creature would enter and it wasn't cast, exile it instead." (Containment
//! Priest): a creature card that would enter the battlefield other than by resolving as a
//! cast spell is exiled instead (614.1a). It is seen as it would exist on the battlefield
//! (614.12); it never enters, so nothing triggers on its entering (603.6a).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Containment Priest", "Zombify", "Cloudshift", "Raise the Alarm", "Elvish Visionary", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn board() -> Board {
    Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &["Containment Priest"])
}

// Rules: 614.1a, 614.12, 603.6a
// Given: player 1's Containment Priest; Elvish Visionary in player 0's graveyard.
// When: player 0's Zombify returns the Visionary to the battlefield.
// Expect: it is exiled instead: it is in exile, not on the battlefield, and its "When this
// creature enters, draw a card" does not trigger.
#[test]
fn r614_1a_a_creature_returned_from_a_graveyard_is_exiled_instead() {
    let mut t = board().graveyard(0, &["Elvish Visionary"]).hand(0, &["Zombify"]).build();
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{3}{B}").cast(0, "Zombify", vec![on(0, Zone::Graveyard, "Elvish Visionary")], mana_pool("{3}{B}")).unwrap();
    t.resolve();
    t.expect().rules(["614.1a", "614.12", "603.6a"]).zone(0, Zone::Battlefield, &[]).zone(0, Zone::Exile, &["Elvish Visionary"])
        .zone(0, Zone::Graveyard, &["Zombify"]).stack(&[])
        .holds(|g| g.players[0].hand.len() == hand - 1, "no card is drawn").check();
}

// Rules: 614.1a, 608.3a
// Given: player 1's Containment Priest; Elvish Visionary in player 0's hand.
// When: player 0 casts the Visionary.
// Expect: it was cast: it enters, and its ability draws a card.
#[test]
fn r614_1a_a_cast_creature_enters() {
    let mut t = board().hand(0, &["Elvish Visionary"]).build();
    t.mana(0, "{1}{G}").cast(0, "Elvish Visionary", vec![], mana_pool("{1}{G}")).unwrap();
    t.resolve();
    t.resolve();
    t.expect().rules(["614.1a", "608.3a"]).zone(0, Zone::Battlefield, &["Elvish Visionary"])
        .holds(|g| g.players[0].hand.len() == 1, "the card is drawn").check();
}

// Rules: 614.1a, 400.7
// Given: player 1's Containment Priest; player 0's Grizzly Bears on the battlefield.
// When: player 0's Cloudshift exiles the Bears and returns that card to the battlefield.
// Expect: the returned card was not cast: it is exiled instead, and stays in exile.
#[test]
fn r614_1a_a_flickered_creature_stays_exiled() {
    let mut t = board().battlefield(0, &["Grizzly Bears"]).hand(0, &["Cloudshift"]).build();
    t.mana(0, "{W}").cast(0, "Cloudshift", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("{W}")).unwrap();
    t.resolve();
    t.expect().rules(["614.1a", "400.7"]).zone(0, Zone::Battlefield, &[]).zone(0, Zone::Exile, &["Grizzly Bears"]).check();
}

// Rules: 614.1a, 111.1
// Given: player 1's Containment Priest.
// When: player 0's Raise the Alarm creates two Soldier tokens.
// Expect: they are tokens, which it does not describe: both enter.
#[test]
fn r614_1a_tokens_enter() {
    let mut t = board().hand(0, &["Raise the Alarm"]).build();
    t.mana(0, "{1}{W}").cast(0, "Raise the Alarm", vec![], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    t.expect().rules(["614.1a", "111.1"]).zone(0, Zone::Battlefield, &["Soldier Token", "Soldier Token"]).check();
}
