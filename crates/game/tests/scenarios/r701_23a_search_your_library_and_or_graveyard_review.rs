//! Review of "If you search your library this way, shuffle" (1ea59bd) past the cards its own
//! tests cover, on the side that must not change: a search of the hand and/or the library
//! inside "if you do" (Last Light of Durin's Day) asks nothing and shuffles nothing when the
//! condition fails; "a card with the same name as that spell" (Mishra, Artificer Prodigy) finds
//! only that name and only in the zones searched; a search of the graveyard, hand and/or library
//! (Gate to the Afterlife) keeps its own activation condition. Every card is read from its
//! Oracle text.
use crate::support::*;
use game::state::Answer;
use game::Event;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Last Light of Durin's Day", "Mishra, Artificer Prodigy", "Gate to the Afterlife", "God-Pharaoh's Gift", "Shivan Dragon",
        "Ornithopter", "Memnite", "Mountain", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn shuffles(t: &T, player: usize, from: usize) -> usize {
    t.g.log[from..].iter().filter(|e| matches!(e, Event::Shuffled { player: p, .. } if *p == player)).count()
}

fn may(t: &mut T, yes: bool) {
    let boundary = t.settle();
    assert!(matches!(boundary, Boundary::Question(0, Asked::May)), "expected player 0 to be asked: {boundary:?}");
    t.answer(0, if yes { Answer::Yes } else { Answer::No }).unwrap();
}

fn search(t: &mut T) -> Vec<ObjId> {
    match t.settle() {
        Boundary::Question(0, Asked::Search { among, .. }) => among,
        other => panic!("expected player 0 to search: {other:?}"),
    }
}

/// Player 0 controls Last Light of Durin's Day with `counters` quest counters, holds Shivan
/// Dragon and a Mountain, and has another Shivan Dragon in the library; they play the Mountain.
fn last_light(counters: u32) -> (T, usize) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Last Light of Durin's Day"])
        .counters("Last Light of Durin's Day", "quest", counters).hand(0, &["Shivan Dragon", "Mountain"]).library(0, &["Shivan Dragon"]).build();
    let mountain = t.find_in(0, Zone::Hand, "Mountain");
    let from = t.g.log.len();
    t.g.act(0, Move::PlayLand(mountain)).unwrap();
    (t, from)
}

// Rules: 701.23a, 701.24a, 603.2
// Given: player 0 controls Last Light of Durin's Day ("Whenever a Mountain you control enters,
// put a quest counter on this enchantment. If it has six or more quest counters on it,
// sacrifice it. If you do, search your hand and/or library for a Dragon card and put it onto
// the battlefield. If you search your library this way, shuffle.") with five quest counters,
// holds Shivan Dragon and a Mountain, and has a Shivan Dragon in the library.
// When: player 0 plays the Mountain, does not search the library, and finds the Dragon in hand;
// on another board, the enchantment has four counters.
// Expect: the enchantment is sacrificed, the Dragon from hand enters, the one in the library
// stays and nothing is shuffled; with four counters, it gets its fifth, stays, nothing is asked
// or searched, and nothing is shuffled.
#[test]
fn r701_23a_last_light_of_durins_day_searches_the_hand_only_once_sacrificed() {
    let (mut t, from) = last_light(5);
    let (in_hand, in_library) = (t.find_in(0, Zone::Hand, "Shivan Dragon"), t.find_in(0, Zone::Library, "Shivan Dragon"));
    may(&mut t, false);
    let among = search(&mut t);
    cite!(["701.23a"]; assert_eq!(among, vec![in_hand]));
    t.answer(0, Answer::Objects(vec![in_hand])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    cite!(["701.23a"]; assert_eq!(t.g.obj(in_library).zone, Zone::Library));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Mountain", "Shivan Dragon"]).zone(0, Zone::Graveyard, &["Last Light of Durin's Day"])
        .zone(0, Zone::Hand, &[]).check();

    let (mut t, from) = last_light(4);
    cite!(["603.2"]; assert!(matches!(t.settle(), Boundary::Priority(0))));
    let light = t.find_in_battlefield("Last Light of Durin's Day");
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    cite!(["603.2"]; assert_eq!(t.g.obj(light).counters.get("quest"), Some(&5)));
    t.expect().rules(["701.23a"]).zone(0, Zone::Hand, &["Shivan Dragon"]).zone(0, Zone::Battlefield, &["Last Light of Durin's Day", "Mountain"]).check();
}

/// Player 0 controls Mishra, Artificer Prodigy and casts Ornithopter, with another in hand,
/// one in the graveyard and one in the library; Memnite is in hand and graveyard too.
fn mishra() -> (T, usize, [ObjId; 3], [ObjId; 2]) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Mishra, Artificer Prodigy"])
        .hand(0, &["Ornithopter", "Ornithopter", "Memnite"]).graveyard(0, &["Ornithopter", "Memnite"]).library(0, &["Ornithopter"]).build();
    let hand: Vec<ObjId> = t.g.players[0].hand.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Ornithopter").collect();
    let (cast, kept) = (hand[0], hand[1]);
    let (graveyard, library) = (t.find_in(0, Zone::Graveyard, "Ornithopter"), t.find_in(0, Zone::Library, "Ornithopter"));
    let memnites = [t.find_in(0, Zone::Hand, "Memnite"), t.find_in(0, Zone::Graveyard, "Memnite")];
    let from = t.g.log.len();
    t.g.act(0, Move::Cast { card: cast, targets: vec![] }).unwrap();
    (t, from, [kept, graveyard, library], memnites)
}

// Rules: 701.23a, 701.24a
// Given: player 0 controls Mishra, Artificer Prodigy ("Whenever you cast an artifact spell, you
// may search your graveyard, hand, and/or library for a card with the same name as that spell
// and put it onto the battlefield. If you search your library this way, shuffle."), holds two
// Ornithopters and Memnite, has an Ornithopter and Memnite in the graveyard and an Ornithopter
// in the library.
// When: player 0 casts an Ornithopter and searches, not the library, taking the one in hand;
// then, on another board, searches the library too, taking the one there.
// Expect: only the Ornithopters of the hand and graveyard are found, not the library's, nor a
// Memnite; it enters, with the cast one, and nothing is shuffled. Searching the library too
// finds all three Ornithopters, and the library is shuffled once.
#[test]
fn r701_23a_mishra_finds_the_spells_name_only_in_the_zones_searched() {
    let (mut t, from, [kept, graveyard, library], memnites) = mishra();
    may(&mut t, true);
    may(&mut t, false);
    let among = search(&mut t);
    cite!(["701.23a"]; assert!(among.contains(&kept) && among.contains(&graveyard), "{among:?}"));
    cite!(["701.23a"]; assert!(!among.contains(&library) && !memnites.iter().any(|m| among.contains(m)), "{among:?}"));
    t.answer(0, Answer::Objects(vec![kept])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Mishra, Artificer Prodigy", "Ornithopter", "Ornithopter"]).zone(0, Zone::Hand, &["Memnite"])
        .zone(0, Zone::Graveyard, &["Memnite", "Ornithopter"]).contains(0, Zone::Library, "Ornithopter").check();

    let (mut t, from, [kept, graveyard, library], _) = mishra();
    may(&mut t, true);
    may(&mut t, true);
    let among = search(&mut t);
    cite!(["701.23a"]; assert!([kept, graveyard, library].iter().all(|o| among.contains(o)), "{among:?}"));
    t.answer(0, Answer::Objects(vec![library])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 1));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["Mishra, Artificer Prodigy", "Ornithopter", "Ornithopter"])
        .zone(0, Zone::Hand, &["Memnite", "Ornithopter"]).check();
    cite!(["701.23a"]; assert!(!t.g.players[0].library.iter().any(|o| t.g.obj(*o).chars.name == "Ornithopter")));
}

/// Player 0 controls Gate to the Afterlife, holds God-Pharaoh's Gift, has another in the
/// library, and `creatures` Grizzly Bears in the graveyard.
fn gate(creatures: usize) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Gate to the Afterlife"]).hand(0, &["God-Pharaoh's Gift"])
        .library(0, &["God-Pharaoh's Gift"]).graveyard(0, &vec!["Grizzly Bears"; creatures]).build()
}

// Rules: 602.5b, 701.23a, 701.24a
// Given: player 0 controls Gate to the Afterlife ("{2}, {T}, Sacrifice this artifact: Search
// your graveyard, hand, and/or library for a card named God-Pharaoh's Gift and put it onto the
// battlefield. If you search your library this way, shuffle. Activate only if there are six or
// more creature cards in your graveyard."), holds God-Pharaoh's Gift and has another in the
// library.
// When: with five creature cards in the graveyard, player 0 activates it; with six, activates
// it, does not search the library, and takes the Gift from hand.
// Expect: with five it is refused; with six the Gift from hand enters, the Gate is in the
// graveyard, the library's Gift stays and nothing is shuffled.
#[test]
fn r602_5b_gate_to_the_afterlife_needs_six_creatures_and_searches_the_zones_chosen() {
    let t = gate(5);
    let source = t.find_in_battlefield("Gate to the Afterlife");
    cite!(["602.5b"]; refused("the activation condition does not hold (602.5)"): t.g.clone().act(0, paid("{2}", Move::Activate { source, ability: 1, targets: vec![], paying: vec![] })).map(|_| ()));

    let mut t = gate(6);
    let source = t.find_in_battlefield("Gate to the Afterlife");
    let (in_hand, in_library) = (t.find_in(0, Zone::Hand, "God-Pharaoh's Gift"), t.find_in(0, Zone::Library, "God-Pharaoh's Gift"));
    let from = t.g.log.len();
    t.g.players[0].pool = mana_pool("{2}");
    cite!(["602.5b"]; ok: t.g.act(0, paid("{2}", Move::Activate { source, ability: 1, targets: vec![], paying: vec![] })));
    may(&mut t, false);
    let among = search(&mut t);
    cite!(["701.23a"]; assert_eq!(among, vec![in_hand]));
    t.answer(0, Answer::Objects(vec![in_hand])).unwrap().resolve();
    cite!(["701.24a"]; assert_eq!(shuffles(&t, 0, from), 0));
    cite!(["701.23a"]; assert_eq!(t.g.obj(in_library).zone, Zone::Library));
    t.expect().rules(["701.23a"]).zone(0, Zone::Battlefield, &["God-Pharaoh's Gift"]).contains(0, Zone::Graveyard, "Gate to the Afterlife").check();
}
