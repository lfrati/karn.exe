//! Review of how a permanent came to the battlefield (7ebcbf2) past r400_7d_how_a_permanent_came:
//! "your graveyard" is its controller's, not any graveyard (Archfiend's Vessel and Prized
//! Amalgam with Reanimate from an opponent's graveyard); a nontoken creature entering as a copy
//! was the spell that was cast, from the hand (Coal Stoker ruling: "the copy's
//! enters-the-battlefield ability will still trigger as long as you cast the spell that became
//! that nontoken creature from your hand"), so a Clone of Coal Stoker adds {R}{R}{R}, a Clone
//! of Phage doesn't lose and a Clone of The Tarrasque has haste; Coal Stoker returned with
//! Zombify adds nothing, and Phage put onto the battlefield from another graveyard loses. Every
//! card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Archfiend's Vessel", "Prized Amalgam", "Coal Stoker", "The Tarrasque", "Phage the Untouchable", "Reanimate", "Zombify", "Clone", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts `name` from their hand, paying `pool`, with these targets.
fn cast(t: &mut T, name: &str, pool: &str, targets: Vec<Vec<Target>>) {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.players[0].pool = mana_pool(pool);
    t.g.act(0, paid(pool, Move::Cast { card, targets })).unwrap();
}

/// Player 0 casts Reanimate ("Put target creature card from a graveyard onto the battlefield
/// under your control. You lose life equal to that card's mana value.") at player 1's `name`.
fn reanimate(t: &mut T, name: &str) {
    let card = t.find_in(1, Zone::Graveyard, name);
    cast(t, "Reanimate", "B", vec![vec![Target::Object(card)]]);
}

/// Player 0 casts Clone ("You may have this creature enter as a copy of any creature on the
/// battlefield.") copying player 1's `name`, and everything resolves.
fn clone_of(name: &str) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &[name]).hand(0, &["Clone"]).build();
    let model = t.find_in_battlefield(name);
    cast(&mut t, "Clone", "CCCU", vec![]);
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(0, Asked::Objects { .. } | Asked::OptionalObjects { .. } | Asked::Select { .. }) => { t.answer(0, Answer::Objects(vec![model])).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    t
}
fn the_copy(t: &T, name: &str) -> ObjId {
    *t.g.battlefield.iter().find(|o| t.g.controller(**o) == 0 && t.g.obj(**o).chars.name == name).expect("the Clone is a copy")
}

// Rules: 603.4, 400.7, 404.1
// Given: Archfiend's Vessel ("When this creature enters, if it entered from your graveyard or
// you cast it from your graveyard, exile it. If you do, create a 5/5 black Demon creature token
// with flying.") is in player 1's graveyard; player 0 holds Reanimate.
// When: player 0 reanimates the Vessel.
// Expect: it entered from player 1's graveyard, not its controller's: it stays, with no Demon;
// player 0 loses 1 life.
#[test]
fn r603_4_archfiends_vessel_from_an_opponents_graveyard_stays() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Reanimate"]).graveyard(1, &["Archfiend's Vessel"]).build();
    reanimate(&mut t, "Archfiend's Vessel");
    t.resolve();
    cite!(["603.4"]; assert!(t.g.stack.is_empty()));
    t.expect().rules(["603.4", "400.7"]).zone(0, Zone::Battlefield, &["Archfiend's Vessel"]).life(0, 19).check();
}

// Rules: 603.4, 400.7
// Given: Prized Amalgam ("Whenever a creature enters, if it entered from your graveyard or you
// cast it from your graveyard, return this card from your graveyard to the battlefield tapped
// at the beginning of the next end step.") is in player 0's graveyard, Grizzly Bears in player
// 1's; player 0 holds Reanimate.
// When: player 0 reanimates the Bears.
// Expect: the Bears entered from player 1's graveyard: nothing triggers, and the Amalgam is
// still in the graveyard.
#[test]
fn r603_4_prized_amalgam_ignores_a_creature_from_an_opponents_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Reanimate"]).graveyard(0, &["Prized Amalgam"]).graveyard(1, &["Grizzly Bears"]).build();
    reanimate(&mut t, "Grizzly Bears");
    t.resolve();
    cite!(["603.4"]; assert!(t.g.stack.is_empty()));
    t.expect().rules(["603.4", "400.7"]).zone(0, Zone::Battlefield, &["Grizzly Bears"]).contains(0, Zone::Graveyard, "Prized Amalgam").check();
}

// Rules: 603.4, 707.2, 601.2a
// Given: player 1 controls Coal Stoker ("When this creature enters, if you cast it from your
// hand, add {R}{R}{R}."); player 0 holds Clone. On another board, Coal Stoker is in player 0's
// graveyard and they hold Zombify.
// When: player 0 casts Clone copying Coal Stoker; on the other board, returns it with Zombify.
// Expect: the Clone was cast from the hand: {R}{R}{R} (the ruling); the Stoker returned was not
// cast: nothing.
#[test]
fn r603_4_a_clone_of_coal_stoker_cast_from_the_hand_adds_mana() {
    let t = clone_of("Coal Stoker");
    cite!(["603.4", "707.2"]; assert_eq!(t.g.players[0].pool.colors[3], 3));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Zombify"]).graveyard(0, &["Coal Stoker"]).build();
    let stoker = t.find_in(0, Zone::Graveyard, "Coal Stoker");
    cast(&mut t, "Zombify", "CCCB", vec![vec![Target::Object(stoker)]]);
    t.resolve();
    cite!(["603.4"]; assert!(t.g.stack.is_empty() && t.g.players[0].pool.total() == 0));
    t.expect().rules(["603.4"]).zone(0, Zone::Battlefield, &["Coal Stoker"]).check();
}

// Rules: 611.3a, 707.2, 601.2a
// Given: player 1 controls The Tarrasque ("The Tarrasque has haste and ward {10} as long as it
// was cast."); player 0 holds Clone.
// When: player 0 casts Clone copying it.
// Expect: the Clone was cast: it has haste and ward.
#[test]
fn r611_3a_a_clone_of_the_tarrasque_was_cast() {
    let t = clone_of("The Tarrasque");
    let copy = the_copy(&t, "The Tarrasque");
    cite!(["611.3a", "707.2"]; assert!(t.g.has(copy, "Haste") && t.g.has(copy, "Ward")));
}

// Rules: 603.4, 104.3e, 707.2
// Given: player 1 controls Phage the Untouchable ("When Phage enters, if you didn't cast it from
// your hand, you lose the game."); player 0 holds Clone. On another board, Phage is in player
// 1's graveyard and player 0 holds Reanimate.
// When: player 0 casts Clone copying Phage; on the other board, reanimates Phage.
// Expect: the Clone was cast from player 0's hand: no one loses; Phage put onto the battlefield
// makes player 0 lose.
#[test]
fn r603_4_a_clone_of_phage_doesnt_lose_and_a_reanimated_phage_does() {
    let t = clone_of("Phage the Untouchable");
    cite!(["603.4", "707.2"]; assert!(!t.g.players[0].lost && !t.g.players[1].lost));
    the_copy(&t, "Phage the Untouchable");

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Reanimate"]).graveyard(1, &["Phage the Untouchable"]).build();
    t.expect_losses(&[0]);
    reanimate(&mut t, "Phage the Untouchable");
    let ended = t.settle();
    cite!(["603.4", "104.3e"]; assert!(t.g.players[0].lost, "never cast: {ended:?}"));
}
