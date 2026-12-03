//! "Exchange control of two target creatures.": when the two are controlled by different
//! players, each of those players gains control of the one the other controlled (701.12b);
//! if the whole exchange can't be done, none of it is (701.12a).
use crate::support::*;

/// Player 0 casts Switcheroo at these two creatures, and both players pass.
fn switcheroo(t: &mut T, one: ObjId, other: ObjId) {
    let card = t.find_in(0, Zone::Hand, "Switcheroo");
    t.mana(0, "{4}{U}");
    t.g.act(0, Move::Paying(mana_pool("CCCCU"), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(one), Target::Object(other)]] }))).unwrap();
}

// Rules: 701.12b
// Given: player 0's Hill Giant, player 1's Grizzly Bears.
// When: player 0's Switcheroo resolves, aimed at both.
// Expect: player 0 controls the Bears and player 1 the Giant.
#[test]
fn r701_12b_switcheroo_exchanges_control_of_two_creatures() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Switcheroo"]).build();
    let [giant, bears] = ["Hill Giant", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    switcheroo(&mut t, giant, bears);
    t.pass_all();
    cite!(["701.12b"]; assert_eq!((t.g.controller(giant), t.g.controller(bears)), (1, 0)));
}

// Rules: 701.12b
// Given: player 0's Hill Giant and Grizzly Bears.
// When: player 0's Switcheroo resolves, aimed at both.
// Expect: both have one controller: the exchange does nothing.
#[test]
fn r701_12b_two_creatures_of_one_controller_stay_theirs() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant", "Grizzly Bears"]).hand(0, &["Switcheroo"]).build();
    let [giant, bears] = ["Hill Giant", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    switcheroo(&mut t, giant, bears);
    t.pass_all();
    cite!(["701.12b"]; assert_eq!((t.g.controller(giant), t.g.controller(bears)), (0, 0)));
}

// Rules: 701.12a
// Given: player 0's Hill Giant, player 1's Grizzly Bears; Switcheroo aimed at both.
// When: player 1 destroys the Bears with Lightning Bolt in response.
// Expect: the exchange can't be completed: player 0 still controls the Giant.
#[test]
fn r701_12a_no_part_of_an_exchange_happens_when_one_is_gone() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Switcheroo"]).hand(1, &["Lightning Bolt"]).build();
    let [giant, bears] = ["Hill Giant", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    switcheroo(&mut t, giant, bears);
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    t.pass_all();
    cite!(["701.12a"]; assert_eq!(t.g.controller(giant), 0));
    t.expect().rules(["701.12a"]).zone(1, Zone::Graveyard, &["Grizzly Bears", "Lightning Bolt"]).check();
}
