//! Review of the permanents' own alternative costs newly admitted by 448c004, past the eleven
//! r118_9_permanent_alternative_costs checks: each Legate's two-part condition, a land counting
//! by its types and not its name, both halves needed and neither swapped (118.9b, 305.6); a
//! Bringer's {W}{U}{B}{R}{G} paid with exactly those five colors; Zahid's artifact untapped.
//! Every card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastCost;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Cho-Arrim Legate", "Deepwood Legate", "Kyren Legate", "Saprazzan Legate", "Rushwood Legate", "Bringer of the Green Dawn",
        "Zahid, Djinn of the Lamp", "Ornithopter", "Tropical Island", "Plains", "Island", "Swamp", "Mountain", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn free(card: ObjId) -> Move { Move::CastFor(CastCost::Alternative(0), Box::new(Move::Cast { card, targets: vec![] })) }

const LEGATES: [(&str, &str, &str); 5] = [
    ("Cho-Arrim Legate", "Swamp", "Plains"),
    ("Deepwood Legate", "Forest", "Swamp"),
    ("Kyren Legate", "Plains", "Mountain"),
    ("Saprazzan Legate", "Mountain", "Island"),
    ("Rushwood Legate", "Island", "Forest"),
];

// Rules: 118.9b
// Given: player 0 holds each Legate ("If an opponent controls a <theirs> and you control a
// <mine>, you may cast this spell without paying its mana cost.").
// When: player 0 casts it for nothing with: no lands; only player 1's <theirs>; only player 0's
// <mine>; the two swapped; both.
// Expect: only with both is it cast.
#[test]
fn r118_9b_a_legate_needs_both_halves_of_its_condition() {
    for (legate, theirs, mine) in LEGATES {
        let cases: [(&[&str], &[&str], bool); 5] = [(&[], &[], false), (&[theirs], &[], false), (&[], &[mine], false), (&[mine], &[theirs], false), (&[theirs], &[mine], true)];
        for (opponent, own, cast) in cases {
            let mut t = Board::new(2).fill(10).hand(0, &[legate]).battlefield(1, opponent).battlefield(0, own).build();
            let card = t.find_in(0, Zone::Hand, legate);
            let case = format!("{legate}: player 1 {opponent:?}, player 0 {own:?}");
            let result = t.g.clone().act(0, free(card));
            if cast { cite!(["118.9b"]; case: case.clone(); assert!(result.is_ok(), "{result:?}")); }
            else { cite!(["118.9b"]; case: case.clone(); refused("the condition for that alternative cost is not true"): result); }
        }
    }
}

// Rules: 118.9b, 305.6
// Given: player 1's Tropical Island (Land — Forest Island) and player 0's Tropical Island.
// When: player 0 casts Rushwood Legate ("If an opponent controls an Island and you control a
// Forest") for nothing.
// Expect: it is cast: each Tropical Island is an Island and a Forest; and it resolves.
#[test]
fn r305_6_a_legate_counts_a_dual_land_by_its_types() {
    let mut t = Board::new(2).fill(10).hand(0, &["Rushwood Legate"]).battlefield(1, &["Tropical Island"]).battlefield(0, &["Tropical Island"]).build();
    let card = t.find_in(0, Zone::Hand, "Rushwood Legate");
    t.g.act(0, free(card)).unwrap();
    t.resolve();
    t.expect().rules(["118.9b", "305.6"]).contains(0, Zone::Battlefield, "Rushwood Legate").check();
}

// Rules: 118.9, 601.2h, 202.1
// Given: player 0 holds Bringer of the Green Dawn ({7}{G}{G}; "You may pay {W}{U}{B}{R}{G}
// rather than pay this spell's mana cost.").
// When: player 0 casts it for that cost with {W}{U}{B}{R} and a colorless mana; then with one of
// each color.
// Expect: the first is refused; the second casts it, and its mana value on the stack is still 9.
#[test]
fn r118_9_a_bringer_takes_one_mana_of_each_color_and_keeps_its_mana_value() {
    let mut t = Board::new(2).fill(10).hand(0, &["Bringer of the Green Dawn"]).build();
    let card = t.find_in(0, Zone::Hand, "Bringer of the Green Dawn");
    t.mana(0, "{W}{U}{B}{R}{1}");
    cite!(["601.2h"]; refused("does not pay that cost"): t.g.clone().act(0, paid("WUBRC", free(card))));
    let mut t = Board::new(2).fill(10).hand(0, &["Bringer of the Green Dawn"]).build();
    let card = t.find_in(0, Zone::Hand, "Bringer of the Green Dawn");
    t.mana(0, "{W}{U}{B}{R}{G}");
    t.g.act(0, paid("WUBRG", free(card))).unwrap();
    cite!(["118.9"]; assert_eq!(t.g.players[0].pool.total(), 0));
    let spell = t.g.stack[0];
    cite!(["118.9c", "202.1"]; assert_eq!(t.g.obj(spell).chars.mana_value, 9));
}

// Rules: 118.9, 601.2h
// Given: player 0 holds Zahid, Djinn of the Lamp ("You may pay {3}{U} and tap an untapped
// artifact you control rather than pay this spell's mana cost."), and controls an Ornithopter.
// When: player 0 casts Zahid for that cost tapping the Ornithopter, once tapped and once not.
// Expect: a tapped Ornithopter can't pay it; untapped, it is tapped and Zahid is cast.
#[test]
fn r118_9_zahid_taps_an_untapped_artifact() {
    for tapped in [true, false] {
        let board = Board::new(2).fill(10).hand(0, &["Zahid, Djinn of the Lamp"]);
        let mut t = if tapped { board.tapped(0, &["Ornithopter"]) } else { board.battlefield(0, &["Ornithopter"]) }.build();
        let (card, thopter) = (t.find_in(0, Zone::Hand, "Zahid, Djinn of the Lamp"), t.find_in_battlefield("Ornithopter"));
        t.mana(0, "{3}{U}");
        let cast = paid("CCCU", Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(vec![vec![thopter]], Box::new(Move::Cast { card, targets: vec![] })))));
        if tapped {
            cite!(["118.9", "601.2h"]; refused("is not what that cost asks for"): t.g.act(0, cast));
        } else {
            t.g.act(0, cast).unwrap();
            cite!(["118.9", "601.2h"]; assert!(t.g.obj(thopter).tapped));
            t.resolve();
            t.expect().rules(["118.9"]).contains(0, Zone::Battlefield, "Zahid, Djinn of the Lamp").check();
        }
    }
}
