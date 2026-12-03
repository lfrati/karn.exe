//! Review of a loyalty cost of X (57059a0) past the r606_4 check, with real cards and their
//! rulings, on the side that must not change: X may be all the loyalty there is, and the ability
//! still resolves after the planeswalker dies; X may be 0; a permanent with {X} in its mana cost
//! has mana value as though X were 0, and a colored land is colored. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra Nalaar", "Ugin, the Spirit Dragon", "Sorin, Vengeful Bloodlord", "Craw Wurm", "Dryad Arbor", "Forest", "Mistcutter Hydra", "Ornithopter"] {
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

// Rules: 606.6, 704.5i, 113.7a
// Given: player 0's Chandra Nalaar with 6 loyalty ("−X: Chandra Nalaar deals X damage to target
// creature."); player 1's Craw Wurm (6/4).
// When: player 0 activates −X with X = 6.
// Expect: all six counters can be removed; Chandra, at 0 loyalty, goes to the graveyard before the
// ability resolves, and the ability still deals 6: the Wurm dies.
#[test]
fn r113_7a_chandra_nalaar_minus_all_her_loyalty_still_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chandra Nalaar"]).battlefield(1, &["Craw Wurm"]).build();
    let chandra = walker(&mut t, "Chandra Nalaar", 6);
    let wurm = t.find_in_battlefield("Craw Wurm");
    cite!(["606.6"]; ok: t.g.act(0, Move::WithX(6, Box::new(Move::Activate { source: chandra, ability: 1, targets: vec![vec![Target::Object(wurm)]], paying: vec![] }))));
    t.g.state_based_actions();
    t.expect().rules(["704.5i"]).zone(0, Zone::Graveyard, &["Chandra Nalaar"]).check();
    cite!(["113.7a"]; assert_eq!(t.g.stack.len(), 1));
    t.resolve();
    t.expect().rules(["113.7a"]).zone(1, Zone::Graveyard, &["Craw Wurm"]).check();
}

// Rules: 202.3e, 105.2, 606.4
// Given: player 0's Ugin, the Spirit Dragon with 7 loyalty ("−X: Exile each permanent with mana
// value X or less that's one or more colors."); player 1's Dryad Arbor (green land creature, mana
// value 0), Forest, Ornithopter and Mistcutter Hydra ({X}{G}) with five +1/+1 counters.
// When: player 0 activates −X with X = 1.
// Expect: the ruling: the Hydra's X is 0 on the battlefield, mana value 1: exiled; so is the green
// Arbor; the colorless Forest and Ornithopter stay; Ugin has 6.
#[test]
fn r202_3e_ugin_counts_x_as_0_and_a_green_land() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Ugin, the Spirit Dragon"])
        .battlefield(1, &["Dryad Arbor", "Forest", "Ornithopter", "Mistcutter Hydra"]).counters("Mistcutter Hydra", "+1/+1", 5).build();
    let ugin = walker(&mut t, "Ugin, the Spirit Dragon", 7);
    let hydra = t.find_in_battlefield("Mistcutter Hydra");
    assert_eq!(t.g.power(hydra), Some(5));
    t.g.act(0, Move::WithX(1, Box::new(Move::Activate { source: ugin, ability: 1, targets: vec![], paying: vec![] }))).unwrap();
    t.resolve();
    t.expect().rules(["202.3e", "105.2"]).zone(1, Zone::Battlefield, &["Forest", "Ornithopter"]).zone(1, Zone::Exile, &["Dryad Arbor", "Mistcutter Hydra"])
        .zone(0, Zone::Battlefield, &["Ugin, the Spirit Dragon"]).check();
    cite!(["606.4"]; assert_eq!(loyalty(&t, ugin), 6));
}

// Rules: 107.3a, 606.4
// Given: player 0's Sorin, Vengeful Bloodlord with 4 loyalty ("−X: Return target creature card
// with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition
// to its other types."); Ornithopter (mana value 0) in their graveyard.
// When: player 0 activates −X with X = 0 targeting the Ornithopter.
// Expect: no counter is removed: Sorin keeps 4; the Ornithopter returns as a Vampire.
#[test]
fn r107_3a_sorin_minus_0_returns_a_mana_value_0_card() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sorin, Vengeful Bloodlord"]).graveyard(0, &["Ornithopter"]).build();
    let sorin = walker(&mut t, "Sorin, Vengeful Bloodlord", 4);
    let card = t.find_in(0, Zone::Graveyard, "Ornithopter");
    t.g.act(0, Move::WithX(0, Box::new(Move::Activate { source: sorin, ability: 2, targets: vec![vec![Target::Object(card)]], paying: vec![] }))).unwrap();
    cite!(["606.4"]; assert_eq!(loyalty(&t, sorin), 4));
    t.resolve();
    let back = t.find_in_battlefield("Ornithopter");
    cite!(["107.3a"]; assert!(t.g.seen(back, None).subtypes.iter().any(|s| s.name() == "Vampire")));
}
