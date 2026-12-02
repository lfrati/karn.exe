//! Aven Mindcensor: "If an opponent would search a library, that player searches the top four
//! cards of that library instead." The search is made as normal, but of only those cards: the
//! rest can't be seen or found (701.23, 614.1a), and the whole library is still shuffled.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::Zone;
use ir::Part;

/// Player 1 controls Aven Mindcensor if `censor`; player 0 holds Demonic Tutor and a library
/// of four Islands above a Grizzly Bears, above five Wastes.
fn tutor(censor: bool) -> T {
    let censors: &[&str] = if censor { &["Aven Mindcensor"] } else { &[] };
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Demonic Tutor"])
        .library(0, &["Island", "Island", "Island", "Island", "Grizzly Bears"]).battlefield(1, censors).build();
    t.mana(0, "{1}{B}").cast(0, "Demonic Tutor", vec![], mana_pool("{1}{B}")).unwrap();
    t
}

fn searched(t: &mut T) -> (Vec<game::ObjId>, Vec<game::ObjId>) {
    match t.settle() {
        Boundary::Question(0, Asked::Search { cards, among, .. }) => (cards, among),
        other => panic!("expected player 0 to search: {other:?}"),
    }
}

#[test]
fn r701_23_an_opponent_searches_only_the_top_four_cards() {
    let mut t = tutor(true);
    let bears = t.find_in(0, Zone::Library, "Grizzly Bears");
    let top = t.g.top_cards(0, 4);
    let (cards, among) = searched(&mut t);
    cite!(["701.23", "614.1a"]; assert_eq!(cards, top));
    // the fifth card can't be found, though it is identifiable
    cite!(["701.23"]; assert!(!among.contains(&bears)));
    t.answer(0, Answer::Objects(vec![top[0]])).unwrap().resolve();
    t.expect().rules(["701.23"]).contains(0, Zone::Hand, "Island").check();
}

#[test]
fn r701_23_without_it_the_whole_library_is_searched() {
    let mut t = tutor(false);
    let bears = t.find_in(0, Zone::Library, "Grizzly Bears");
    let (cards, among) = searched(&mut t);
    cite!(["701.23"]; assert_eq!(cards.len(), 10));
    assert!(among.contains(&bears));
}

#[test]
fn r614_1a_its_controllers_own_searches_are_not_replaced() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Demonic Tutor"])
        .battlefield(0, &["Aven Mindcensor"]).build();
    t.mana(0, "{1}{B}").cast(0, "Demonic Tutor", vec![], mana_pool("{1}{B}")).unwrap();
    let (cards, _) = searched(&mut t);
    cite!(["614.1a"]; assert_eq!(cards.len(), 5));
}
