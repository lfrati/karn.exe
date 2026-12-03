//! "If it entered from your graveyard or you cast it from your graveyard", "if that creature
//! entered from a graveyard": how a permanent came to the battlefield, as the spell it was
//! (601.2a, 400.7d) or from the zone it entered from (603.6a). Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Archfiend's Vessel", "Breathless Knight", "Prized Amalgam", "The Tarrasque", "Phage the Untouchable", "Zombify", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn cast(t: &mut T, name: &str, pool: &str, targets: Vec<Vec<Target>>) {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.players[0].pool = mana_pool(pool);
    t.g.act(0, paid(pool, Move::Cast { card, targets })).unwrap();
    t.resolve();
}

fn zombify(t: &mut T, name: &str) {
    let card = t.find_in(0, Zone::Graveyard, name);
    cast(t, "Zombify", "CCCB", vec![vec![Target::Object(card)]]);
}

// Rules: 603.4, 400.7
// Given: player 0 holds Zombify and has Archfiend's Vessel in their graveyard ("When this creature
// enters, if it entered from your graveyard or you cast it from your graveyard, exile it. If you
// do, create a 5/5 black Demon creature token with flying.").
// When: they return the Vessel with Zombify.
// Expect: it entered from their graveyard: it is exiled and a Demon is created.
#[test]
fn r603_4_archfiends_vessel_from_the_graveyard_becomes_a_demon() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Zombify"]).graveyard(0, &["Archfiend's Vessel"]).build();
    zombify(&mut t, "Archfiend's Vessel");
    t.resolve();
    t.expect().rules(["603.4", "400.7"]).zone(0, Zone::Exile, &["Archfiend's Vessel"]).zone(0, Zone::Battlefield, &["Demon Token"]).check();
}

// Rules: 603.4, 601.2a
// Given: player 0 holds Archfiend's Vessel.
// When: they cast it from their hand.
// Expect: it was neither cast from nor entered from a graveyard: it stays, and there is no Demon.
#[test]
fn r603_4_archfiends_vessel_cast_from_the_hand_stays() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Archfiend's Vessel"]).build();
    cast(&mut t, "Archfiend's Vessel", "B", vec![]);
    t.resolve();
    t.expect().rules(["603.4", "601.2a"]).zone(0, Zone::Battlefield, &["Archfiend's Vessel"]).check();
}

// Rules: 603.4, 400.7
// Given: player 0 controls Breathless Knight ("Whenever this creature or another creature you
// control enters, if that creature entered from a graveyard or you cast it from a graveyard,
// put a +1/+1 counter on this creature."), holds Grizzly Bears and Zombify, and has another
// Grizzly Bears in their graveyard.
// When: they cast the Bears from their hand, then return the other with Zombify.
// Expect: only the second Bears entered from a graveyard: the Knight gets one counter.
#[test]
fn r603_4_breathless_knight_counts_only_a_creature_from_a_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Breathless Knight"]).hand(0, &["Grizzly Bears", "Zombify"])
        .graveyard(0, &["Grizzly Bears"]).build();
    let knight = t.find_in_battlefield("Breathless Knight");
    cast(&mut t, "Grizzly Bears", "CG", vec![]);
    t.resolve();
    cite!(["603.4"]; assert_eq!(t.g.counters(knight).get("+1/+1").copied().unwrap_or(0), 0, "cast from a hand"));
    zombify(&mut t, "Grizzly Bears");
    t.resolve();
    cite!(["603.4", "400.7"]; assert_eq!(t.g.counters(knight).get("+1/+1").copied().unwrap_or(0), 1, "entered from a graveyard"));
}

/// Pass priority and decline attacks and blocks until the stack is empty in the end step.
fn to_end_step(t: &mut T) {
    for _ in 0..200 {
        if t.g.part == Part::End && t.g.stack.is_empty() && t.g.decision.is_none() { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => t.g.act(t.g.priority, Move::Pass).unwrap(),
        };
        if t.g.part == Part::End && t.g.stack.is_empty() { return; }
    }
    panic!("no end step");
}

// Rules: 603.4, 603.7, 400.7
// Given: player 0 has Prized Amalgam ("Whenever a creature enters, if it entered from your
// graveyard or you cast it from your graveyard, return this card from your graveyard to the
// battlefield tapped at the beginning of the next end step.") and Grizzly Bears in their
// graveyard, and holds Zombify and another Grizzly Bears.
// When: they cast the Bears from their hand, then return the other with Zombify, and the turn
// goes to its end step.
// Expect: only the Bears from the graveyard brings the Amalgam back, tapped, at the end step.
#[test]
fn r603_4_prized_amalgam_returns_after_a_creature_from_your_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Grizzly Bears", "Zombify"])
        .graveyard(0, &["Prized Amalgam", "Grizzly Bears"]).build();
    cast(&mut t, "Grizzly Bears", "CG", vec![]);
    t.resolve();
    cite!(["603.4"]; assert!(t.g.stack.is_empty(), "a Bears cast from a hand does not trigger the Amalgam"));
    zombify(&mut t, "Grizzly Bears");
    t.resolve();
    t.expect().rules(["603.7"]).contains(0, Zone::Graveyard, "Prized Amalgam").check();
    to_end_step(&mut t);
    let amalgam = t.find_in(0, Zone::Battlefield, "Prized Amalgam");
    cite!(["603.7", "400.7"]; assert!(t.g.obj(amalgam).tapped));
}

// Rules: 611.3a, 601.2a, 400.7
// Given: player 0 holds The Tarrasque ("The Tarrasque has haste and ward {10} as long as it was
// cast."); on another board, it is in their graveyard and they hold Zombify.
// When: they cast it from their hand; on the other board, they return it with Zombify.
// Expect: the one cast has haste and ward; the one put onto the battlefield was never cast and
// has neither.
#[test]
fn r611_3a_the_tarrasque_has_haste_and_ward_only_if_it_was_cast() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["The Tarrasque"]).build();
    cast(&mut t, "The Tarrasque", "CCCCCCGGG", vec![]);
    t.resolve();
    let tarrasque = t.find_in(0, Zone::Battlefield, "The Tarrasque");
    cite!(["611.3a", "601.2a"]; assert!(t.g.has(tarrasque, "Haste") && t.g.has(tarrasque, "Ward"), "cast"));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Zombify"]).graveyard(0, &["The Tarrasque"]).build();
    zombify(&mut t, "The Tarrasque");
    t.resolve();
    let tarrasque = t.find_in(0, Zone::Battlefield, "The Tarrasque");
    cite!(["611.3a", "400.7"]; assert!(!t.g.has(tarrasque, "Haste") && !t.g.has(tarrasque, "Ward"), "never cast"));
}

// Rules: 603.4, 104.3e, 601.2a
// Given: player 0 holds Phage the Untouchable ("When Phage enters, if you didn't cast it from
// your hand, you lose the game."); on another board, it is in their graveyard and they hold
// Zombify.
// When: they cast it from their hand; on the other board, they return it with Zombify.
// Expect: the one cast from the hand does nothing; the one returned makes them lose.
#[test]
fn r603_4_phage_loses_the_game_unless_cast_from_your_hand() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Phage the Untouchable"]).build();
    cast(&mut t, "Phage the Untouchable", "CCCBBBB", vec![]);
    t.resolve();
    cite!(["603.4", "601.2a"]; assert!(!t.g.players[0].lost, "cast from the hand"));
    t.expect().rules(["603.4"]).zone(0, Zone::Battlefield, &["Phage the Untouchable"]).check();

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Zombify"]).graveyard(0, &["Phage the Untouchable"]).build();
    t.expect_losses(&[0]);
    let phage = t.find_in(0, Zone::Graveyard, "Phage the Untouchable");
    let card = t.find_in(0, Zone::Hand, "Zombify");
    t.g.players[0].pool = mana_pool("CCCB");
    t.g.act(0, paid("CCCB", Move::Cast { card, targets: vec![vec![Target::Object(phage)]] })).unwrap();
    let ended = t.settle();
    cite!(["603.4", "104.3e"]; assert!(t.g.players[0].lost, "never cast: {ended:?}"));
}
