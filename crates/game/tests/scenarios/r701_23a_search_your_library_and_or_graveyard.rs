//! "Search your library and/or graveyard for …. If you search your library this way, shuffle."
//! Which of the two zones are searched is the searcher's choice; the cards found come from
//! the zones searched (701.23a), and the library is shuffled only if it was searched
//! (Dark Supplicant and Arachnus Spinner rulings: "You only shuffle your library if you
//! choose to search it"). Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, cite, mana_pool, paid};
use game::legal::Asked;
use game::state::Answer;
use game::{Event, Move, ObjId, Zone};
use ir::Part;

fn shuffles(t: &T, player: usize, from: usize) -> usize {
    t.g.log[from..].iter().filter(|e| matches!(e, Event::Shuffled { player: p, .. } if *p == player)).count()
}

fn search(t: &mut T) -> Vec<ObjId> {
    match t.settle() {
        Boundary::Question(0, Asked::Search { among, .. }) => among,
        other => panic!("expected player 0 to search: {other:?}"),
    }
}

fn may(t: &mut T, yes: bool) {
    let boundary = t.settle();
    assert!(matches!(boundary, Boundary::Question(0, Asked::May)), "expected player 0 to be asked: {boundary:?}");
    t.answer(0, if yes { Answer::Yes } else { Answer::No }).unwrap();
}

/// Player 0 casts Vraska's Scorn at player 1 with a Vraska in the library and one in the
/// graveyard, and chooses to search.
fn scorn() -> (T, ObjId, ObjId, usize) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Vraska's Scorn"])
        .library(0, &["Vraska, Scheming Gorgon"]).graveyard(0, &["Vraska, Scheming Gorgon"]).build();
    let in_library = t.find_in(0, Zone::Library, "Vraska, Scheming Gorgon");
    let in_graveyard = t.find_in(0, Zone::Graveyard, "Vraska, Scheming Gorgon");
    let from = t.g.log.len();
    t.mana(0, "{2}{B}{B}").cast(0, "Vraska's Scorn", vec![crate::support::Tgt::Player(1)], mana_pool("{2}{B}{B}")).unwrap();
    may(&mut t, true);
    (t, in_library, in_graveyard, from)
}

#[test]
fn r701_23a_vraskas_scorn_searching_only_the_graveyard_does_not_shuffle() {
    let (mut t, in_library, in_graveyard, from) = scorn();
    // the library is not searched
    may(&mut t, false);
    let among = search(&mut t);
    cite!(["701.23a"]; assert_eq!(among, vec![in_graveyard]));
    cite!(["701.23a"]; assert!(!among.contains(&in_library)));
    t.answer(0, Answer::Objects(vec![in_graveyard])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    // the one from the graveyard is in hand, the other still in the library
    t.expect().rules(["701.23a", "120.3"]).life(1, 16).zone(0, Zone::Hand, &["Vraska, Scheming Gorgon"]).zone(0, Zone::Graveyard, &["Vraska's Scorn"]).contains(0, Zone::Library, "Vraska, Scheming Gorgon").check();
}

#[test]
fn r701_23a_vraskas_scorn_searching_the_library_too_shuffles_it() {
    let (mut t, in_library, in_graveyard, from) = scorn();
    may(&mut t, true);
    let among = search(&mut t);
    cite!(["701.23a"]; assert!(among.contains(&in_library) && among.contains(&in_graveyard), "{among:?}"));
    t.answer(0, Answer::Objects(vec![in_library])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 1));
    // the one from the library is in hand, the other still in the graveyard
    t.expect().rules(["701.23a"]).zone(0, Zone::Hand, &["Vraska, Scheming Gorgon"]).contains(0, Zone::Graveyard, "Vraska, Scheming Gorgon").check();
    cite!(["701.23a"]; assert!(!t.g.players[0].library.iter().any(|o| t.g.obj(*o).chars.name == "Vraska, Scheming Gorgon")));
}

#[test]
fn r701_23a_vraskas_scorn_declined_searches_nothing_and_does_not_shuffle() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Vraska's Scorn"])
        .library(0, &["Vraska, Scheming Gorgon"]).build();
    let from = t.g.log.len();
    t.mana(0, "{2}{B}{B}").cast(0, "Vraska's Scorn", vec![crate::support::Tgt::Player(1)], mana_pool("{2}{B}{B}")).unwrap();
    may(&mut t, false);
    t.resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    t.expect().rules(["120.3"]).life(1, 16).contains(0, Zone::Library, "Vraska, Scheming Gorgon").check();
}

#[test]
fn r701_23a_finale_of_devastation_finds_a_creature_in_the_graveyard_without_a_shuffle() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Finale of Devastation"])
        .library(0, &["Craw Wurm"]).graveyard(0, &["Grizzly Bears", "Hill Giant"]).build();
    let (bears, giant, wurm) = (t.find("Grizzly Bears"), t.find("Hill Giant"), t.find("Craw Wurm"));
    let card = t.find_in(0, Zone::Hand, "Finale of Devastation");
    let from = t.g.log.len();
    t.g.players[0].pool = mana_pool("{2}{G}{G}");
    t.g.act(0, paid("{2}{G}{G}", Move::WithX(2, Box::new(Move::Cast { card, targets: vec![] })))).unwrap();
    may(&mut t, false);
    let among = search(&mut t);
    // mana value X or less: the Bears (2), not the Giant (4); the library's Wurm is not searched
    cite!(["701.23a"]; assert_eq!(among, vec![bears]));
    cite!(["701.23a"]; assert!(!among.contains(&giant) && !among.contains(&wurm)));
    t.answer(0, Answer::Objects(vec![bears])).unwrap().resolve();
    t.expect().rules(["701.23a"]).contains(0, Zone::Battlefield, "Grizzly Bears").contains(0, Zone::Graveyard, "Hill Giant").contains(0, Zone::Library, "Craw Wurm").check();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
}

/// Player 0 casts Guidelight Pathmaker with an Ornithopter in the library; its enter trigger
/// asks whether to search.
fn pathmaker(search: bool) -> (T, ObjId, usize) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Guidelight Pathmaker"]).library(0, &["Ornithopter"]).build();
    let thopter = t.find_in(0, Zone::Library, "Ornithopter");
    let from = t.g.log.len();
    t.mana(0, "{4}{W}{U}").cast(0, "Guidelight Pathmaker", vec![], mana_pool("{4}{W}{U}")).unwrap();
    may(&mut t, search);
    (t, thopter, from)
}

#[test]
fn r701_23a_guidelight_pathmaker_shuffles_only_if_you_chose_to_search() {
    // "you may search your library for an artifact card and reveal it. Put it onto the
    // battlefield if its mana value is 2 or less. … If you search your library this way, shuffle."
    let (mut t, thopter, from) = pathmaker(true);
    let among = search(&mut t);
    cite!(["701.23a"]; assert!(among.contains(&thopter)));
    t.answer(0, Answer::Objects(vec![thopter])).unwrap().resolve();
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Guidelight Pathmaker", "Ornithopter"]).check();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 1));

    let (mut t, thopter, from) = pathmaker(false);
    t.resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    cite!(["701.23a"]; assert_eq!(t.g.obj(thopter).zone, Zone::Library));
}

/// Player 0 has cast Unlucky Cabbage Merchant ("When this creature enters, create a Food
/// token. … Whenever you sacrifice a Food, you may search your library for a basic land card
/// and put it onto the battlefield tapped. If you search your library this way, put this
/// creature on the bottom of its owner's library, then shuffle.") and sacrifices its Food.
fn merchant(search: bool) -> (T, usize) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Unlucky Cabbage Merchant"]).library(0, &["Forest"]).build();
    t.mana(0, "{1}{G}").cast(0, "Unlucky Cabbage Merchant", vec![], mana_pool("{1}{G}")).unwrap();
    t.resolve();
    let from = t.g.log.len();
    t.mana(0, "{2}").activate(0, "Food Token", 0, vec![], mana_pool("{2}")).unwrap();
    may(&mut t, search);
    (t, from)
}

#[test]
fn r701_23a_unlucky_cabbage_merchant_goes_to_the_bottom_only_if_you_searched() {
    let (mut t, from) = merchant(true);
    let forest = t.find_in(0, Zone::Library, "Forest");
    let among = search(&mut t);
    cite!(["701.23a"]; assert!(among.contains(&forest)));
    t.answer(0, Answer::Objects(vec![forest])).unwrap().resolve();
    let forest = t.find_in(0, Zone::Battlefield, "Forest");
    cite!(["701.23a"]; assert!(t.g.obj(forest).tapped));
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 1));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Forest"]).contains(0, Zone::Library, "Unlucky Cabbage Merchant").check();

    let (mut t, from) = merchant(false);
    t.resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Unlucky Cabbage Merchant"]).contains(0, Zone::Library, "Forest").check();
}
