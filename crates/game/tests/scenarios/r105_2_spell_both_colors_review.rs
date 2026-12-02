//! Review of "a spell that's both red and white" (2460a1d) past the r105_2 check, with real
//! cards: a hybrid spell paid with only red mana is still both colors (105.2, 202.2); a spell of
//! three colors is both; an opponent's spell and a copy (not cast) don't trigger; the base
//! power and toughness ends with the turn. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Battlegate Mimic", "Nightsky Mimic", "Riverfall Mimic", "Shorecrasher Mimic", "Woodlurker Mimic", "Boros Guildmage", "Fiery Justice", "Lightning Helix", "Twincast"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn mimic(t: &T) -> (Option<i32>, Option<i32>, bool) {
    let m = t.find_in_battlefield("Battlegate Mimic");
    (t.g.power(m), t.g.toughness(m), t.g.has(m, "First strike"))
}
fn resolve_all(t: &mut T) {
    for _ in 0..12 {
        if t.g.stack.is_empty() { return; }
        match t.settle() {
            Boundary::Question(p, Asked::Retarget { original, .. }) => { t.g.act(p, Move::Choose(Answer::Targets(original))).unwrap(); }
            Boundary::Question(p, Asked::Targets { .. }) => { t.g.act(p, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
            Boundary::Priority(_) => { if t.g.stack.is_empty() { return; } t.pass_all(); }
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 105.2, 202.2, 603.2
// Given: player 0 controls Battlegate Mimic and holds Boros Guildmage ({R/W}{R/W}).
// When: player 0 casts it paying {R}{R}.
// Expect: a hybrid card is both colors whatever paid it: the Mimic is a 4/2 with first strike.
#[test]
fn r105_2_a_hybrid_spell_paid_with_red_is_red_and_white() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Battlegate Mimic"]).hand(0, &["Boros Guildmage"]).build();
    t.mana(0, "{R}{R}").cast(0, "Boros Guildmage", vec![], mana_pool("RR")).unwrap();
    resolve_all(&mut t);
    cite!(["105.2", "202.2"]; assert_eq!(mimic(&t), (Some(4), Some(2), true)));
}

// Rules: 105.2, 603.2
// Given: player 0 controls Battlegate Mimic and holds Fiery Justice ({R}{G}{W}).
// When: player 0 casts it, all 5 damage to themselves, player 1 gaining 5.
// Expect: red, green and white is red and white: the Mimic is a 4/2 with first strike.
#[test]
fn r105_2_a_spell_of_three_colors_is_both() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Battlegate Mimic"]).hand(0, &["Fiery Justice"]).build();
    let card = t.find_in(0, Zone::Hand, "Fiery Justice");
    t.mana(0, "{R}{G}{W}");
    t.g.act(0, paid("RGW", Move::WithDivision(vec![vec![5], vec![]], Box::new(Move::Cast { card, targets: vec![vec![Target::Player(0)], vec![Target::Player(1)]] })))).unwrap();
    resolve_all(&mut t);
    cite!(["105.2", "603.2"]; assert_eq!(mimic(&t), (Some(4), Some(2), true)));
    t.expect().rules(["105.2"]).life(0, 15).life(1, 25).check();
}

// Rules: 603.2, 707.10, 514.2
// Given: player 0 controls Battlegate Mimic and holds Twincast; player 1 holds Lightning Helix.
// When: player 1 casts Lightning Helix at player 0; player 0 copies it with Twincast.
// Expect: neither the opponent's spell nor the copy, which isn't cast, triggers it: still a 2/1.
// Then, after a red and white spell of player 0's, it is a 4/2 until the turn ends.
#[test]
fn r603_2_an_opponents_spell_and_a_copy_dont_trigger_it() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Battlegate Mimic"]).hand(0, &["Twincast", "Lightning Helix"]).hand(1, &["Lightning Helix"]).build();
    t.g.act(0, Move::Pass).unwrap();
    let helix = t.find_in(1, Zone::Hand, "Lightning Helix");
    t.mana(1, "{R}{W}");
    t.g.act(1, paid("RW", Move::Cast { card: helix, targets: vec![vec![Target::Player(0)]] })).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let spell = *t.g.stack.last().unwrap();
    t.mana(0, "{U}{U}").cast(0, "Twincast", vec![Tgt::Object(spell)], mana_pool("UU")).unwrap();
    resolve_all(&mut t);
    cite!(["603.2", "707.10"]; assert_eq!(mimic(&t), (Some(2), Some(1), false)));
    // the copy at player 0 too: 3 dealt and 3 gained; the Helix: 3 dealt, player 1 gains 3
    t.expect().rules(["707.10"]).life(0, 17).life(1, 23).check();
    t.mana(0, "{R}{W}").cast(0, "Lightning Helix", vec![Tgt::Player(1)], mana_pool("RW")).unwrap();
    resolve_all(&mut t);
    cite!(["603.2"]; assert_eq!(mimic(&t), (Some(4), Some(2), true)));
    t.to_no_combat(1, Part::Upkeep);
    cite!(["514.2"]; assert_eq!(mimic(&t), (Some(2), Some(1), false)));
}
