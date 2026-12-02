//! "You may put a creature card with mana value 3 or less from your hand or graveyard onto the
//! battlefield": one choice of whether and which, among the cards of either zone that fit, by
//! the player whose zones they are (608.2d). Cards of the hand are seen by that player alone
//! (402.3); the one chosen becomes a new object where it is put (400.7).
//! Danitha, Benalia's Hope ("attached to Danitha") is refused for that entry.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{ObjId, Zone};
use ir::Part;

fn warkite(hand: &[&str], graveyard: &[&str]) -> T {
    let hand: Vec<&str> = std::iter::once("Swift Warkite").chain(hand.iter().copied()).collect();
    Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &hand).graveyard(0, graveyard).build()
}

fn offered(boundary: Boundary) -> Vec<ObjId> {
    match boundary {
        Boundary::Question(0, Asked::OptionalObjects { among, count: 1, .. }) => among,
        other => panic!("expected the controller to choose a card or none: {other:?}"),
    }
}

fn cast_warkite(t: &mut T) -> Vec<ObjId> {
    t.mana(0, "{4}{B}{R}").cast(0, "Swift Warkite", vec![], mana_pool("{4}{B}{R}")).unwrap();
    offered(t.settle())
}

#[test]
fn r608_2d_swift_warkite_offers_the_cards_of_both_zones_that_fit() {
    let mut t = warkite(&["Grizzly Bears", "Hill Giant"], &["Raging Goblin", "Hill Giant"]);
    let bears = t.find_in(0, Zone::Hand, "Grizzly Bears");
    let goblin = t.find_in(0, Zone::Graveyard, "Raging Goblin");
    let mut among = cast_warkite(&mut t);
    among.sort();
    let mut fit = vec![bears, goblin];
    fit.sort();
    // Hill Giant's mana value is 4, in either zone
    cite!(["608.2d"]; assert_eq!(among, fit));
}

#[test]
fn r400_7_swift_warkite_puts_one_from_the_hand_and_returns_it_at_the_end_step() {
    let mut t = warkite(&["Grizzly Bears"], &["Raging Goblin"]);
    let bears = t.find_in(0, Zone::Hand, "Grizzly Bears");
    cast_warkite(&mut t);
    t.answer(0, Answer::OptionalObjects(Some(vec![bears]))).unwrap().resolve();
    let on = t.find_in_battlefield("Grizzly Bears");
    cite!(["400.7"]; assert_ne!(on, bears));
    cite!(["702.10b"]; assert!(t.g.has(on, "Haste")));
    assert_eq!(t.g.obj(t.find_in(0, Zone::Graveyard, "Raging Goblin")).zone, Zone::Graveyard);
    t.to_no_combat(0, Part::End);
    t.expect().rules(["603.7"]).contains(0, Zone::Hand, "Grizzly Bears").check();
}

#[test]
fn r608_2d_swift_warkite_puts_one_from_the_graveyard_or_none() {
    let mut t = warkite(&["Grizzly Bears"], &["Raging Goblin"]);
    let mut none = t.clone();
    let goblin = t.find_in(0, Zone::Graveyard, "Raging Goblin");
    cast_warkite(&mut t);
    t.answer(0, Answer::OptionalObjects(Some(vec![goblin]))).unwrap().resolve();
    t.expect().rules(["608.2d"]).contains(0, Zone::Battlefield, "Raging Goblin").contains(0, Zone::Hand, "Grizzly Bears").check();

    cast_warkite(&mut none);
    none.answer(0, Answer::OptionalObjects(None)).unwrap().resolve();
    none.expect().rules(["608.2d"]).contains(0, Zone::Graveyard, "Raging Goblin").contains(0, Zone::Hand, "Grizzly Bears").check();
}

#[test]
fn r608_2d_dread_tiller_puts_a_land_from_either_zone_onto_the_battlefield_tapped() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Dread Tiller", "Grizzly Bears"])
        .counters("Grizzly Bears", "-1/-1", 1).hand(0, &["Lightning Bolt", "Forest"]).graveyard(0, &["Swamp"]).build();
    let (forest, swamp) = (t.find_in(0, Zone::Hand, "Forest"), t.find_in(0, Zone::Graveyard, "Swamp"));
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![crate::support::Tgt::Object(bears)], mana_pool("{R}")).unwrap();
    let mut among = offered(t.settle());
    among.sort();
    let mut fit = vec![forest, swamp];
    fit.sort();
    cite!(["608.2d"]; assert_eq!(among, fit));
    t.answer(0, Answer::OptionalObjects(Some(vec![swamp]))).unwrap().resolve();
    t.expect().rules(["608.2d"]).tapped("Swamp", true).contains(0, Zone::Hand, "Forest").check();
}

#[test]
fn r700_2d_riveteers_confluence_puts_a_land_from_each_zone_one_mode_at_a_time() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Riveteers Confluence", "Forest"]).graveyard(0, &["Swamp"]).build();
    let (card, forest, swamp) = (t.find_in(0, Zone::Hand, "Riveteers Confluence"), t.find_in(0, Zone::Hand, "Forest"), t.find_in(0, Zone::Graveyard, "Swamp"));
    t.mana(0, "{2}{B}{R}{G}");
    t.g.act(0, game::Move::Modes(vec![1, 2, 2], Box::new(game::Move::Paying(mana_pool("{2}{B}{R}{G}"), Box::new(game::Move::Cast { card, targets: vec![] }))))).unwrap();
    // each mode is followed in turn: the second choice is of what the first left (700.2d)
    let mut among = offered(t.settle());
    among.sort();
    let mut fit = vec![forest, swamp];
    fit.sort();
    cite!(["608.2d"]; assert_eq!(among, fit));
    t.answer(0, Answer::OptionalObjects(Some(vec![swamp]))).unwrap();
    cite!(["700.2d"]; assert_eq!(offered(t.settle()), vec![forest]));
    t.answer(0, Answer::OptionalObjects(Some(vec![forest]))).unwrap().resolve();
    t.expect().tapped("Swamp", true).tapped("Forest", true).check();
}
