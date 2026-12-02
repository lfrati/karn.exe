//! "If damage would be dealt to this creature, prevent that damage and remove a +1/+1 counter
//! (or that many +1/+1 counters) from it": the prevention takes place as the damage would be
//! dealt, the removal immediately afterward (615.5). Damage that can't be prevented is dealt,
//! and the counters are still removed (615.12). Applied with a damage modifier, the
//! creature's controller chooses the order (616.1).
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool};
use game::legal::Asked;
use game::operation::DamageOption;
use game::state::Answer;
use game::Target;
use ir::Part;

fn board(battlefield: &[(&str, u32)], hand: &[&str]) -> T {
    let mut b = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &battlefield.iter().map(|(n, _)| *n).collect::<Vec<_>>()).hand(0, hand);
    for (name, n) in battlefield { if *n > 0 { b = b.counters(name, "+1/+1", *n); } }
    b.build()
}

fn plus(t: &T, name: &str) -> u32 {
    t.g.counters(Target::Object(t.find_in_battlefield(name))).get("+1/+1").copied().unwrap_or(0)
}

fn bolt(t: &mut T, name: &str) {
    let on = t.find_in_battlefield(name);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(on)], mana_pool("{R}")).unwrap();
}

#[test]
fn r615_5_phantom_nantuko_prevents_the_damage_and_loses_one_counter() {
    let mut t = board(&[("Phantom Nantuko", 2)], &["Lightning Bolt"]);
    bolt(&mut t, "Phantom Nantuko");
    t.resolve();
    let nantuko = t.find_in_battlefield("Phantom Nantuko");
    cite!(["615.1"]; assert_eq!(t.g.obj(nantuko).damage, 0));
    // one counter, however much damage was prevented
    cite!(["615.5"]; assert_eq!(plus(&t, "Phantom Nantuko"), 1));
}

#[test]
fn r615_5_ugins_conjurant_removes_as_many_counters_as_damage_prevented() {
    let mut t = board(&[("Ugin's Conjurant", 5)], &["Lightning Bolt"]);
    bolt(&mut t, "Ugin's Conjurant");
    t.resolve();
    cite!(["615.5"]; assert_eq!(plus(&t, "Ugin's Conjurant"), 2));
    assert_eq!(t.g.obj(t.find_in_battlefield("Ugin's Conjurant")).damage, 0);
}

#[test]
fn r615_1_undergrowth_champion_prevents_only_while_it_has_a_counter() {
    let mut t = board(&[("Undergrowth Champion", 1)], &["Lightning Bolt"]);
    bolt(&mut t, "Undergrowth Champion");
    t.resolve();
    cite!(["615.5"]; assert_eq!(plus(&t, "Undergrowth Champion"), 0));
    assert_eq!(t.g.obj(t.find_in_battlefield("Undergrowth Champion")).damage, 0);

    // without a counter the damage is dealt: 3 to a 2/2
    let mut t = board(&[("Undergrowth Champion", 0)], &["Lightning Bolt"]);
    bolt(&mut t, "Undergrowth Champion");
    t.resolve();
    cite!(["615.1"]; assert!(t.g.battlefield.iter().all(|o| t.g.obj(*o).chars.name != "Undergrowth Champion")));
}

#[test]
fn r615_12_damage_that_cant_be_prevented_is_dealt_and_a_counter_still_removed() {
    let mut t = board(&[("Phantom Nantuko", 5)], &["Flaring Pain", "Lightning Bolt"]);
    t.mana(0, "{1}{R}").cast(0, "Flaring Pain", vec![], mana_pool("{1}{R}")).unwrap();
    t.resolve();
    bolt(&mut t, "Phantom Nantuko");
    t.resolve();
    let nantuko = t.find_in_battlefield("Phantom Nantuko");
    cite!(["615.12"]; assert_eq!(t.g.obj(nantuko).damage, 3));
    cite!(["615.12"]; assert_eq!(plus(&t, "Phantom Nantuko"), 4));
}

#[test]
fn r616_1_the_controller_orders_the_prevention_and_a_doubling() {
    let mut t = board(&[("Ugin's Conjurant", 8), ("Furnace of Rath", 0)], &["Lightning Bolt"]);
    bolt(&mut t, "Ugin's Conjurant");
    let among = match t.settle() {
        Boundary::Question(0, Asked::DamageOrder { among, .. }) => among,
        other => panic!("expected the controller to order the prevention and the doubling: {other:?}"),
    };
    cite!(["616.1"]; assert_eq!(among.len(), 2));
    let pick = |absorb: bool| among.iter().find(|o| matches!(o, DamageOption::Absorb { .. }) == absorb).expect("both offered").clone();
    let mut doubled = t.clone();
    // prevented first: 3 counters
    t.answer(0, Answer::DamageOrder(pick(true))).unwrap().resolve();
    cite!(["616.1e", "615.5"]; assert_eq!(plus(&t, "Ugin's Conjurant"), 5));
    // doubled first: 6 prevented, 6 counters
    doubled.answer(0, Answer::DamageOrder(pick(false))).unwrap().resolve();
    cite!(["616.1e", "615.5"]; assert_eq!(plus(&doubled, "Ugin's Conjurant"), 2));
    assert_eq!(doubled.g.obj(doubled.find_in_battlefield("Ugin's Conjurant")).damage, 0);
}

#[test]
fn r615_5_protean_hydra_triggers_once_for_each_counter_removed() {
    let mut t = board(&[("Protean Hydra", 4)], &["Lightning Bolt"]);
    bolt(&mut t, "Protean Hydra");
    t.resolve();
    cite!(["615.5"]; assert_eq!(plus(&t, "Protean Hydra"), 1));
    // three removed at once: three delayed abilities, two counters each at the end step
    t.to_no_combat(0, Part::End);
    t.resolve();
    cite!(["603.7"]; assert_eq!(plus(&t, "Protean Hydra"), 7));
}
