//! Review of the distinct counts (a7ee0d6): domain counts the basic land types lands have as
//! they are now, a land of two types counting both and a type given by an effect counting too
//! (305.6, 305.7); a power or a mana value is counted once however many objects have it, and a
//! value of 0 counts (Golden Ratio and Sudden Insight rulings). Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Tribal Flames", "Tropical Island", "Urborg, Tomb of Yawgmoth", "Mountain", "Plains", "Leyline Binding", "Golden Ratio", "Sudden Insight",
        "Walking Ballista", "Ornithopter", "Grizzly Bears", "Hill Giant", "Lightning Bolt", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 305.6, 305.7
// Given: player 0's Tropical Island (Forest Island) and Mountain, with or without Urborg, Tomb of
// Yawgmoth ("Each land is a Swamp in addition to its other land types.").
// When: player 0 casts Tribal Flames ("deals X damage to any target, where X is the number of
// basic land types among lands you control") at player 1.
// Expect: 3 damage (Forest, Island, Mountain); with Urborg, 4 (and Swamp).
#[test]
fn r305_6_tribal_flames_counts_each_basic_land_type_lands_have_now() {
    for urborg in [false, true] {
        let mut lands = vec!["Tropical Island", "Mountain"];
        if urborg { lands.push("Urborg, Tomb of Yawgmoth"); }
        let mut t = Board::new(2).fill(10).hand(0, &["Tribal Flames"]).battlefield(0, &lands).build();
        t.mana(0, "{1}{R}").cast(0, "Tribal Flames", vec![Tgt::Player(1)], mana_pool("CR")).unwrap();
        t.resolve();
        cite!(["305.6", "305.7"]; case: format!("urborg {urborg}"); assert_eq!(t.g.players[1].life, if urborg { 16 } else { 17 }));
    }
}

// Rules: 305.6, 601.2f
// Given: player 0's Tropical Island and Plains; player 1's Grizzly Bears.
// When: player 0 casts Leyline Binding ({5}{W}; "This spell costs {1} less to cast for each basic
// land type among lands you control.").
// Expect: it costs {2}{W}: two mana and a white are refused, three are enough.
#[test]
fn r305_6_leyline_binding_costs_one_less_for_each_basic_land_type() {
    let mut t = Board::new(2).fill(10).hand(0, &["Leyline Binding"]).battlefield(0, &["Tropical Island", "Plains"]).battlefield(1, &["Grizzly Bears"]).build();
    let binding = t.find_in(0, Zone::Hand, "Leyline Binding");
    t.mana(0, "{2}{W}");
    cite!(["601.2f"]; assert!(t.g.clone().act(0, Move::Paying(mana_pool("CW"), Box::new(Move::Cast { card: binding, targets: vec![] }))).err().as_deref() == Some("the supplied mana does not pay that cost, all of it and no more (601.2h, 118.3a)")));
    cite!(["305.6", "601.2f"]; assert!(t.g.clone().act(0, Move::Paying(mana_pool("CCW"), Box::new(Move::Cast { card: binding, targets: vec![] }))).is_ok()));
}

// Rules: 608.2h
// Given: player 0's Grizzly Bears, Grizzly Bears, Hill Giant and Ornithopter (powers 2, 2, 3, 0).
// When: player 0 casts Golden Ratio ("Draw a card for each different power among creatures you
// control.").
// Expect: three cards, 2 counted once and 0 counted (its ruling).
#[test]
fn r608_2h_golden_ratio_counts_each_power_once() {
    let mut t = Board::new(2).fill(10).hand(0, &["Golden Ratio"]).battlefield(0, &["Grizzly Bears", "Grizzly Bears", "Hill Giant", "Ornithopter"]).build();
    t.mana(0, "{1}{G}{U}").cast(0, "Golden Ratio", vec![], mana_pool("CGU")).unwrap();
    t.resolve();
    cite!(["608.2h"]; assert_eq!(t.g.players[0].hand.len(), 3));
}

// Rules: 202.3e, 608.2h
// Given: in player 0's graveyard Walking Ballista ({X}{X}, mana value 0), Ornithopter (0),
// Grizzly Bears (2), Hill Giant (4), Lightning Bolt (1) and Island.
// When: player 0 casts Sudden Insight ("Draw a card for each different mana value among nonland
// cards in your graveyard.").
// Expect: four cards: 0, 1, 2 and 4; the Island not counted (its rulings).
#[test]
fn r202_3e_sudden_insight_counts_each_mana_value_once_and_x_as_zero() {
    let mut t = Board::new(2).fill(10).hand(0, &["Sudden Insight"])
        .graveyard(0, &["Walking Ballista", "Ornithopter", "Grizzly Bears", "Hill Giant", "Lightning Bolt", "Island"]).build();
    t.mana(0, "{4}{U}{U}").cast(0, "Sudden Insight", vec![], mana_pool("CCCCUU")).unwrap();
    t.resolve();
    cite!(["202.3e", "608.2h"]; assert_eq!(t.g.players[0].hand.len(), 4));
}
