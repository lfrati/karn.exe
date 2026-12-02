//! Review of "prevent that damage and remove counters" (dfe02d9) past the r615_5 checks: combat
//! damage from two blockers at once is one application, one counter (ruling); Phantom Nantuko
//! with no counter left still prevents (ruling) while Undergrowth Champion's prevention stops;
//! Ugin's Conjurant prevents more damage than it has counters and dies with none left (ruling);
//! Oathsworn Knight removes one counter however much is prevented. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Phantom Nantuko", "Ugin's Conjurant", "Undergrowth Champion", "Oathsworn Knight", "Giant Growth", "Lightning Bolt", "Shock", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn plus(t: &T, name: &str) -> u32 {
    t.g.counters(Target::Object(t.find_in_battlefield(name))).get("+1/+1").copied().unwrap_or(0)
}
fn on_battlefield(t: &T, name: &str) -> bool { t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == name) }
fn cast_at(t: &mut T, spell: &str, mana: &str, units: &str, name: &str) {
    let on = t.find_in_battlefield(name);
    t.mana(0, mana).cast(0, spell, vec![Tgt::Object(on)], mana_pool(units)).unwrap();
    t.resolve();
}

// Rules: 615.5, 510.2
// Given: player 0's Phantom Nantuko with two +1/+1 counters (2/2) and Oathsworn Knight with four
// (4/4); player 1's two Grizzly Bears.
// When: both attack; both Bears block the Nantuko, on another board the Knight.
// Expect: the two Bears' combat damage is dealt at once: all of it prevented, one counter removed
// (ruling): the Nantuko at one counter, the Knight at three.
#[test]
fn r615_5_two_blockers_at_once_remove_one_counter() {
    for (attacker, before) in [("Phantom Nantuko", 2), ("Oathsworn Knight", 4)] {
        let mut t = Board::new(2).fill(5).battlefield(0, &[attacker]).counters(attacker, "+1/+1", before).battlefield(1, &["Grizzly Bears", "Grizzly Bears"]).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let a = t.find_in_battlefield(attacker);
        let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
        t.pass_all();
        for _ in 0..200 {
            if t.g.part == Part::PostcombatMain && t.g.stack.is_empty() { break; }
            match t.g.decision.clone() {
                Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![(a, Target::Player(1))])).unwrap(); }
                Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(bears.iter().map(|b| (*b, a)).collect())).unwrap(),
                _ => match t.asked() {
                    Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                    // its power split between the two blockers
                    Some((p, Asked::Divide { amount, .. })) => t.g.act(p, Move::Divide(vec![(Target::Object(bears[0]), amount - amount / 2), (Target::Object(bears[1]), amount / 2)])).unwrap(),
                    // the Knight's 2 and 2 kill both Bears
                    Some((p, Asked::OrderCards { cards, .. })) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
                    other => panic!("{attacker}: unexpected {other:?}"),
                },
            }
        }
        cite!(["615.5"]; case: attacker; assert_eq!((plus(&t, attacker), t.g.obj(a).damage), (before - 1, 0)));
    }
}

// Rules: 615.1, 613.4c
// Given: player 0's Phantom Nantuko and Undergrowth Champion, each with one +1/+1 counter, each
// given +3/+3 by Giant Growth.
// When: each is dealt 3 by Lightning Bolt, then 2 by Shock.
// Expect: the Bolt is prevented and the last counter removed from each. With none left, the
// Nantuko still prevents the Shock (ruling); the Champion, "while it has a +1/+1 counter", is
// dealt it: 2 damage on a 5/5.
#[test]
fn r615_1_with_no_counter_left_the_nantuko_still_prevents_and_the_champion_does_not() {
    for (creature, damage) in [("Phantom Nantuko", 0), ("Undergrowth Champion", 2)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &[creature]).counters(creature, "+1/+1", 1)
            .hand(0, &["Giant Growth", "Lightning Bolt", "Shock"]).build();
        cast_at(&mut t, "Giant Growth", "{G}", "G", creature);
        cast_at(&mut t, "Lightning Bolt", "{R}", "R", creature);
        cite!(["615.5"]; case: creature; assert_eq!(plus(&t, creature), 0));
        cast_at(&mut t, "Shock", "{R}", "R", creature);
        let c = t.find_in_battlefield(creature);
        cite!(["615.1"]; case: creature; assert_eq!(t.g.obj(c).damage, damage));
    }
}

// Rules: 615.5, 704.5f
// Given: player 0's Ugin's Conjurant with two +1/+1 counters; on another board, with two and
// Giant Growth.
// When: Lightning Bolt deals it 3.
// Expect: all 3 prevented and both counters removed (ruling): a 0/0 put into the graveyard; with
// Giant Growth, a 3/3 with no damage, which a Shock then damages (no counter, no prevention).
#[test]
fn r615_5_ugins_conjurant_prevents_more_than_its_counters() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Ugin's Conjurant"]).counters("Ugin's Conjurant", "+1/+1", 2).hand(0, &["Lightning Bolt"]).build();
    cast_at(&mut t, "Lightning Bolt", "{R}", "R", "Ugin's Conjurant");
    cite!(["704.5f"]; assert!(!on_battlefield(&t, "Ugin's Conjurant")));
    t.expect().rules(["615.5", "704.5f"]).zone(0, Zone::Graveyard, &["Lightning Bolt", "Ugin's Conjurant"]).check();

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Ugin's Conjurant"]).counters("Ugin's Conjurant", "+1/+1", 2)
        .hand(0, &["Giant Growth", "Lightning Bolt", "Shock"]).build();
    cast_at(&mut t, "Giant Growth", "{G}", "G", "Ugin's Conjurant");
    cast_at(&mut t, "Lightning Bolt", "{R}", "R", "Ugin's Conjurant");
    let c = t.find_in_battlefield("Ugin's Conjurant");
    cite!(["615.5"]; assert_eq!((plus(&t, "Ugin's Conjurant"), t.g.obj(c).damage), (0, 0)));
    t.expect().rules(["613.4c"]).pt("Ugin's Conjurant", 3, 3).check();
    cast_at(&mut t, "Shock", "{R}", "R", "Ugin's Conjurant");
    cite!(["615.1"]; assert_eq!(t.g.obj(c).damage, 2));
}

// Rules: 615.5
// Given: player 0's Oathsworn Knight with four +1/+1 counters.
// When: Lightning Bolt deals it 3.
// Expect: all of it prevented, one counter removed, however much damage (ruling): three left.
#[test]
fn r615_5_oathsworn_knight_removes_one_counter_for_any_amount() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Oathsworn Knight"]).counters("Oathsworn Knight", "+1/+1", 4).hand(0, &["Lightning Bolt"]).build();
    cast_at(&mut t, "Lightning Bolt", "{R}", "R", "Oathsworn Knight");
    let k = t.find_in_battlefield("Oathsworn Knight");
    cite!(["615.5"]; assert_eq!((plus(&t, "Oathsworn Knight"), t.g.obj(k).damage), (3, 0)));
}
