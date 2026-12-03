//! "Search for one card of each description" (f760c62) on the rulings of its cards:
//! - Shard Convergence: a dual land with two of the subtypes may be found as either, and a
//!   second copy as the other (its ruling); three copies can't fill two descriptions.
//! - Lotuslight Dancers: a black-green-blue card found as the black card leaves the green and
//!   blue cards still to be found (its ruling).
//! - Gem of Becoming: fewer cards than descriptions, or none, may be found, and the library is
//!   shuffled either way (its ruling, 701.23b).
//! - Nissa's Encouragement: a card named Forest, not a card with the Forest type (its ruling),
//!   from the library and the graveyard.
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use game::Event;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Shard Convergence", "Lotuslight Dancers", "Gem of Becoming", "Nissa's Encouragement", "Hallowed Fountain", "Watery Grave",
        "Sultai Charm", "Llanowar Elves", "Counterspell", "Brambleweft Behemoth", "Sheltered Thicket", "Island", "Swamp"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }
fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}
fn all(t: &T, p: usize, zone: Zone, name: &str) -> Vec<ObjId> {
    let cards = match zone { Zone::Library => &t.g.players[p].library, Zone::Graveyard => &t.g.players[p].graveyard, _ => unreachable!() };
    cards.iter().copied().filter(|o| t.g.obj(*o).chars.name == name).collect()
}
fn shuffles(t: &T, from: usize) -> usize {
    t.g.log[from..].iter().filter(|e| matches!(e, Event::Shuffled { player: 0, .. })).count()
}

/// The next search player 0 is asked: the cards it may find and how many at most.
fn offered(t: &mut T) -> (Vec<ObjId>, usize) {
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::Search { among, max, .. }) => return (among, max),
            Boundary::Question(0, Asked::May) => { t.g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
            other => panic!("expected a search, got {other:?}"),
        }
    }
}

// Rules: 701.23a
// Given: player 0's library holds three Hallowed Fountains (Plains Island) and Watery Grave
// (Island Swamp); they hold Shard Convergence ("Search your library for a Plains card, an
// Island card, a Swamp card, and a Mountain card. Reveal those cards, put them into your hand,
// then shuffle.").
// When: player 0 casts it.
// Expect: all four lands are offered, up to four; the three Fountains can't all be found, as
// they fit only two descriptions; two Fountains (as the Plains and the Island card) and Watery
// Grave (as the Swamp card) may, and go to the hand.
#[test]
fn r701_23a_shard_convergence_finds_a_dual_land_as_either_type() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Shard Convergence"])
        .library(0, &["Hallowed Fountain", "Hallowed Fountain", "Hallowed Fountain", "Watery Grave", "Island"]).build();
    let fountains = all(&t, 0, Zone::Library, "Hallowed Fountain");
    let [grave, island] = ["Watery Grave", "Island"].map(|n| t.find_in(0, Zone::Library, n));
    t.mana(0, "{3}{G}").cast(0, "Shard Convergence", vec![], mana_pool("{3}{G}")).unwrap();
    let (among, max) = offered(&mut t);
    cite!(["701.23a"]; assert_eq!((sorted(among), max), (sorted(vec![fountains[0], fountains[1], fountains[2], grave, island]), 4)));
    cite!(["701.23a"]; refused("each card found is one of a description no other card found is (701.23a)"):
        t.g.clone().act(0, Move::Choose(Answer::Objects(fountains.clone()))));
    cite!(["701.23a"]; refused("each card found is one of a description no other card found is (701.23a)"):
        t.g.clone().act(0, Move::Choose(Answer::Objects(vec![fountains[0], fountains[1], island]))));
    t.g.act(0, Move::Choose(Answer::Objects(vec![fountains[0], fountains[1], grave]))).unwrap();
    t.resolve();
    cite!(["701.23a"]; assert_eq!(names(&t, &t.g.players[0].hand), ["Hallowed Fountain", "Hallowed Fountain", "Watery Grave"]));
}

// Rules: 701.23a
// Given: player 0's library holds Sultai Charm (black, green and blue), Llanowar Elves (green)
// and Counterspell (blue); they hold Lotuslight Dancers ("When this creature enters, search
// your library for a black card, a green card, and a blue card. Put those cards into your
// graveyard, then shuffle.").
// When: player 0 casts it and its trigger resolves.
// Expect: the Charm as the black card, the Elves and Counterspell may all be found together
// (its ruling), and they go to the graveyard.
#[test]
fn r701_23a_lotuslight_dancers_finds_a_three_color_card_as_one_of_them() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Lotuslight Dancers"])
        .library(0, &["Sultai Charm", "Llanowar Elves", "Counterspell", "Island"]).build();
    let [charm, elves, counter] = ["Sultai Charm", "Llanowar Elves", "Counterspell"].map(|n| t.find_in(0, Zone::Library, n));
    t.mana(0, "{2}{B}{G}{U}").cast(0, "Lotuslight Dancers", vec![], mana_pool("{2}{B}{G}{U}")).unwrap();
    let (among, max) = offered(&mut t);
    cite!(["701.23a"]; assert_eq!((sorted(among), max), (sorted(vec![charm, elves, counter]), 3)));
    t.g.act(0, Move::Choose(Answer::Objects(vec![charm, elves, counter]))).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.g.act(0, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) if t.g.stack.is_empty() => break,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["701.23a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Counterspell", "Llanowar Elves", "Sultai Charm"]));
    cite!(["701.23a"]; assert_eq!(names(&t, &t.g.players[0].library), ["Island"]));
}

// Rules: 701.23b, 701.24a
// Given: player 0 controls Gem of Becoming ("{3}, {T}, Sacrifice this artifact: Search your
// library for an Island card, a Swamp card, and a Mountain card. Reveal those cards, put them
// into your hand, then shuffle."); their library holds Island, Swamp and Mountain.
// When: player 0 activates it and finds only the Island; on another board, finds nothing.
// Expect: the Island goes to the hand and the Swamp and Mountain stay (its ruling); with
// nothing found, the hand is unchanged. The library is shuffled each time.
#[test]
fn r701_23b_gem_of_becoming_may_find_fewer_cards_or_none() {
    for find_island in [true, false] {
        let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Gem of Becoming"])
            .library(0, &["Island", "Swamp", "Mountain"]).build();
        let island = t.find_in(0, Zone::Library, "Island");
        let from = t.g.log.len();
        t.mana(0, "{3}").activate(0, "Gem of Becoming", 0, vec![], mana_pool("{3}")).unwrap();
        let (among, max) = offered(&mut t);
        cite!(["701.23a"]; case: find_island; assert_eq!((among.len(), max), (3, 3)));
        t.g.act(0, Move::Choose(Answer::Objects(if find_island { vec![island] } else { vec![] }))).unwrap();
        t.resolve();
        let hand: Vec<String> = if find_island { vec!["Island".into()] } else { vec![] };
        cite!(["701.23b"]; case: find_island; assert_eq!(names(&t, &t.g.players[0].hand), hand));
        cite!(["701.23b"]; case: find_island; assert_eq!(t.g.players[0].library.len(), if find_island { 2 } else { 3 }));
        cite!(["701.24a"]; case: find_island; assert_eq!(shuffles(&t, from), 1));
    }
}

// Rules: 701.23a, 201.2
// Given: player 0's library holds Sheltered Thicket (a Mountain Forest, not named Forest) and
// Brambleweft Behemoth; their graveyard holds Forest; they hold Nissa's Encouragement ("Search
// your library and graveyard for a card named Forest, a card named Brambleweft Behemoth, and
// a card named Nissa, Genesis Mage. Reveal those cards, put them into your hand, then
// shuffle.").
// When: player 0 casts it and finds the Behemoth in the library and the Forest in the
// graveyard.
// Expect: Sheltered Thicket is never offered (its ruling); the Behemoth and the Forest go to
// the hand.
#[test]
fn r701_23a_nissas_encouragement_finds_cards_by_name_in_library_and_graveyard() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Nissa's Encouragement"])
        .library(0, &["Sheltered Thicket", "Brambleweft Behemoth"]).graveyard(0, &["Forest"]).build();
    let thicket = t.find_in(0, Zone::Library, "Sheltered Thicket");
    t.mana(0, "{4}{G}").cast(0, "Nissa's Encouragement", vec![], mana_pool("{4}{G}")).unwrap();
    for _ in 0..4 {
        match t.settle() {
            Boundary::Question(0, Asked::Search { among, .. }) => {
                cite!(["201.2", "701.23a"]; assert!(!among.contains(&thicket)));
                t.g.act(0, Move::Choose(Answer::Objects(among))).unwrap();
            }
            Boundary::Question(0, Asked::May) => { t.g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
            Boundary::Priority(_) if t.g.stack.is_empty() => break,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["701.23a"]; assert_eq!(names(&t, &t.g.players[0].hand), ["Brambleweft Behemoth", "Forest"]));
    cite!(["201.2"]; assert_eq!(names(&t, &t.g.players[0].library), ["Sheltered Thicket"]));
}
