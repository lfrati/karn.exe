//! "Search your library for an instant card or a card with flash" (Mystical Teachings), "for
//! a basic land card or a Gate card" (Gatecreeper Vine): one card that fits either
//! description may be found (701.23a). Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Mystical Teachings", "Gatecreeper Vine", "Lightning Bolt", "Ambush Viper", "Divination", "Grizzly Bears",
        "Forest", "Azorius Guildgate", "Tranquil Cove", "Starfield Shepherd", "Forging the Tyrite Sword", "Silver Deputy",
        "Outcaster Greenblade", "Spinewoods Armadillo", "Waterlogged Teachings"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The cards the pending search may find, and how many at most.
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
// Given: player 0's library holds Lightning Bolt, Ambush Viper (a creature with flash),
// Divination and Grizzly Bears; they hold Mystical Teachings.
// When: player 0 casts it.
// Expect: the search may find one card, Lightning Bolt or Ambush Viper; Ambush Viper is put
// into the hand.
#[test]
fn r701_23a_mystical_teachings_finds_an_instant_or_a_card_with_flash() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Mystical Teachings"])
        .library(0, &["Lightning Bolt", "Ambush Viper", "Divination", "Grizzly Bears"]).build();
    let (bolt, viper) = (t.find_in(0, Zone::Library, "Lightning Bolt"), t.find_in(0, Zone::Library, "Ambush Viper"));
    t.mana(0, "{3}{U}").cast(0, "Mystical Teachings", vec![], mana_pool("{3}{U}")).unwrap();
    let (mut among, max) = offered(&mut t);
    among.sort();
    cite!(["701.23a"]; assert_eq!((among, max), ({ let mut v = vec![bolt, viper]; v.sort(); v }, 1)));
    t.g.act(0, Move::Choose(Answer::Objects(vec![viper]))).unwrap();
    t.resolve();
    cite!(["701.23a"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Ambush Viper")));
}

// Rules: 701.23a
// Given: player 0's library holds Forest, Azorius Guildgate and Tranquil Cove; they hold
// Gatecreeper Vine ("When this creature enters, you may search your library for a basic land
// card or a Gate card, reveal it, put it into your hand, then shuffle.").
// When: player 0 casts it and searches.
// Expect: Forest or Azorius Guildgate may be found, not Tranquil Cove.
#[test]
fn r701_23a_gatecreeper_vine_finds_a_basic_land_or_a_gate() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Gatecreeper Vine"])
        .library(0, &["Forest", "Azorius Guildgate", "Tranquil Cove"]).build();
    let (forest, gate) = (t.find_in(0, Zone::Library, "Forest"), t.find_in(0, Zone::Library, "Azorius Guildgate"));
    t.mana(0, "{1}{G}").cast(0, "Gatecreeper Vine", vec![], mana_pool("{1}{G}")).unwrap();
    let (mut among, max) = offered(&mut t);
    among.sort();
    cite!(["701.23a"]; assert_eq!((among, max), ({ let mut v = vec![forest, gate]; v.sort(); v }, 1)));
    t.g.act(0, Move::Choose(Answer::Objects(vec![gate]))).unwrap();
    t.resolve();
    cite!(["701.23a"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Azorius Guildgate")));
}
