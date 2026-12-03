//! "If that mana is spent on an instant or sorcery spell, that spell can't be countered."
//! (Boseiju, Who Shelters All), "If that mana is spent on a creature spell, it gains haste."
//! (Hall of the Bandit Lord), "If that mana is spent on a multicolored creature spell, that
//! creature enters with an additional +1/+1 counter on it." (Guildmages' Forum): an effect of
//! mana on the spell it is spent on (106.6), not a triggered ability. The spell has it as it
//! becomes cast; the permanent it becomes, as it enters.
use crate::support::*;
use game::state::Pool;
use ir::Color;
use ir::mana::ManaSymbol;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Boseiju, Who Shelters All", "Hall of the Bandit Lord", "Guildmages' Forum", "Carnelian Orb of Dragonkind",
        "Generator Servant", "Animal Attendant", "Biophagus", "Divination", "Grizzly Bears", "Watchwolf", "Shivan Dragon"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 activates this ability of the permanent, paying `cost` from mana added for it and
/// choosing this mana where it offers a choice, and keeps the mana it adds.
fn tap(t: &mut T, name: &str, ability: usize, cost: &str, color: Option<Color>) {
    let source = t.find_in_battlefield(name);
    let mut action = Move::Activate { source, ability, targets: vec![], paying: vec![] };
    if let Some(color) = color { action = Move::Adding(vec![vec![ManaSymbol::Color(color)]], Box::new(action)); }
    if !cost.is_empty() { t.mana(0, cost); action = Move::Paying(mana_pool(cost), Box::new(action)); }
    t.g.act(0, action).unwrap();
}

/// These ordinary units, added to player 0's pool, and every restricted mana of it.
fn with(t: &mut T, units: &str) -> Pool {
    t.mana(0, units);
    let mut pool = mana_pool(units);
    pool.restricted = t.g.players[0].pool.restricted.clone();
    pool
}

fn spell(t: &T) -> ObjId { *t.g.stack.last().expect("the spell is on the stack") }

// Rules: 106.6, 101.2
// Given: Boseiju on player 0's battlefield; Divination and Grizzly Bears in hand.
// When: Boseiju's mana is spent on Divination; again, on the Bears.
// Expect: Divination can't be countered; the Bears can, being no instant or sorcery.
#[test]
fn r106_6_boseiju_mana_spent_on_a_sorcery_makes_it_uncounterable() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Boseiju, Who Shelters All"]).hand(0, &["Divination", "Grizzly Bears"]).build();
    let mut bears = t.clone();
    tap(&mut t, "Boseiju, Who Shelters All", 1, "", None);
    let pool = with(&mut t, "{U}{U}");
    t.cast(0, "Divination", vec![], pool).unwrap();
    let divination = spell(&t);
    t.expect().rules(["106.6", "118.3"]).life(0, 18).holds(|g| g.obj(divination).uncounterable, "Divination can't be countered").check();

    tap(&mut bears, "Boseiju, Who Shelters All", 1, "", None);
    let pool = with(&mut bears, "{G}");
    bears.cast(0, "Grizzly Bears", vec![], pool).unwrap();
    let creature = spell(&bears);
    bears.expect().rules(["106.6"]).holds(|g| !g.obj(creature).uncounterable, "the Bears can be countered").check();
}

// Rules: 106.6, 702.10b
// Given: Hall of the Bandit Lord; Grizzly Bears in hand.
// When: its mana is spent on the Bears, which resolve; the turn ends.
// Expect: the Bears have haste, still after the turn ends (ruling 2004-10-04).
#[test]
fn r106_6_hall_of_the_bandit_lord_creature_gains_haste_for_good() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hall of the Bandit Lord"]).hand(0, &["Grizzly Bears"]).build();
    tap(&mut t, "Hall of the Bandit Lord", 1, "", None);
    let pool = with(&mut t, "{G}");
    t.cast(0, "Grizzly Bears", vec![], pool).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.expect().rules(["106.6", "702.10b"]).life(0, 17).holds(|g| g.has(bears, "Haste"), "the Bears have haste").check();
    t.to_no_combat(1, Part::PrecombatMain);
    t.expect().rules(["106.6"]).holds(|g| g.has(bears, "Haste"), "the Bears keep haste as the turn ends").check();
}

// Rules: 106.6, 514.2
// Given: Carnelian Orb of Dragonkind; Shivan Dragon and Grizzly Bears in hand.
// When: its mana is spent on the Dragon; and, in another game, on the Bears.
// Expect: the Dragon has haste until the turn ends; the Bears, no Dragon, have none.
#[test]
fn r106_6_carnelian_orb_dragon_gains_haste_until_end_of_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Carnelian Orb of Dragonkind"]).hand(0, &["Shivan Dragon", "Grizzly Bears"]).build();
    let mut other = t.clone();
    tap(&mut t, "Carnelian Orb of Dragonkind", 0, "", None);
    let pool = with(&mut t, "{4}{R}");
    t.cast(0, "Shivan Dragon", vec![], pool).unwrap();
    t.resolve();
    let dragon = t.find_in_battlefield("Shivan Dragon");
    t.expect().rules(["106.6"]).holds(|g| g.has(dragon, "Haste"), "the Dragon has haste").check();
    t.to_no_combat(1, Part::PrecombatMain);
    t.expect().rules(["514.2"]).holds(|g| !g.has(dragon, "Haste"), "the haste ended with the turn").check();

    tap(&mut other, "Carnelian Orb of Dragonkind", 0, "", None);
    let pool = with(&mut other, "{G}");
    other.cast(0, "Grizzly Bears", vec![], pool).unwrap();
    other.resolve();
    let bears = other.find_in_battlefield("Grizzly Bears");
    other.expect().rules(["106.6"]).holds(|g| !g.has(bears, "Haste"), "the Bears are no Dragon").check();
}

// Rules: 106.6, 614.1c
// Given: Guildmages' Forum; Watchwolf and Grizzly Bears in hand.
// When: its mana is spent on Watchwolf; and, in another game, on the Bears.
// Expect: Watchwolf enters with a +1/+1 counter; the Bears, monocolored, with none.
#[test]
fn r106_6_guildmages_forum_multicolored_creature_enters_with_a_counter() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Guildmages' Forum"]).hand(0, &["Watchwolf", "Grizzly Bears"]).build();
    let mut other = t.clone();
    tap(&mut t, "Guildmages' Forum", 1, "{1}", Some(Color::Green));
    let pool = with(&mut t, "{W}");
    t.cast(0, "Watchwolf", vec![], pool).unwrap();
    t.resolve();
    t.expect().rules(["106.6", "614.1c"]).counters("Watchwolf", "+1/+1", 1).pt("Watchwolf", 4, 4).check();

    tap(&mut other, "Guildmages' Forum", 1, "{1}", Some(Color::Green));
    let pool = with(&mut other, "{1}");
    other.cast(0, "Grizzly Bears", vec![], pool).unwrap();
    other.resolve();
    other.expect().rules(["106.6"]).counters("Grizzly Bears", "+1/+1", 0).pt("Grizzly Bears", 2, 2).check();
}
