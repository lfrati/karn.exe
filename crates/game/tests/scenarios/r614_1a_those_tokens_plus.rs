//! "If one or more tokens would be created under your control, those tokens plus that many 1/1
//! green Squirrel creature tokens are created instead." (Chatterfang, Squirrel General), "If you
//! would create one or more Treasure tokens, instead create those tokens plus an additional
//! Treasure token." (Xorn): replacements of a token creation that add to it (614.1a).
use crate::support::*;

fn made(t: &T, name: &str) -> usize {
    t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == format!("{name} Token")).count()
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chatterfang, Squirrel General", "Xorn", "Raise the Alarm", "Strike It Rich"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn cast(permanent: &str, spell: &str, cost: &str) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &[permanent]).hand(0, &[spell]).build();
    t.mana(0, cost).cast(0, spell, vec![], mana_pool(cost)).unwrap();
    t.resolve();
    t
}

// Rules: 614.1a
// Given: Chatterfang on player 0's battlefield.
// When: player 0 casts Raise the Alarm, two Soldiers.
// Expect: the two Soldiers and two Squirrels are created.
#[test]
fn r614_1a_chatterfang_adds_that_many_squirrels() {
    let t = cast("Chatterfang, Squirrel General", "Raise the Alarm", "{1}{W}");
    cite!(["614.1a"]; assert_eq!((made(&t, "Soldier"), made(&t, "Squirrel")), (2, 2)));
    let squirrel = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == "Squirrel Token").unwrap();
    cite!(["111.4"]; assert_eq!((t.g.power(squirrel), t.g.toughness(squirrel)), (Some(1), Some(1))));
}

// Rules: 614.1a
// Given: Chatterfang.
// When: player 0 casts Strike It Rich, a Treasure.
// Expect: the Treasure and one Squirrel.
#[test]
fn r614_1a_chatterfang_adds_a_squirrel_for_a_treasure() {
    let t = cast("Chatterfang, Squirrel General", "Strike It Rich", "{R}");
    cite!(["614.1a"]; assert_eq!((made(&t, "Treasure"), made(&t, "Squirrel")), (1, 1)));
}

// Rules: 614.1a
// Given: Xorn.
// When: player 0 casts Strike It Rich; in another game, Raise the Alarm.
// Expect: two Treasures; the Soldiers, no Treasures, are not added to.
#[test]
fn r614_1a_xorn_adds_a_treasure_only_to_treasures() {
    let t = cast("Xorn", "Strike It Rich", "{R}");
    cite!(["614.1a"]; assert_eq!(made(&t, "Treasure"), 2));
    let t = cast("Xorn", "Raise the Alarm", "{1}{W}");
    cite!(["614.1a"]; assert_eq!((made(&t, "Soldier"), made(&t, "Treasure")), (2, 0)));
}
