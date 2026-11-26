//! A player's devotion to a color: the mana symbols of that color among the mana costs of
//! permanents they control, a hybrid symbol counting once toward either of its colors (700.5).
use crate::support;
use support::*;

// Rules: 700.5
// Given: player 0 controls Gutless Ghoul ({2}{B}) and Grizzly Bears ({1}{G}); player 1
// controls Deathgreeter ({B}).
// When: player 0 casts Gray Merchant of Asphodel ({3}{B}{B}; "each opponent loses X life, where
// X is your devotion to black. You gain life equal to the life lost this way.").
// Expect: X is 3 (its own two {B} and the Ghoul's one; not the Bears, not player 1's
// Deathgreeter): player 1 is at 17, player 0 at 23.
#[test]
fn r700_5_gray_merchant_counts_black_symbols_you_control() {
    let mut t = Board::new(2).hand(0, &["Gray Merchant of Asphodel"]).battlefield(0, &["Gutless Ghoul", "Grizzly Bears"]).battlefield(1, &["Deathgreeter"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{3}{B}{B}").cast(0, "Gray Merchant of Asphodel", vec![], mana_pool("CCCBB")).unwrap();
    t.resolve();
    cite!(["700.5"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (23, 17)));
}

// Rules: 700.5, 107.4e
// Given: player 0 controls Kitchen Finks ({1}{G/W}{G/W}).
// When: player 0 casts Nylea's Disciple ({2}{G}{G}; "you gain life equal to your devotion to
// green").
// Expect: devotion to green is 4, each hybrid symbol counting: player 0 is at 24.
#[test]
fn r700_5_nyleas_disciple_counts_hybrid_symbols() {
    let mut t = Board::new(2).hand(0, &["Nylea's Disciple"]).battlefield(0, &["Kitchen Finks"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}{G}{G}").cast(0, "Nylea's Disciple", vec![], mana_pool("CCGG")).unwrap();
    t.resolve();
    cite!(["700.5", "107.4e"]; assert_eq!(t.g.players[0].life, 24));
}

// Rules: 700.5, 613.1d
// Given: player 0 controls Erebos, God of the Dead ({3}{B}; "As long as your devotion to black is
// less than five, Erebos isn't a creature.") and Gutless Ghoul ({2}{B}).
// When: Gray Merchant of Asphodel ({3}{B}{B}) enters under player 0's control, then Deathgreeter
// ({B}).
// Expect: at 2 and 4 Erebos is no creature; at 5 it is a 5/7 creature.
#[test]
fn r700_5_erebos_is_a_creature_at_five_devotion() {
    let mut t = Board::new(2).hand(0, &["Gray Merchant of Asphodel", "Deathgreeter"]).battlefield(0, &["Erebos, God of the Dead", "Gutless Ghoul"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let erebos = t.find_in_battlefield("Erebos, God of the Dead");
    cite!(["700.5", "613.1d"]; assert!(!t.g.is_a(erebos, ir::CardType::Creature)));
    t.mana(0, "{3}{B}{B}").cast(0, "Gray Merchant of Asphodel", vec![], mana_pool("CCCBB")).unwrap();
    t.resolve();
    t.resolve();
    cite!(["700.5", "613.1d"]; assert!(!t.g.is_a(erebos, ir::CardType::Creature)));
    t.mana(0, "{B}").cast(0, "Deathgreeter", vec![], mana_pool("B")).unwrap();
    t.resolve();
    cite!(["700.5", "613.1d"]; assert!(t.g.is_a(erebos, ir::CardType::Creature)));
    t.expect().rules(["700.5"]).pt("Erebos, God of the Dead", 5, 7).check();
}
