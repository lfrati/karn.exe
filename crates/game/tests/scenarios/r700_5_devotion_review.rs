//! Review of devotion (6864a57) past the r700_5 checks: a copy's mana cost is the copied one
//! (707.2); the permanent with the ability counts only if it is still there as it resolves; a
//! Phyrexian symbol and an Aura on an opponent's permanent count (the Gray Merchant rulings); a
//! hybrid symbol of both colors counts once toward devotion to two colors (700.5a). Every card is
//! read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Gray Merchant of Asphodel", "Clone", "Murder", "Vault Skirge", "Pretender's Claim", "Xenagos, God of Revels", "Burning-Tree Emissary", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Answers a copy choice with `copy`, a May with yes, and passes until the stack is empty.
fn settle(t: &mut T, copy: Option<ObjId>) {
    for _ in 0..40 {
        match t.asked() {
            Some((_, Asked::Priority)) if t.g.stack.is_empty() => return,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((0, Asked::Objects { .. } | Asked::Select { .. })) if copy.is_some() => { t.g.act(0, Move::Choose(Answer::Objects(vec![copy.unwrap()]))).unwrap(); }
            Some((0, Asked::May { .. })) => { t.g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
            Some((0, Asked::Order(abilities))) => { t.g.act(0, Move::Order((0..abilities.len()).collect())).unwrap(); }
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("the stack never emptied");
}

// Rules: 700.5, 707.2
// Given: player 0 controls Gray Merchant of Asphodel ({3}{B}{B}; "When this creature enters, each
// opponent loses X life, where X is your devotion to black. You gain life equal to the life lost
// this way.") and holds Clone ({3}{U}).
// When: player 0 casts Clone as a copy of the Merchant.
// Expect: the copy has the Merchant's mana cost and its trigger: devotion 4, player 1 at 16 and
// player 0 at 24.
#[test]
fn r707_2_a_clone_of_gray_merchant_counts_the_copied_mana_cost() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Clone"]).battlefield(0, &["Gray Merchant of Asphodel"]).build();
    let merchant = t.find_in_battlefield("Gray Merchant of Asphodel");
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("CCCU")).unwrap();
    settle(&mut t, Some(merchant));
    t.expect().rules(["700.5", "707.2"]).life(1, 16).life(0, 24).check();
}

// Rules: 700.5, 608.2h
// Given: player 0 holds Gray Merchant of Asphodel; player 1 holds Murder.
// When: player 0 casts the Merchant; with its trigger on the stack, player 1 murders it.
// Expect: devotion is counted as the trigger resolves, without the Merchant (its ruling): X is 0.
#[test]
fn r700_5_gray_merchant_gone_before_its_trigger_resolves_counts_nothing() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Gray Merchant of Asphodel"]).hand(1, &["Murder"]).build();
    t.mana(0, "{3}{B}{B}").cast(0, "Gray Merchant of Asphodel", vec![], mana_pool("CCCBB")).unwrap();
    t.pass_all();
    let merchant = t.find_in_battlefield("Gray Merchant of Asphodel");
    assert_eq!(t.g.stack.len(), 1, "the trigger");
    t.g.act(0, Move::Pass).unwrap();
    let murder = t.find_in(1, Zone::Hand, "Murder");
    t.mana(1, "{1}{B}{B}");
    t.g.act(1, paid("CBB", Move::Cast { card: murder, targets: vec![vec![Target::Object(merchant)]] })).unwrap();
    settle(&mut t, None);
    t.expect().rules(["700.5"]).contains(0, Zone::Graveyard, "Gray Merchant of Asphodel").life(1, 20).life(0, 20).check();
}

// Rules: 700.5, 107.4f
// Given: player 0 controls Vault Skirge ({1}{B/P}) and Pretender's Claim ({1}{B}, an Aura) on
// player 1's Grizzly Bears, and holds Gray Merchant of Asphodel.
// When: player 0 casts the Merchant.
// Expect: the Phyrexian {B/P} counts, and the Aura player 0 controls on player 1's creature counts
// (the rulings): devotion 2 + 1 + 1 = 4.
#[test]
fn r700_5_a_phyrexian_symbol_and_an_aura_on_an_opponents_creature_count() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Pretender's Claim", "Gray Merchant of Asphodel"]).battlefield(0, &["Vault Skirge"])
        .battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{1}{B}").cast(0, "Pretender's Claim", vec![Tgt::Object(bears)], mana_pool("CB")).unwrap();
    t.resolve();
    t.mana(0, "{3}{B}{B}").cast(0, "Gray Merchant of Asphodel", vec![], mana_pool("CCCBB")).unwrap();
    settle(&mut t, None);
    t.expect().rules(["700.5", "107.4f"]).life(1, 16).life(0, 24).check();
}

// Rules: 700.5a, 604.3
// Given: player 0 controls Xenagos, God of Revels ({3}{R}{G}; "As long as your devotion to red and
// green is less than seven, Xenagos isn't a creature.") and two Burning-Tree Emissaries
// ({R/G}{R/G}), and holds Grizzly Bears ({1}{G}).
// When: then after the Bears are cast.
// Expect: each hybrid symbol counts once: 2 + 4 = 6, not a creature; with the Bears 7, a creature.
#[test]
fn r700_5a_a_hybrid_symbol_counts_once_toward_devotion_to_both_its_colors() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Grizzly Bears"]).battlefield(0, &["Xenagos, God of Revels", "Burning-Tree Emissary", "Burning-Tree Emissary"]).build();
    let xenagos = t.find_in_battlefield("Xenagos, God of Revels");
    let creature = |t: &T| t.g.is_a(xenagos, ir::CardType::Creature);
    cite!(["700.5a"]; assert!(!creature(&t), "devotion 6"));
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    cite!(["700.5a", "604.3"]; assert!(creature(&t), "devotion 7"));
}
