//! Outside the game (400.11): a player's sideboard is the cards they own outside the game
//! (400.11a), which no zone holds and no other player sees; an effect may bring one into the
//! game, and then it stays in (400.11b). The wishes choose "a card you own from outside the
//! game", and learn (701.48a) may reveal a Lesson from there. Every card is read from its
//! Oracle text, with a real fifteen-card sideboard.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::snapshot::Snapshot;
use game::state::Answer;
use game::{Game, Move, Zone};

/// Fifteen cards: three Lessons (two sorceries and one more), three more sorceries, and seven
/// cards a wish for a sorcery does not find.
const SIDEBOARD: [&str; 15] = ["Environmental Sciences", "Environmental Sciences", "Introduction to Prophecy",
    "Divination", "Divination", "Divination", "Lightning Bolt", "Lightning Bolt", "Lightning Bolt",
    "Grizzly Bears", "Grizzly Bears", "Grizzly Bears", "Grizzly Bears", "Island", "Island"];
/// Fifteen cards none of which is a sorcery or a Lesson.
const NO_SORCERY: [&str; 15] = ["Lightning Bolt", "Lightning Bolt", "Lightning Bolt", "Lightning Bolt",
    "Grizzly Bears", "Grizzly Bears", "Grizzly Bears", "Grizzly Bears", "Grizzly Bears",
    "Island", "Island", "Island", "Island", "Island", "Island"];

fn names(t: &T, objects: &[game::ObjId]) -> Vec<String> {
    let mut names: Vec<String> = objects.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}
/// Player 0's sideboard cards with these names.
fn outside_named(t: &T, wanted: &[&str]) -> Vec<game::ObjId> {
    t.g.players[0].outside.iter().copied().filter(|o| wanted.contains(&t.g.obj(*o).chars.name.as_str())).collect()
}
fn sorted(mut v: Vec<game::ObjId>) -> Vec<game::ObjId> { v.sort(); v }

/// Burning Wish: "You may reveal a sorcery card you own from outside the game and put it into
/// your hand. Exile Burning Wish." Cast by player 0 with this sideboard; the opponent has the
/// same one.
fn wish(sideboard: &[&str]) -> T {
    let mut t = Board::new(2).fill(5).hand(0, &["Burning Wish", "Island"]).outside(0, sideboard).outside(1, &SIDEBOARD).build();
    t.mana(0, "{1}{R}");
    t.cast(0, "Burning Wish", vec![], mana_pool("{1}{R}")).unwrap();
    t
}
/// "You may …": player 0 is asked whether (608.2d), with no probe of a hidden pool first, and
/// answers so.
fn may(t: &mut T, yes: bool) {
    match t.settle() {
        Boundary::Question(0, Asked::May) => {}
        other => panic!("player 0 is asked whether, not {other:?}"),
    }
    t.answer(0, if yes { Answer::Yes } else { Answer::No }).unwrap();
}
/// "… reveal a sorcery card you own from outside the game and put it into your hand": having
/// said yes, player 0 is asked which card of those that fit; with none, nothing is chosen and
/// nothing asked, as for a card of a hand (402.3).
fn offered(t: &mut T) -> Vec<game::ObjId> {
    may(t, true);
    match t.settle() {
        Boundary::Question(0, Asked::Objects { among, count: 1, .. }) => sorted(among),
        Boundary::Priority(_) => Vec::new(),
        other => panic!("player 0 is asked which card, not {other:?}"),
    }
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Burning Wish", "Mastermind's Acquisition", "Death Wish", "Pop Quiz", "Environmental Sciences", "Introduction to Prophecy", "Divination"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r400_11a_a_sideboard_is_outside_the_game_and_seen_by_its_owner_alone() {
    let t = Board::new(2).fill(5).outside(0, &SIDEBOARD).build();
    let card = t.g.players[0].outside[0];
    cite!(["400.11a"]; assert_eq!((t.g.players[0].outside.len(), t.g.obj(card).zone), (15, Zone::Outside)));
    // not in a zone of the game: no hand, library or graveyard holds it
    cite!(["400.11"]; assert!(!t.g.players[0].hand.contains(&card) && !t.g.players[0].library.contains(&card)));
    cite!(["400.11a"]; assert_eq!((t.g.sees(0, card), t.g.sees(1, card)), (true, false)));
    let (own, other) = (Snapshot::of(&t.g, Some(0)), Snapshot::of(&t.g, Some(1)));
    cite!(["400.11a"]; assert_eq!(own.players[0].outside.as_ref().map(Vec::len), Some(15)));
    cite!(["400.11a"]; assert_eq!((other.players[0].outside.clone(), other.players[0].outside_size), (None, 15)));
    cite!(["400.11a"]; assert!(!other.objects.iter().any(|o| o.id == card)));
}

#[test]
fn r400_11b_a_wish_puts_a_sorcery_from_the_sideboard_into_its_owners_hand() {
    let mut t = wish(&SIDEBOARD);
    let sorceries = sorted(outside_named(&t, &["Environmental Sciences", "Introduction to Prophecy", "Divination"]));
    // a sorcery card of the owner's own sideboard, not of the opponent's
    cite!(["400.11a", "608.2d"]; assert_eq!(offered(&mut t), sorceries));
    let bolt = outside_named(&t, &["Lightning Bolt"])[0];
    cite!(["608.2d"]; refused("a chosen object is not among the offered objects"): t.clone().answer(0, Answer::Objects(vec![bolt])).map(|_| ()));
    let divination = outside_named(&t, &["Divination"])[0];
    t.answer(0, Answer::Objects(vec![divination])).unwrap();
    t.resolve();
    cite!(["400.11b"]; assert_eq!(t.g.players[0].outside.len(), 14));
    let in_hand = t.find_in(0, Zone::Hand, "Divination");
    cite!(["400.11b"]; assert_eq!(t.g.players[1].outside.len(), 15));
    t.find_in(0, Zone::Exile, "Burning Wish");
    // brought in, it stays in the game: cast, it goes to the graveyard, not back outside
    t.mana(0, "{2}{U}");
    t.cast(0, "Divination", vec![], mana_pool("{2}{U}")).unwrap();
    t.resolve();
    cite!(["400.11b"]; assert_eq!((t.find_in(0, Zone::Graveyard, "Divination") != in_hand, t.g.players[0].outside.len()), (true, 14)));
}

#[test]
fn r400_11a_a_wish_that_finds_nothing() {
    // no sorcery outside the game: yes finds nothing, and the Wish is exiled
    let mut t = wish(&NO_SORCERY);
    cite!(["400.11a", "608.2d"]; assert_eq!(offered(&mut t), Vec::new()));
    t.resolve();
    cite!(["400.11a"]; assert_eq!((t.g.players[0].outside.len(), t.g.players[0].hand.len()), (15, 1)));
    t.find_in(0, Zone::Exile, "Burning Wish");
    // an empty sideboard: nothing to find
    let mut t = wish(&[]);
    cite!(["400.11a"]; assert_eq!(offered(&mut t), Vec::new()));
    t.resolve();
    t.find_in(0, Zone::Exile, "Burning Wish");
}

#[test]
fn r400_11b_a_wish_may_be_declined() {
    let mut t = wish(&SIDEBOARD);
    assert!(matches!(t.settle(), Boundary::Question(0, Asked::May)));
    t.answer(0, Answer::No).unwrap();
    t.resolve();
    cite!(["608.2d"]; assert_eq!((t.g.players[0].outside.len(), names(&t, &t.g.players[0].hand.clone())), (15, vec!["Island".to_string()])));
    t.find_in(0, Zone::Exile, "Burning Wish");
}

/// Mastermind's Acquisition: "Choose one — • Search your library for a card, put that card into
/// your hand, then shuffle. • Put a card you own from outside the game into your hand."
#[test]
fn r400_11b_any_card_you_own_from_outside_the_game() {
    let mut t = Board::new(2).fill(5).hand(0, &["Mastermind's Acquisition"]).outside(0, &SIDEBOARD).outside(1, &NO_SORCERY).build();
    t.mana(0, "{2}{B}{B}");
    let card = t.find_in(0, Zone::Hand, "Mastermind's Acquisition");
    t.g.act(0, Move::Paying(mana_pool("{2}{B}{B}"), Box::new(Move::Modes(vec![1], Box::new(Move::Cast { card, targets: vec![] }))))).unwrap();
    let among = match t.settle() {
        Boundary::Question(0, Asked::Objects { among, count: 1, .. }) => sorted(among),
        other => panic!("player 0 chooses a card, not {other:?}"),
    };
    // any card of the sideboard: a creature, a land, an instant
    cite!(["400.11a", "608.2d"]; assert_eq!(among, sorted(t.g.players[0].outside.clone())));
    let bears = outside_named(&t, &["Grizzly Bears"])[0];
    t.answer(0, Answer::Objects(vec![bears])).unwrap();
    t.resolve();
    cite!(["400.11b"]; assert_eq!((names(&t, &t.g.players[0].hand.clone()), t.g.players[0].outside.len()), (vec!["Grizzly Bears".to_string()], 14)));
}

/// Pop Quiz: "Draw a card. Learn." Learn (701.48a): "You may discard a card. If you do, draw a
/// card. If you didn't discard a card, you may reveal a Lesson card you own from outside the
/// game and put it into your hand."
fn quiz(sideboard: &[&str]) -> T {
    let mut t = Board::new(2).hand(0, &["Pop Quiz", "Grizzly Bears"]).library(0, &["Island", "Lightning Bolt", "Island", "Island"])
        .library(1, &["Island"; 4]).outside(0, sideboard).build();
    t.mana(0, "{2}{U}");
    t.cast(0, "Pop Quiz", vec![], mana_pool("{2}{U}")).unwrap();
    t
}

#[test]
fn r701_48a_learn_discards_a_card_to_draw_one() {
    let mut t = quiz(&SIDEBOARD);
    let bears = t.find_in(0, Zone::Hand, "Grizzly Bears");
    may(&mut t, true);
    match t.settle() {
        Boundary::Question(0, Asked::Objects { among, count: 1, .. }) => cite!(["701.48a"]; assert!(among.contains(&bears))),
        other => panic!("player 0 discards a card, not {other:?}"),
    }
    t.answer(0, Answer::Objects(vec![bears])).unwrap();
    t.resolve();
    // the Quiz's draw and learn's; no Lesson is offered once a card was discarded
    cite!(["701.48a"]; assert_eq!(names(&t, &t.g.players[0].hand.clone()), vec!["Island".to_string(), "Lightning Bolt".to_string()]));
    cite!(["701.48a"]; assert_eq!((t.g.players[0].graveyard.len(), t.g.players[0].outside.len()), (2, 15)));
}

#[test]
fn r701_48a_learn_reveals_a_lesson_from_outside_the_game() {
    let mut t = quiz(&SIDEBOARD);
    may(&mut t, false);
    // a Lesson card: of the sorceries outside the game, not Divination
    let lessons = sorted(outside_named(&t, &["Environmental Sciences", "Introduction to Prophecy"]));
    cite!(["701.48a", "205.3k"]; assert_eq!(offered(&mut t), lessons));
    let prophecy = outside_named(&t, &["Introduction to Prophecy"])[0];
    t.answer(0, Answer::Objects(vec![prophecy])).unwrap();
    t.resolve();
    cite!(["701.48a", "400.11b"]; assert_eq!(names(&t, &t.g.players[0].hand.clone()),
        vec!["Grizzly Bears".to_string(), "Introduction to Prophecy".to_string(), "Island".to_string()]));
    cite!(["400.11b"]; assert_eq!((t.g.players[0].outside.len(), t.g.players[0].graveyard.len()), (14, 1)));
}

#[test]
fn r701_48a_learn_may_do_neither() {
    for sideboard in [&SIDEBOARD[..], &[][..]] {
        let mut t = quiz(sideboard);
        may(&mut t, false);
        // asked even with no Lesson outside the game, which the opponent cannot know
        may(&mut t, false);
        t.resolve();
        cite!(["701.48a"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[0].outside.len()), (2, sideboard.len())));
    }
}

/// Lurrus of the Dream-Den, a companion: one of its owner's sideboard (702.139a), revealed as
/// the game begins (103.2b), and no longer there once a wish brought it in (400.11b).
#[test]
fn r702_139a_the_companion_is_a_card_of_the_sideboard() {
    let defs: Vec<_> = ["Lurrus of the Dream-Den", "Island", "Burning Wish", "Grizzly Bears"].into_iter().map(crate::support::oracle).collect();
    let decks = vec![vec![1; 40], vec![1; 40]];
    let sideboards = vec![vec![3; 14], vec![3; 15]];
    let mut g = Game::start_with_sideboards(defs, &decks, &sideboards, &[Some(0), None], 20, 0, game::start::Initial::Seed(7)).unwrap();
    let lurrus = g.players[0].outside.iter().copied().find(|o| g.obj(*o).card == Some(0)).expect("Lurrus outside the game");
    cite!(["702.139a", "400.11a"]; assert_eq!((g.players[0].outside.len(), g.players[1].outside.len()), (15, 15)));
    let bears = g.players[0].outside.iter().copied().find(|o| *o != lurrus).expect("a sideboard card");
    cite!(["103.2b", "400.11a"]; assert_eq!((g.sees(1, lurrus), g.sees(1, bears), g.sees(0, bears)), (true, false, true)));
    for p in 0..2 { g.act(p, Move::Keep).unwrap(); }
    while g.part != ir::Part::PrecombatMain { g.act(g.decision_maker(g.decision_actor()), Move::Pass).unwrap(); }
    // an effect brought it into the game (400.11b): it is no longer there to be put into its
    // owner's hand by the companion action
    let mut brought = g.clone();
    brought.move_object(lurrus, Zone::Hand);
    brought.players[0].pool.colorless = 3;
    cite!(["702.139a", "400.11b"]; refused("the companion is no longer outside the game (702.139a, 400.11b)"): brought.act(0, crate::support::paid("CCC", Move::Companion)));
    // still outside, it is taken from the sideboard
    g.players[0].pool.colorless = 3;
    g.act(0, crate::support::paid("CCC", Move::Companion)).unwrap();
    cite!(["702.139a"]; assert_eq!((g.players[0].outside.len(), g.players[0].hand.iter().filter(|o| g.obj(**o).card == Some(0)).count()), (14, 1)));
}

/// Death Wish: "You may put a card you own from outside the game into your hand. You lose half
/// your life, rounded up. Exile Death Wish." Put, not revealed: the opponent does not see it.
#[test]
fn r400_11b_a_card_put_into_a_hand_from_outside_the_game_unrevealed() {
    let mut t = Board::new(2).fill(5).hand(0, &["Death Wish"]).outside(0, &SIDEBOARD).build();
    t.mana(0, "{1}{B}{B}");
    t.cast(0, "Death Wish", vec![], mana_pool("{1}{B}{B}")).unwrap();
    let among = match t.settle() {
        Boundary::Question(0, Asked::OptionalObjects { among, .. }) => sorted(among),
        other => panic!("player 0 is asked whether and which card, not {other:?}"),
    };
    // whether and which, one choice of any card of the sideboard (608.2d)
    cite!(["400.11a", "608.2d"]; assert_eq!(among, sorted(t.g.players[0].outside.clone())));
    let bears = outside_named(&t, &["Grizzly Bears"])[0];
    t.answer(0, Answer::OptionalObjects(Some(vec![bears]))).unwrap();
    t.resolve();
    let in_hand = t.find_in(0, Zone::Hand, "Grizzly Bears");
    cite!(["400.11b"]; assert_eq!((t.g.players[0].outside.len(), t.g.players[0].life), (14, 10)));
    cite!(["400.11a", "402.3"]; assert_eq!((t.g.sees(0, in_hand), t.g.sees(1, in_hand)), (true, false)));
    // declined: nothing is put, the life is still lost
    let mut t = Board::new(2).fill(5).hand(0, &["Death Wish"]).outside(0, &SIDEBOARD).build();
    t.mana(0, "{1}{B}{B}");
    t.cast(0, "Death Wish", vec![], mana_pool("{1}{B}{B}")).unwrap();
    assert!(matches!(t.settle(), Boundary::Question(0, Asked::OptionalObjects { .. })));
    t.answer(0, Answer::OptionalObjects(None)).unwrap();
    t.resolve();
    cite!(["608.2d"]; assert_eq!((t.g.players[0].outside.len(), t.g.players[0].hand.len(), t.g.players[0].life), (15, 0, 10)));
}
