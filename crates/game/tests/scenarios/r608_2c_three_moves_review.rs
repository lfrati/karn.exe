//! Review of de3b606 and 7c6ec98: "put one of those cards into your hand, one into your graveyard,
//! and one on the bottom" when fewer than three cards are looked at (608.2c, 401.5), and Clone
//! Shell's card staying exiled face down when Clone Shell leaves without dying (603.10a, 406.3).
//! Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Moment of Truth", "Clone Shell", "Unsummon", "Grizzly Bears", "Island", "Plains", "Swamp", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, cards: &[ObjId]) -> Vec<String> { cards.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect() }

// Rules: 608.2c, 401.5
// Given: player 0 holds Moment of Truth ("Look at the top three cards of your library. Put one of
// those cards into your hand, one into your graveyard, and one on the bottom of your library.")
// with a library of two cards, Island over Plains; then of one, Island.
// When: player 0 casts it, choosing the first card offered each time.
// Expect: with two, one card goes to the hand and the other to the graveyard, and the library is
// empty; with one, it goes to the hand and nothing more is asked.
#[test]
fn r401_5_moment_of_truth_with_fewer_than_three_cards() {
    for library in [&["Island", "Plains"][..], &["Island"][..]] {
        let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Moment of Truth"]).library(0, library).build();
        let hand = t.g.players[0].hand.len();
        t.mana(0, "{1}{U}").cast(0, "Moment of Truth", vec![], mana_pool("CU")).unwrap();
        let mut asked = 0;
        for _ in 0..20 {
            match t.g.asked() {
                Some((_, Asked::Priority)) if t.g.stack.is_empty() => break,
                Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
                Some((0, Asked::Objects { among, count, .. })) => { asked += 1; t.g.act(0, Move::Choose(Answer::Objects(among[..count.min(among.len())].to_vec()))).unwrap(); }
                Some((0, Asked::OrderCards { cards, .. })) => { t.g.act(0, Move::Choose(Answer::Objects(cards))).unwrap(); }
                other => panic!("unexpected {other:?}"),
            }
        }
        let case = format!("library {library:?}");
        let graveyard: Vec<String> = names(&t, &t.g.players[0].graveyard.clone()).into_iter().filter(|n| n != "Moment of Truth").collect();
        cite!(["608.2c", "401.5"]; case: case.clone(); assert_eq!(t.g.players[0].hand.len(), hand, "one card into the hand for the spell cast"));
        cite!(["608.2c", "401.5"]; case: case.clone(); assert_eq!(graveyard.len() + 1, library.len()));
        cite!(["401.5"]; case: case.clone(); assert!(t.g.players[0].library.is_empty()));
        assert!(asked <= library.len(), "{case}: asked {asked} times");
    }
}

// Rules: 603.10a, 406.3, 400.7
// Given: player 0 holds Clone Shell ("When this creature enters, look at the top four cards of
// your library, exile one face down … When this creature dies, turn the exiled card face up. If
// it's a creature card, put it onto the battlefield under your control.") and Unsummon.
// When: Clone Shell exiles Grizzly Bears face down; then Unsummon returns Clone Shell to the hand.
// Expect: Clone Shell didn't die: no trigger; the Bears stay exiled face down, unseen by player 1.
#[test]
fn r603_10a_clone_shell_returned_to_hand_leaves_its_card_face_down() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Clone Shell", "Unsummon"]).library(0, &["Island", "Grizzly Bears", "Plains", "Swamp", "Forest"]).build();
    t.mana(0, "{5}").cast(0, "Clone Shell", vec![], mana_pool("CCCCC")).unwrap();
    let Boundary::Question(0, Asked::Objects { .. }) = t.settle() else { panic!("which card to exile: {:?}", t.asked()) };
    let before = t.g.exile.clone();
    let bears = t.find_in(0, Zone::Library, "Grizzly Bears");
    t.answer(0, Answer::Objects(vec![bears])).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.answer(0, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    let exiled = *t.g.exile.iter().find(|o| !before.contains(o)).expect("exiled");
    let shell = t.find_in_battlefield("Clone Shell");
    t.mana(0, "{U}").cast(0, "Unsummon", vec![Tgt::Object(shell)], mana_pool("U")).unwrap();
    t.resolve();
    t.expect().rules(["603.10a"]).contains(0, Zone::Hand, "Clone Shell").check();
    cite!(["603.10a"]; assert!(t.g.stack.is_empty()));
    cite!(["406.3"]; assert!(t.g.exile.contains(&exiled) && t.g.hidden(exiled).is_some() && !t.g.sees(1, exiled)));
}
