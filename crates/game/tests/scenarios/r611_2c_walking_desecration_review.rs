//! Review of Walking Desecration ("{B}, {T}: Creatures of the creature type of your choice attack
//! this turn if able.", 4510329) past the r608_2d check: the effect changes no characteristics,
//! so it is a rule of the game for the turn and reaches creatures of the type that arrive after
//! it resolves (611.2c; Goblin Diplomats' ruling on the same effect). Every card is read from its
//! Oracle text.
use crate::support::*;
use game::binding::{Kind, Value};
use ir::Subtype;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Walking Desecration", "Raging Goblin", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 611.2c, 508.1d
// Given: player 1 controls Raging Goblin (Goblin, haste) and Grizzly Bears and holds a second
// Raging Goblin; player 0 controls Walking Desecration.
// When: in player 1's main phase player 0 activates it and chooses Goblin; then player 1 casts the
// second Goblin; player 1 declares attackers.
// Expect: both Goblins must attack, the one that arrived after too: declaring none, or only the
// first, is refused; both Goblins without the Bears is accepted.
#[test]
fn r611_2c_walking_desecration_reaches_a_goblin_that_arrives_after() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Walking Desecration"]).battlefield(1, &["Raging Goblin", "Grizzly Bears"])
        .hand(1, &["Raging Goblin"]).build();
    let (desecration, old) = (t.find_in_battlefield("Walking Desecration"), t.find_in_battlefield("Raging Goblin"));
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{B}");
    t.g.act(0, paid("B", Move::Activate { source: desecration, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    for _ in 0..10 {
        match t.asked() {
            Some((0, Asked::Value { kind: Kind::CreatureType, .. })) => { t.g.act(0, Move::Choose(Answer::Value(Value::CreatureType(Subtype::from_name("Goblin").unwrap())))).unwrap(); }
            _ if t.g.stack.is_empty() => break,
            _ => { t.pass_all(); }
        }
    }
    assert!(t.g.stack.is_empty() && t.g.obj(desecration).tapped);
    t.mana(1, "{R}").cast(1, "Raging Goblin", vec![], mana_pool("R")).unwrap();
    t.pass_all();
    let new = t.g.battlefield.iter().copied().find(|o| *o != old && t.g.obj(*o).chars.name == "Raging Goblin").expect("the second Goblin");
    for _ in 0..10 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { break; }
        t.g.act(t.g.priority, Move::Pass).unwrap();
    }
    let attack = |list: Vec<ObjId>| Move::Attack(list.into_iter().map(|o| (o, Target::Player(0))).collect());
    cite!(["508.1d"]; refused("attacks if able"): t.g.clone().act(1, attack(vec![])));
    cite!(["611.2c", "508.1d"]; refused("attacks if able"): t.g.clone().act(1, attack(vec![old])));
    cite!(["611.2c", "508.1d"]; ok: t.g.clone().act(1, attack(vec![old, new])));
}
