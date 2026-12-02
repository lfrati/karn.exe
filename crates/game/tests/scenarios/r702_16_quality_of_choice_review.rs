//! Review of protection from a quality chosen as it resolves (b80dde5): what the creature already
//! has attached with the chosen quality comes off (702.16c, 704.5m, 704.5n), and the effect's
//! other parts still apply. Every card is read from its Oracle text.
use crate::support::*;
use game::binding::{Besides, Value};
use game::legal::Asked;
use ir::{Ability, Color};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Giver of Runes", "Razor Barrier", "Angelic Intervention", "Bonesplitter", "Pacifism", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Equips Bonesplitter ("Equipped creature gets +2/+0. Equip {1}") to player 0's Grizzly Bears.
fn equip(t: &mut T) -> (ObjId, ObjId) {
    let (splitter, bears) = (t.find_in_battlefield("Bonesplitter"), t.find_in_battlefield("Grizzly Bears"));
    let ability = t.g.abilities(splitter).iter().position(|a| matches!(&**a, Ability::Activated { .. })).expect("equip");
    t.mana(0, "{1}");
    t.g.act(0, paid("C", Move::Activate { source: splitter, ability, targets: vec![vec![Target::Object(bears)]], paying: vec![] })).unwrap();
    t.resolve();
    assert_eq!((t.g.attached_to(splitter), t.g.power(bears)), (Some(Target::Object(bears)), Some(4)));
    (splitter, bears)
}
/// Passes until the quality is asked, and chooses `quality`; then resolves the rest.
fn choose(t: &mut T, quality: Value) {
    for _ in 0..10 {
        match t.g.asked() {
            Some((0, Asked::Value { .. })) => { t.g.act(0, Move::Choose(Answer::Value(quality))).unwrap(); t.resolve(); return; }
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("never asked the quality");
}

// Rules: 702.16c, 704.5n, 105.2c
// Given: player 0 controls Giver of Runes ("{T}: Another target creature you control gains
// protection from colorless or from the color of your choice until end of turn.") and Grizzly
// Bears equipped with Bonesplitter (colorless).
// When: the Giver targets the Bears, and player 0 chooses colorless.
// Expect: the Bears can't be equipped by a colorless Equipment: Bonesplitter becomes unattached and
// stays on the battlefield; the Bears are 2/2.
#[test]
fn r704_5n_protection_from_colorless_knocks_off_a_colorless_equipment() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Giver of Runes", "Grizzly Bears", "Bonesplitter"]).build();
    let (splitter, bears) = equip(&mut t);
    let giver = t.find_in_battlefield("Giver of Runes");
    t.g.act(0, Move::Activate { source: giver, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }).unwrap();
    choose(&mut t, Value::Besides(Besides::Colorless));
    cite!(["702.16c", "704.5n"]; assert_eq!(t.g.attached_to(splitter), None));
    cite!(["704.5n"]; assert_eq!((t.g.obj(splitter).zone, t.g.power(bears)), (Zone::Battlefield, Some(2))));
}

// Rules: 702.16c, 704.5m
// Given: player 0 controls Grizzly Bears enchanted by player 1's Pacifism (white; "Enchanted
// creature can't attack or block.") and holds Razor Barrier ("Target permanent you control gains
// protection from artifacts or from the color of your choice until end of turn.").
// When: player 0 casts Razor Barrier at the Bears and chooses white.
// Expect: Pacifism is put into player 1's graveyard, and the Bears can attack.
#[test]
fn r704_5m_protection_from_the_chosen_color_knocks_off_an_aura() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(1, &["Pacifism"]).hand(0, &["Razor Barrier"]).active(1).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(1, "{1}{W}").cast(1, "Pacifism", vec![Tgt::Object(bears)], mana_pool("CW")).unwrap();
    t.resolve();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{1}{W}").cast(0, "Razor Barrier", vec![Tgt::Object(bears)], mana_pool("CW")).unwrap();
    choose(&mut t, Value::Color(Color::White));
    t.expect().rules(["702.16c", "704.5m"]).contains(1, Zone::Graveyard, "Pacifism").check();
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { break; }
        let p = t.g.decision_maker(t.g.priority);
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["704.5m", "508.1"]; ok: t.g.act(0, Move::Attack(vec![(bears, Target::Player(1))])));
}

// Rules: 702.16c, 704.5n, 608.2c
// Given: player 0 controls Grizzly Bears equipped with Bonesplitter and holds Angelic Intervention
// ("… gains protection from colorless or from the color of your choice until end of turn. If it's
// a creature, put a +1/+1 counter on it.").
// When: player 0 casts it at the Bears and chooses colorless.
// Expect: the Bears get the counter, and Bonesplitter comes off: 3/3.
#[test]
fn r608_2c_angelic_intervention_protects_and_puts_the_counter() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Bonesplitter"]).hand(0, &["Angelic Intervention"]).build();
    let (splitter, bears) = equip(&mut t);
    t.mana(0, "{1}{W}").cast(0, "Angelic Intervention", vec![Tgt::Object(bears)], mana_pool("CW")).unwrap();
    choose(&mut t, Value::Besides(Besides::Colorless));
    cite!(["704.5n"]; assert_eq!(t.g.attached_to(splitter), None));
    cite!(["608.2c"]; assert_eq!(t.g.power(bears), Some(3)));
    t.expect().rules(["608.2c"]).counters("Grizzly Bears", "+1/+1", 1).check();
}
