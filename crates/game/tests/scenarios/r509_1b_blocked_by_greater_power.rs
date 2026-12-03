//! "can't be blocked by creatures with greater power": a creature whose power is greater than
//! that of the creature that can't be blocked can't block it (509.1b, 208.1), said by a static
//! ability or an effect. A supertype an effect gives is gained, the others kept (205.4b).
//! Every card is read from its Oracle text.
use crate::support::{Board, cite};
use game::legal::Asked;
use game::state::{Answer, Decision};
use game::{Move, Target};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Prehistoric Pet", "Ant-Man, Elusive Avenger", "Tadeas, Juniper Ascendant", "Leyline of Singularity", "On Serra's Wings"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Prehistoric Pet (1/2): "This creature can't be blocked by creatures with greater power."
#[test]
fn r509_1b_a_creature_with_greater_power_cant_block_it() {
    let t = Board::new(2).battlefield(0, &["Prehistoric Pet"]).battlefield(1, &["Grizzly Bears", "Memnite"]).build();
    let (pet, bears, memnite) = (t.find_in_battlefield("Prehistoric Pet"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Memnite"));
    cite!(["509.1b", "208.1"]; assert!(t.g.cant_block(bears, pet, &[bears])));
    // Memnite's power, 1, is not greater
    cite!(["509.1b", "208.1"]; assert!(!t.g.cant_block(memnite, pet, &[memnite])));
    // only blocking the Pet: it may block the Bears
    cite!(["509.1b"]; assert!(!t.g.cant_block(pet, bears, &[pet])));
}

/// Tadeas, Juniper Ascendant (1/3, reach): "Whenever a creature you control with reach
/// attacks, untap it and it can't be blocked by creatures with greater power this combat."
#[test]
fn r509_1b_an_effect_says_it_cant_be_blocked_by_creatures_with_greater_power_this_combat() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Tadeas, Juniper Ascendant"]).battlefield(1, &["Grizzly Bears", "Memnite"]).build();
    let (tadeas, bears, memnite) = (t.find_in_battlefield("Tadeas, Juniper Ascendant"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Memnite"));
    cite!(["509.1a"]; assert!(!t.g.cant_block(bears, tadeas, &[bears])));
    while t.g.decision != Some(Decision::Attackers { player: 0 }) { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.act(0, Move::Attack(vec![(tadeas, Target::Player(1))])).unwrap();
    while t.g.decision != Some(Decision::Blockers { player: 1 }) {
        match t.g.asked() {
            Some((0, Asked::Targets { .. })) => t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(tadeas)]])).unwrap(),
            Some((0, Asked::Objects { among, .. })) => { let first = among[0]; t.answer(0, Answer::Objects(vec![first])).unwrap(); }
            _ => t.g.act(t.g.priority, Move::Pass).unwrap(),
        }
    }
    cite!(["509.1b", "208.1"]; assert!(t.g.cant_block(bears, tadeas, &[bears])));
    cite!(["509.1b", "208.1"]; assert!(!t.g.cant_block(memnite, tadeas, &[memnite])));
    cite!(["509.1b"]; refused("Tadeas, Juniper Ascendant says it can't, or not that way (509.1b)"): t.g.act(1, Move::Block(vec![(bears, tadeas)])));
    cite!(["509.1b"]; ok: t.g.act(1, Move::Block(vec![(memnite, tadeas)])));
}

fn legendary(t: &crate::support::T, name: &str) -> bool {
    t.g.seen(t.find_in_battlefield(name), None).supertypes.contains(&ir::Supertype::Legendary)
}

/// Leyline of Singularity: "All nonland permanents are legendary."
#[test]
fn r205_4b_nonland_permanents_gain_legendary() {
    let t = Board::new(2).battlefield(0, &["Leyline of Singularity", "Grizzly Bears", "Snow-Covered Forest"]).battlefield(1, &["Memnite"]).build();
    cite!(["205.4b"]; assert!(legendary(&t, "Grizzly Bears") && legendary(&t, "Memnite") && legendary(&t, "Leyline of Singularity")));
    cite!(["205.4b"]; assert!(!legendary(&t, "Snow-Covered Forest")));
}

/// On Serra's Wings on a snow creature: "Enchanted creature is legendary, …"; it stays snow.
#[test]
fn r205_4b_a_gained_supertype_keeps_the_others() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Boreal Druid"]).hand(0, &["On Serra's Wings"]).build();
    t.mana(0, "{3}{W}");
    t.cast(0, "On Serra's Wings", vec![crate::support::on(0, game::Zone::Battlefield, "Boreal Druid")], crate::support::mana_pool("{3}{W}")).unwrap();
    t.resolve();
    let druid = t.g.seen(t.find_in_battlefield("Boreal Druid"), None);
    cite!(["205.4b"]; assert!(druid.supertypes.contains(&ir::Supertype::Legendary)));
    cite!(["205.4b"]; assert!(druid.supertypes.contains(&ir::Supertype::Snow)));
}
