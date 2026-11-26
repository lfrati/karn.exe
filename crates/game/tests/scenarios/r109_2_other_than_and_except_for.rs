//! "each creature other than Massacre Girl", "each creature except for creatures you control
//! with flying": a description that leaves out one named object, or every object another
//! description names (109.2).
use crate::support;
use support::*;

// Rules: 109.2, 120.3
// Given: player 0 controls Wind Drake (2/2 flying) and Grizzly Bears; player 1 controls Wind
// Drake.
// When: player 0 casts Flame Sweep ("deals 2 damage to each creature except for creatures you
// control with flying").
// Expect: player 0's Drake lives; the Bears and player 1's Drake die (Flame Sweep ruling).
#[test]
fn r109_2_flame_sweep_spares_only_your_flyers() {
    let mut t = Board::new(2).hand(0, &["Flame Sweep"]).battlefield(0, &["Wind Drake", "Grizzly Bears"]).battlefield(1, &["Wind Drake"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}{R}").cast(0, "Flame Sweep", vec![], mana_pool("CCR")).unwrap();
    t.resolve();
    t.expect().rules(["109.2", "120.3", "704.5g"])
        .contains(0, Zone::Battlefield, "Wind Drake").contains(0, Zone::Graveyard, "Grizzly Bears")
        .contains(1, Zone::Graveyard, "Wind Drake").check();
}

// Rules: 109.2, 603.7, 704.5f
// Given: player 0 holds Massacre Girl (4/4; "When Massacre Girl enters, each other creature gets
// -1/-1 until end of turn. Whenever a creature dies this turn, each creature other than Massacre
// Girl gets -1/-1 until end of turn."); player 1 controls Llanowar Elves (1/1), Grizzly Bears
// (2/2) and Hill Giant (3/3).
// When: player 0 casts Massacre Girl.
// Expect: the Elves die, then the Bears, then the Giant; Massacre Girl is still 4/4.
#[test]
fn r109_2_massacre_girl_spares_only_herself() {
    let mut t = Board::new(2).hand(0, &["Massacre Girl"]).battlefield(1, &["Llanowar Elves", "Grizzly Bears", "Hill Giant"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{3}{B}{B}").cast(0, "Massacre Girl", vec![], mana_pool("CCCBB")).unwrap();
    t.resolve();
    t.expect().rules(["109.2", "603.7", "704.5f"])
        .contains(1, Zone::Graveyard, "Llanowar Elves").contains(1, Zone::Graveyard, "Grizzly Bears").contains(1, Zone::Graveyard, "Hill Giant")
        .pt("Massacre Girl", 4, 4).check();
}
