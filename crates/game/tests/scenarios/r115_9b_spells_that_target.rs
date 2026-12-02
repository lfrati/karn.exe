//! "A spell that targets this creature", "a spell that targets you or a permanent you control":
//! a spell whose targets include the one named, or one so described (115.9b).
use crate::support;
use support::*;

/// Cast the first card of this name in that player's hand at one object, paying this mana.
fn cast_at(t: &mut T, p: usize, name: &str, at: ObjId, cost: &str, pool: &str) {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    t.mana(p, cost);
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(at)]] }))).unwrap();
}

fn soldiers(t: &T) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Soldier Token").count() }

// Rules: 115.9b, 207.2c, 603.2
// Given: player 0 controls Akroan Crusader ("Heroic — Whenever you cast a spell that targets this
// creature, create a 1/1 red Soldier creature token with haste.") and Grizzly Bears, and holds two
// Titanic Growth.
// When: player 0 casts one Titanic Growth at the Bears, then the other at the Crusader.
// Expect: no Soldier for the first; one for the second, and the Crusader is 5/5.
#[test]
fn r115_9b_heroic_asks_whether_this_creature_is_a_target() {
    let mut t = Board::new(2).hand(0, &["Titanic Growth", "Titanic Growth"]).battlefield(0, &["Akroan Crusader", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast_at(&mut t, 0, "Titanic Growth", bears, "{1}{G}", "CG");
    cite!(["115.9b"]; assert_eq!(t.g.stack.len(), 1));
    t.resolve();
    cite!(["115.9b"]; assert_eq!(soldiers(&t), 0));
    let crusader = t.find_in_battlefield("Akroan Crusader");
    cast_at(&mut t, 0, "Titanic Growth", crusader, "{1}{G}", "CG");
    cite!(["115.9b", "603.2"]; assert_eq!(t.g.stack.len(), 2));
    t.resolve();
    t.resolve();
    cite!(["115.9b"]; assert_eq!(soldiers(&t), 1));
    t.expect().rules(["115.9b"]).pt("Akroan Crusader", 5, 5).check();
}

// Rules: 115.9b
// Given: player 1 controls Grizzly Bears and holds Hindering Light ("Counter target spell that
// targets you or a permanent you control."); player 0 controls Hill Giant and holds Murder and
// Titanic Growth.
// When: player 0 casts Titanic Growth at the Giant; then, after it resolves, Murder at the Bears.
// Expect: Hindering Light can't target the Growth, which targets only player 0's creature; it
// can target and counter the Murder, and the Bears survive.
#[test]
fn r115_9b_hindering_light_asks_what_the_spell_targets() {
    let mut t = Board::new(2).hand(0, &["Titanic Growth", "Murder"]).battlefield(0, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).hand(1, &["Hindering Light"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let light = t.find_in(1, Zone::Hand, "Hindering Light");
    let giant = t.find_in_battlefield("Hill Giant");
    cast_at(&mut t, 0, "Titanic Growth", giant, "{1}{G}", "CG");
    let growth = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    t.g.players[1].pool = mana_pool("WU");
    cite!(["115.9b"]; refused("it doesn't match the target's description"): t.g.act(1, paid("WU", Move::Cast { card: light, targets: vec![vec![Target::Object(growth)]] })));
    t.g.players[1].pool = Default::default();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast_at(&mut t, 0, "Murder", bears, "{1}{B}{B}", "CBB");
    let murder = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    t.g.players[1].pool = mana_pool("WU");
    cite!(["115.9b"]; ok: t.g.act(1, paid("WU", Move::Cast { card: light, targets: vec![vec![Target::Object(murder)]] })));
    t.pass_all();
    t.expect().rules(["115.9b", "701.6a"]).contains(1, Zone::Battlefield, "Grizzly Bears").contains(0, Zone::Graveyard, "Murder").check();
}

// Rules: 115.9b, 603.2
// Given: player 0 controls Storm, Windrider ("Whenever you cast a spell that targets one or more
// creatures, those creatures gain flying until end of turn.") and Grizzly Bears, and holds
// Titanic Growth.
// When: player 0 casts Titanic Growth at the Bears.
// Expect: the trigger gives the Bears flying, not the spell or Storm.
#[test]
fn r115_9b_storm_windrider_gives_the_targeted_creatures_flying() {
    let mut t = Board::new(2).hand(0, &["Titanic Growth"]).battlefield(0, &["Storm, Windrider", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast_at(&mut t, 0, "Titanic Growth", bears, "{1}{G}", "CG");
    cite!(["603.2"]; assert_eq!(t.g.stack.len(), 2));
    t.resolve();
    cite!(["115.9b"]; assert!(t.g.has(bears, "Flying")));
    t.expect().rules(["115.9b"]).pt("Grizzly Bears", 6, 6).check();
}

// Rules: 115.9b, 114.1
// Given: player 0 controls Dack Fayden with 6 loyalty; player 1 controls Grizzly Bears; player 0
// holds Titanic Growth.
// When: player 0 uses Dack's −6 for the emblem ("Whenever you cast a spell that targets one or
// more permanents, gain control of those permanents."), then casts Titanic Growth at the Bears.
// Expect: player 0 controls the Bears.
#[test]
fn r115_9b_dack_faydens_emblem_takes_the_targeted_permanents() {
    let mut t = Board::new(2).hand(0, &["Titanic Growth"]).battlefield(0, &["Dack Fayden"]).counters("Dack Fayden", "loyalty", 6).battlefield(1, &["Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.activate(0, "Dack Fayden", 2, vec![], mana_pool("")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast_at(&mut t, 0, "Titanic Growth", bears, "{1}{G}", "CG");
    t.resolve();
    cite!(["115.9b", "114.1"]; assert_eq!(t.g.controller(bears), 0));
}
