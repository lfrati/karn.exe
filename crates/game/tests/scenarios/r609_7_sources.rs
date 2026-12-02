//! "Black sources and red sources", "a noncreature source you control", "a source an opponent
//! controls", "an activated ability from an artifact source": a source is an object, of any
//! kind and in any zone, described like one (609.7, 120.3, 113.7a).
use crate::support;
use support::*;

// Rules: 609.7, 615.1
// Given: player 0 holds Luminesce ("Prevent all damage that black sources and red sources would
// deal this turn.") and Lightning Bolt, and controls Rod of Ruin (colorless; "{3}, {T}: This
// artifact deals 1 damage to any target.").
// When: player 0 casts Luminesce, then Bolts player 1, then has the Rod deal 1 damage to them.
// Expect: the Bolt's 3 is prevented; the Rod's 1 is not: player 1 is at 19.
#[test]
fn r609_7_luminesce_prevents_damage_from_red_sources_only() {
    let mut t = Board::new(2).hand(0, &["Luminesce", "Lightning Bolt"]).battlefield(0, &["Rod of Ruin"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{W}").cast(0, "Luminesce", vec![], mana_pool("W")).unwrap();
    t.resolve();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["609.7", "615.1"]; assert_eq!(t.g.players[1].life, 20));
    t.mana(0, "{3}").activate(0, "Rod of Ruin", 0, vec![player(1)], mana_pool("CCC")).unwrap();
    t.resolve();
    cite!(["609.7"]; assert_eq!(t.g.players[1].life, 19));
}

// Rules: 609.7, 603.2
// Given: player 0 controls Tamanoa ("Whenever a noncreature source you control deals damage, you
// gain that much life.") and Prodigal Pyromancer (a creature; "{T}: This creature deals 1 damage
// to any target."), and holds Lightning Bolt.
// When: player 0 Bolts player 1, then pings them with the Pyromancer.
// Expect: player 0 gains 3 for the Bolt and nothing for the Pyromancer: 23.
#[test]
fn r609_7_tamanoa_counts_noncreature_sources_you_control() {
    let mut t = Board::new(2).hand(0, &["Lightning Bolt"]).battlefield(0, &["Tamanoa", "Prodigal Pyromancer"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["609.7", "603.2"]; assert_eq!(t.g.players[0].life, 23));
    t.activate(0, "Prodigal Pyromancer", 0, vec![player(1)], mana_pool("")).unwrap();
    t.resolve();
    cite!(["609.7"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (23, 16)));
}

// Rules: 609.7, 603.2
// Given: player 0 controls Retaliator Griffin ("Whenever a source an opponent controls deals
// damage to you, you may put that many +1/+1 counters on this creature."); player 1 holds
// Lightning Bolt.
// When: on player 1's turn, they Bolt player 0; player 0 answers yes.
// Expect: the Griffin is 5/5.
#[test]
fn r609_7_retaliator_griffin_counts_an_opponents_source() {
    let mut t = Board::new(2).hand(1, &["Lightning Bolt"]).battlefield(0, &["Retaliator Griffin"]).fill(10).build();
    t.to_no_combat(1, Part::PrecombatMain);
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![player(0)], mana_pool("R")).unwrap();
    let Boundary::Question(0, _) = t.settle() else { panic!("the Griffin's controller is asked") };
    t.answer(0, Answer::Yes).unwrap();
    t.resolve();
    t.expect().rules(["609.7", "603.2"]).pt("Retaliator Griffin", 5, 5).check();
}

// Rules: 113.7a, 115.1
// Given: player 0 controls Rod of Ruin and Prodigal Pyromancer; player 1 holds two Rust
// ("Counter target activated ability from an artifact source.").
// When: player 0 activates the Pyromancer at player 1, then the Rod.
// Expect: Rust can't target the Pyromancer's ability (a creature's); it counters the Rod's, and
// player 1 is dealt only the Pyromancer's 1.
#[test]
fn r113_7a_rust_counters_an_ability_from_an_artifact_source() {
    let mut t = Board::new(2).battlefield(0, &["Rod of Ruin", "Prodigal Pyromancer"]).hand(1, &["Rust", "Rust"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let rusts: Vec<ObjId> = t.g.players[1].hand.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Rust").collect();
    t.activate(0, "Prodigal Pyromancer", 0, vec![player(1)], mana_pool("")).unwrap();
    let ping = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    t.g.players[1].pool = mana_pool("G");
    cite!(["113.7a", "115.1"]; refused("it doesn't match the target's description"): t.g.act(1, paid("G", Move::Cast { card: rusts[0], targets: vec![vec![Target::Object(ping)]] })));
    t.g.players[1].pool = Default::default();
    t.resolve();
    t.mana(0, "{3}").activate(0, "Rod of Ruin", 0, vec![player(1)], mana_pool("CCC")).unwrap();
    let rod = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    t.g.players[1].pool = mana_pool("G");
    cite!(["113.7a"]; ok: t.g.act(1, paid("G", Move::Cast { card: rusts[0], targets: vec![vec![Target::Object(rod)]] })));
    t.resolve();
    cite!(["113.7a", "701.6b"]; assert_eq!(t.g.players[1].life, 19));
}
