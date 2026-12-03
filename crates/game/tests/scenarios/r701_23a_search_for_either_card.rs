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

#[test]
fn the_cards_that_search_for_one_of_each_run() {
    for name in ["Conflux", "Krosan Verge", "Axgard Armory", "Corpse Harvester", "Gem of Becoming", "Shard Convergence",
        "Lotuslight Dancers", "Nissa's Encouragement", "Alpine Houndmaster", "Journey for the Elixir", "Aang's Journey",
        "Azorius Charm", "Dovin's Veto", "Llanowar Elves", "Savannah", "Plains", "Pacifism", "Bonesplitter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }

// Rules: 701.23a
// Given: player 0's library holds Azorius Charm and Dovin's Veto (both white and blue),
// Grizzly Bears, Llanowar Elves, Lightning Bolt and Forest; they hold Conflux ("Search your
// library for a white card, a blue card, a black card, a red card, and a green card.").
// When: player 0 casts it.
// Expect: every colored card may be found, up to five; two green cards can't both be found,
// as only one green card is; Azorius Charm as the white card and Dovin's Veto as the blue one
// may (Conflux ruling), and with the Bears and the Bolt the four go to the hand.
#[test]
fn r701_23a_conflux_finds_one_card_of_each_color() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Conflux"])
        .library(0, &["Azorius Charm", "Dovin's Veto", "Grizzly Bears", "Llanowar Elves", "Lightning Bolt", "Forest"]).build();
    let [charm, veto, bears, elves, bolt] = ["Azorius Charm", "Dovin's Veto", "Grizzly Bears", "Llanowar Elves", "Lightning Bolt"]
        .map(|n| t.find_in(0, Zone::Library, n));
    t.mana(0, "{3}{W}{U}{B}{R}{G}").cast(0, "Conflux", vec![], mana_pool("{3}{W}{U}{B}{R}{G}")).unwrap();
    let (among, max) = offered(&mut t);
    cite!(["701.23a"]; assert_eq!((sorted(among), max), (sorted(vec![charm, veto, bears, elves, bolt]), 5)));
    cite!(["701.23a"]; refused("each card found is one of a description no other card found is (701.23a)"):
        t.g.act(0, Move::Choose(Answer::Objects(vec![bears, elves]))));
    t.g.act(0, Move::Choose(Answer::Objects(vec![charm, veto, bears, bolt]))).unwrap();
    t.resolve();
    let hand: Vec<String> = t.g.players[0].hand.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    cite!(["701.23a"]; assert_eq!(sorted_names(hand), ["Azorius Charm", "Dovin's Veto", "Grizzly Bears", "Lightning Bolt"]));
}

fn sorted_names(mut v: Vec<String>) -> Vec<String> { v.sort(); v }

// Rules: 701.23a
// Given: player 0 controls Krosan Verge ("{2}, {T}, Sacrifice this land: Search your library
// for a Forest card and a Plains card, put them onto the battlefield tapped, then shuffle.");
// their library holds Savannah (a Forest Plains), Forest, another Forest and Swamp.
// When: player 0 activates it.
// Expect: Savannah and the Forests may be found; Savannah counts as only one of the two, so
// it and a Forest may be found together but two Forests can't; Savannah and a Forest enter
// tapped.
#[test]
fn r701_23a_krosan_verge_finds_a_forest_and_a_plains() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Krosan Verge"])
        .library(0, &["Savannah", "Forest", "Forest", "Swamp"]).build();
    let savannah = t.find_in(0, Zone::Library, "Savannah");
    let forests: Vec<ObjId> = t.g.players[0].library.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Forest").collect();
    t.mana(0, "{2}").activate(0, "Krosan Verge", 2, vec![], mana_pool("{2}")).unwrap();
    let (among, max) = offered(&mut t);
    cite!(["701.23a"]; assert_eq!((sorted(among), max), (sorted(vec![savannah, forests[0], forests[1]]), 2)));
    cite!(["701.23a"]; refused("each card found is one of a description no other card found is (701.23a)"):
        t.g.act(0, Move::Choose(Answer::Objects(forests.clone()))));
    t.g.act(0, Move::Choose(Answer::Objects(vec![savannah, forests[0]]))).unwrap();
    t.resolve();
    let mut entered: Vec<(String, bool)> = t.g.battlefield.iter().map(|o| (t.g.obj(*o).chars.name.clone(), t.g.obj(*o).tapped)).collect();
    entered.sort();
    cite!(["701.23a"]; assert_eq!(entered, [("Forest".to_string(), true), ("Savannah".to_string(), true)]));
}
