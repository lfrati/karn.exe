//! Review of "sources" (de45f2b): the source of damage from a spell is the spell, from an
//! ability the object whose ability it is, as it last existed if it has left (113.7a, 609.7),
//! and in combat the creature; "that source's controller" is the controller of that object.
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Luminesce", "Light of Sanction", "Phyrexian Obliterator", "Reaper of Sheoldred", "Prodigal Pyromancer", "Murder",
        "Lightning Bolt", "Grizzly Bears", "Island", "Swamp", "Mountain"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player `p` has their Prodigal Pyromancer ("{T}: This creature deals 1 damage to any target.")
/// deal 1 to `at`; in response the other player Murders the Pyromancer; everything resolves.
fn ping_then_murder(t: &mut T, p: usize, at: Target) {
    let pyro = t.find_in_battlefield("Prodigal Pyromancer");
    t.g.act(p, Move::Activate { source: pyro, ability: 0, targets: vec![vec![at]], paying: vec![] }).unwrap();
    t.g.act(p, Move::Pass).unwrap();
    let q = 1 - p;
    let murder = t.find_in(q, Zone::Hand, "Murder");
    t.mana(q, "{1}{B}{B}");
    t.g.act(q, paid("CBB", Move::Cast { card: murder, targets: vec![vec![Target::Object(pyro)]] })).unwrap();
    while !t.g.stack.is_empty() { t.pass_all(); }
    assert_eq!(t.g.obj(pyro).zone, Zone::Gone, "the Pyromancer died first");
}

// Rules: 113.7a, 609.7, 615.1
// Given: Luminesce ("Prevent all damage that black sources and red sources would deal this
// turn.") has resolved; player 0 controls Prodigal Pyromancer (red); player 1 holds Murder.
// When: the Pyromancer pings player 1, and player 1 Murders it in response; on another board, the
// same without Luminesce.
// Expect: the ability's source is the Pyromancer as it last existed, red: the 1 is prevented, 20;
// without Luminesce the ability still resolves, 19.
#[test]
fn r113_7a_luminesce_prevents_damage_from_an_ability_whose_red_source_has_left() {
    for luminesce in [true, false] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Luminesce"]).battlefield(0, &["Prodigal Pyromancer"]).hand(1, &["Murder"]).build();
        if luminesce {
            t.mana(0, "{W}").cast(0, "Luminesce", vec![], mana_pool("W")).unwrap();
            t.resolve();
        }
        ping_then_murder(&mut t, 0, Target::Player(1));
        cite!(["113.7a", "609.7", "615.1"]; case: luminesce; assert_eq!(t.g.players[1].life, if luminesce { 20 } else { 19 }));
    }
}

// Rules: 609.7, 120.3
// Given: player 0 controls Phyrexian Obliterator (5/5; "Whenever a source deals damage to this
// creature, that source's controller sacrifices that many permanents.") and two Swamps; player 1
// controls three Islands and a Swamp and holds Lightning Bolt.
// When: player 1 Bolts the Obliterator.
// Expect: the Bolt is the source, player 1 its controller: player 1 sacrifices three permanents,
// and player 0 none.
#[test]
fn r609_7_obliterator_makes_a_spells_controller_sacrifice() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Phyrexian Obliterator", "Swamp", "Swamp"]).battlefield(1, &["Island", "Island", "Island", "Swamp"])
        .hand(1, &["Lightning Bolt"]).build();
    let obliterator = t.find_in_battlefield("Phyrexian Obliterator");
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(obliterator)], mana_pool("R")).unwrap();
    for _ in 0..20 {
        if t.g.stack.is_empty() && t.g.decision.is_none() { break; }
        match t.asked() {
            Some((p, game::legal::Asked::Objects { among, count, .. })) => { t.g.act(p, Move::Choose(Answer::Objects(among[..count].to_vec()))).unwrap(); }
            Some((p, game::legal::Asked::OrderCards { cards, .. })) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Some((_, game::legal::Asked::Priority)) | None => { t.pass_all(); }
            Some(other) => panic!("unexpected {other:?}"),
        }
    }
    let left = |p: usize| t.g.battlefield.iter().filter(|o| t.g.controller(**o) == p).count();
    cite!(["609.7", "120.3"]; assert_eq!((left(0), left(1)), (3, 1)));
    assert_eq!(t.g.obj(obliterator).damage, 3);
}

// Rules: 113.7a, 609.7
// Given: player 0 controls Reaper of Sheoldred ("Whenever a source deals damage to this creature,
// that source's controller gets a poison counter."); player 1 controls Prodigal Pyromancer; player
// 0 holds Murder.
// When: player 1's Pyromancer pings the Reaper, and player 0 Murders the Pyromancer in response.
// Expect: the source's controller, as it last existed, is player 1: one poison counter for them.
#[test]
fn r113_7a_reaper_poisons_the_controller_of_a_source_that_has_left() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Reaper of Sheoldred"]).battlefield(1, &["Prodigal Pyromancer"]).hand(0, &["Murder"]).build();
    let reaper = t.find_in_battlefield("Reaper of Sheoldred");
    t.g.act(0, Move::Pass).unwrap();
    ping_then_murder(&mut t, 1, Target::Object(reaper));
    cite!(["113.7a", "609.7"]; assert_eq!((t.g.players[0].counters.get("poison").copied().unwrap_or(0), t.g.players[1].counters.get("poison").copied().unwrap_or(0)), (0, 1)));
}

// Rules: 609.7, 615.1
// Given: player 0 controls Light of Sanction ("Prevent all damage that would be dealt to creatures
// you control by sources you control.") and Grizzly Bears, and holds two Lightning Bolts; player
// 1 holds a Lightning Bolt.
// When: player 0 Bolts their Bears; then player 1 Bolts them.
// Expect: player 0's Bolt is prevented; player 1's kills the Bears.
#[test]
fn r609_7_light_of_sanction_prevents_only_its_controllers_sources() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Light of Sanction", "Grizzly Bears"]).hand(0, &["Lightning Bolt"])
        .hand(1, &["Lightning Bolt"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["609.7", "615.1"]; assert_eq!((t.g.obj(bears).zone, t.g.obj(bears).damage), (Zone::Battlefield, 0)));
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    t.resolve();
    t.expect().rules(["609.7"]).contains(0, Zone::Graveyard, "Grizzly Bears").check();
}
