//! [-X]: a loyalty ability whose cost removes X loyalty counters, X announced as the ability is
//! activated (107.3a, 606.4), and read by its effect. A cost of more counters than the
//! planeswalker has can't be paid (118.3). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra Nalaar", "Ugin, the Spirit Dragon", "Hill Giant", "Grizzly Bears", "Ornithopter", "Savannah Lions"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The planeswalker of player 0 with this much loyalty.
fn walker(t: &mut T, name: &str, loyalty: u32) -> ObjId {
    let o = t.find_in_battlefield(name);
    let has = t.g.counters(o).get("loyalty").copied().unwrap_or(0);
    if loyalty > has { t.g.put_counters(o, "loyalty", loyalty - has); } else { t.g.remove_counters(o, "loyalty", has - loyalty); }
    o
}
fn loyalty(t: &T, o: ObjId) -> u32 { t.g.counters(o).get("loyalty").copied().unwrap_or(0) }

// Rules: 107.3a, 606.4, 118.3
// Given: player 0's Chandra Nalaar with 6 loyalty ("−X: Chandra Nalaar deals X damage to target
// creature."); player 1's Hill Giant (3/3).
// When: they activate −X with X = 3, and then, on another board, with X = 7.
// Expect: X = 3 removes three counters and deals 3 damage: the Giant dies and Chandra has 3; X = 7
// is more than she has and can't be paid.
#[test]
fn r606_4_chandra_nalaar_minus_x_deals_x_damage() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chandra Nalaar"]).battlefield(1, &["Hill Giant"]).build();
    let mut t = board();
    let chandra = walker(&mut t, "Chandra Nalaar", 6);
    let giant = t.find_in_battlefield("Hill Giant");
    t.g.act(0, Move::WithX(3, Box::new(Move::Activate { source: chandra, ability: 1, targets: vec![vec![Target::Object(giant)]], paying: vec![] }))).unwrap();
    cite!(["107.3a", "606.4"]; assert_eq!(loyalty(&t, chandra), 3, "the cost is paid as it is activated"));
    t.resolve();
    t.expect().rules(["120.3", "704.5g"]).zone(1, Zone::Graveyard, &["Hill Giant"]).check();

    let mut t = board();
    let chandra = walker(&mut t, "Chandra Nalaar", 6);
    let giant = t.find_in_battlefield("Hill Giant");
    cite!(["118.3"]; refused("Chandra Nalaar can't have 7 loyalty counters removed to pay this cost"): t.g.act(0, Move::WithX(7, Box::new(Move::Activate { source: chandra, ability: 1, targets: vec![vec![Target::Object(giant)]], paying: vec![] }))));
    cite!(["118.3"]; assert_eq!(loyalty(&t, chandra), 6));
}

// Rules: 107.3a, 606.4
// Given: player 0's Ugin, the Spirit Dragon with 7 loyalty ("−X: Exile each permanent with mana
// value X or less that's one or more colors."), Grizzly Bears (2, green) and Ornithopter (0,
// colorless); player 1's Savannah Lions (1, white) and Hill Giant (4, red).
// When: they activate −X with X = 2.
// Expect: the Bears and the Lions are exiled; the Ornithopter, the Giant and Ugin stay; Ugin has 5.
#[test]
fn r606_4_ugin_minus_x_exiles_colored_permanents_of_mana_value_x_or_less() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Ugin, the Spirit Dragon", "Grizzly Bears", "Ornithopter"])
        .battlefield(1, &["Savannah Lions", "Hill Giant"]).build();
    let ugin = walker(&mut t, "Ugin, the Spirit Dragon", 7);
    t.g.act(0, Move::WithX(2, Box::new(Move::Activate { source: ugin, ability: 1, targets: vec![], paying: vec![] }))).unwrap();
    t.resolve();
    t.expect().rules(["107.3a", "606.4"])
        .zone(0, Zone::Battlefield, &["Ugin, the Spirit Dragon", "Ornithopter"]).zone(1, Zone::Battlefield, &["Hill Giant"])
        .zone(0, Zone::Exile, &["Grizzly Bears"]).zone(1, Zone::Exile, &["Savannah Lions"]).check();
    cite!(["606.4"]; assert_eq!(loyalty(&t, ugin), 5));
}

// Rules: 107.3a, 601.2c, 606.4
// Given: player 0's Sorin, Vengeful Bloodlord with 4 loyalty ("−X: Return target creature card
// with mana value X from your graveyard to the battlefield. That creature is a Vampire in
// addition to its other types."); Grizzly Bears (2) and Hill Giant (4) in their graveyard.
// When: they activate −X with X = 2 targeting the Bears, and then, on another board, with X = 2
// targeting the Giant.
// Expect: the Bears return as a Vampire and Sorin has 2; the Giant, of mana value 4, is no legal
// target for X = 2.
#[test]
fn r606_4_sorin_minus_x_targets_a_card_of_mana_value_x() {
    let board = || {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sorin, Vengeful Bloodlord"]).graveyard(0, &["Grizzly Bears", "Hill Giant"]).build();
        let sorin = walker(&mut t, "Sorin, Vengeful Bloodlord", 4);
        (t, sorin)
    };
    let (mut t, sorin) = board();
    let bears = t.find_in(0, Zone::Graveyard, "Grizzly Bears");
    t.g.act(0, Move::WithX(2, Box::new(Move::Activate { source: sorin, ability: 2, targets: vec![vec![Target::Object(bears)]], paying: vec![] }))).unwrap();
    cite!(["606.4"]; assert_eq!(loyalty(&t, sorin), 2));
    t.resolve();
    t.expect().rules(["107.3a"]).zone(0, Zone::Battlefield, &["Sorin, Vengeful Bloodlord", "Grizzly Bears"]).check();
    let back = t.find_in_battlefield("Grizzly Bears");
    cite!(["107.3a"]; assert!(t.g.seen(back, None).subtypes.iter().any(|s| s.name() == "Vampire")));

    let (mut t, sorin) = board();
    let giant = t.find_in(0, Zone::Graveyard, "Hill Giant");
    cite!(["601.2c"]; refused("an illegal target, Hill Giant: its mana value is 4, and the target says mana value 2"): t.g.act(0, Move::WithX(2, Box::new(Move::Activate { source: sorin, ability: 2, targets: vec![vec![Target::Object(giant)]], paying: vec![] }))));
}
