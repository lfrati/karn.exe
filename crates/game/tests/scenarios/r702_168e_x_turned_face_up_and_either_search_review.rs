//! More of "X in a morph or disguise cost" (3fe5fd7) and "search for a card of either
//! description" (3881d19), past r702_37f_morph_x and r701_23a_search_for_either_card, on the
//! cards' rulings:
//! - Aurelia's Vindicator with X = 2 exiles a creature and a creature card from a graveyard,
//!   and returns them to their owners' hands as it leaves.
//! - A target that dies before the Vindicator's trigger resolves isn't exiled.
//! - If the Vindicator leaves first, what it then exiles stays exiled.
//! - Starfield Shepherd finds a basic Plains or a creature card of mana value 1 or less,
//!   counting X as 0, and not a nonbasic Plains.
//! - Silver Deputy puts the basic land or Desert it finds on top after the shuffle.
//! - Spinewoods Armadillo searches from the hand.
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastCost;
use game::face::Way;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Aurelia's Vindicator", "Murder", "Grizzly Bears", "Hill Giant", "Starfield Shepherd", "Plains", "Savannah", "Hangarback Walker", "Ornithopter",
        "Llanowar Elves", "Silver Deputy", "Ifnir Deadlands", "Forest", "Tranquil Cove", "Spinewoods Armadillo"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Aurelia's Vindicator face down for {3}, it resolves, and they turn it face
/// up with X = 2: the permanent, with its trigger waiting for targets.
fn vindicator(t: &mut T) -> ObjId {
    let card = t.find_in(0, Zone::Hand, "Aurelia's Vindicator");
    let row = t.g.def(card).unwrap().abilities().iter().position(|a| matches!(a,
        ir::Ability::Keywords(items) if items.iter().any(|i| i.keyword.name() == "Disguise"))).unwrap();
    t.mana(0, "{3}");
    t.g.act(0, paid("CCC", Move::CastFor(CastCost::Alternative(row), Box::new(Move::Cast { card, targets: vec![] })))).unwrap();
    let before = t.g.battlefield.clone();
    t.resolve();
    let it = *t.g.battlefield.iter().find(|o| !before.contains(o)).expect("it entered");
    t.mana(0, "{5}{W}");
    t.g.act(0, paid("CCCCCW", Move::WithX(2, Box::new(Move::TurnFaceUp(it, Way::Disguise))))).unwrap();
    assert!(matches!(t.g.asked(), Some((0, Asked::Targets { .. }))), "{:?}", t.g.asked());
    it
}

fn named(t: &T, zone: &[ObjId], name: &str) -> usize { zone.iter().filter(|o| t.g.obj(**o).chars.name == name).count() }

// Rules: 702.168e, 607.2a, 610.3c
// Given: player 0 holds Aurelia's Vindicator ("Disguise {X}{3}{W}. When this creature is
// turned face up, exile up to X other target creatures from the battlefield and/or creature
// cards from graveyards. When this creature leaves the battlefield, return the exiled cards
// to their owners' hands.") and Murder; player 1 controls Grizzly Bears and has Hill Giant in
// their graveyard.
// When: player 0 turns it face up with X = 2 at the Bears and the Giant card; then destroys it
// with Murder.
// Expect: both are exiled; as it leaves, both are returned to player 1's hand.
#[test]
fn r607_2a_aurelias_vindicator_exiles_from_battlefield_and_graveyard_and_returns_them() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Aurelia's Vindicator", "Murder"]).battlefield(1, &["Grizzly Bears"]).graveyard(1, &["Hill Giant"]).build();
    let (bears, giant) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Graveyard, "Hill Giant"));
    let it = vindicator(&mut t);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears), Target::Object(giant)]])).unwrap();
    t.resolve();
    cite!(["702.168e"]; assert_eq!((named(&t, &t.g.exile, "Grizzly Bears"), named(&t, &t.g.exile, "Hill Giant")), (1, 1)));
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(it)], mana_pool("{1}{B}{B}")).unwrap();
    t.resolve();
    let hand = &t.g.players[1].hand;
    cite!(["607.2a", "610.3c"]; assert_eq!((named(&t, hand, "Grizzly Bears"), named(&t, hand, "Hill Giant"), t.g.exile.len()), (1, 1, 0)));
}

// Rules: 608.2b, 400.7
// Given: as above, without the Giant.
// When: player 0 turns the Vindicator face up at the Bears and, with the trigger on the
// stack, destroys the Bears with Murder.
// Expect: the Bears card in the graveyard is a new object, an illegal target (its ruling): it
// isn't exiled.
#[test]
fn r608_2b_aurelias_vindicator_doesnt_exile_a_target_that_died() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Aurelia's Vindicator", "Murder"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    vindicator(&mut t);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(bears)], mana_pool("{1}{B}{B}")).unwrap();
    t.resolve();
    cite!(["608.2b", "400.7"]; assert_eq!((named(&t, &t.g.players[1].graveyard, "Grizzly Bears"), named(&t, &t.g.exile, "Grizzly Bears")), (1, 0)));
}

// Rules: 607.2a, 610.3c, 603.6c
// Given: as above.
// When: player 0 turns the Vindicator face up at the Bears and, with the trigger on the
// stack, destroys the Vindicator with Murder.
// Expect: its leaves-the-battlefield trigger resolves first and returns nothing; then the
// Bears are exiled, and stay exiled (its ruling).
#[test]
fn r610_3c_aurelias_vindicator_gone_first_exiles_for_good() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Aurelia's Vindicator", "Murder"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    let it = vindicator(&mut t);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(it)], mana_pool("{1}{B}{B}")).unwrap();
    t.resolve();
    cite!(["603.6c"]; assert!(!t.g.battlefield.contains(&it)));
    cite!(["607.2a", "610.3c"]; assert_eq!((named(&t, &t.g.exile, "Grizzly Bears"), named(&t, &t.g.players[1].hand, "Grizzly Bears")), (1, 0)));
}

/// The cards the pending search may find, sorted.
fn offered(t: &mut T) -> Vec<ObjId> {
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::Search { mut among, .. }) => { among.sort(); return among; }
            Boundary::Question(0, Asked::May) => { t.g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
            other => panic!("expected a search, got {other:?}"),
        }
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }

// Rules: 701.23a, 202.3e
// Given: player 0's library holds Plains, Savannah (a nonbasic Forest Plains), Hangarback
// Walker ({X}{X}), Ornithopter ({0}), Llanowar Elves ({G}) and Grizzly Bears ({1}{G}); they
// hold Starfield Shepherd ("When this creature enters, search your library for a basic Plains
// card or a creature card with mana value 1 or less, ...").
// When: player 0 casts it.
// Expect: Plains, Hangarback Walker (X is 0 in the library, its ruling), Ornithopter and the
// Elves may be found; Savannah and the Bears may not.
#[test]
fn r202_3e_starfield_shepherd_counts_x_as_0_and_wants_a_basic_plains() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Starfield Shepherd"])
        .library(0, &["Plains", "Savannah", "Hangarback Walker", "Ornithopter", "Llanowar Elves", "Grizzly Bears"]).build();
    let found = ["Plains", "Hangarback Walker", "Ornithopter", "Llanowar Elves"].map(|n| t.find_in(0, Zone::Library, n));
    t.mana(0, "{3}{W}{W}").cast(0, "Starfield Shepherd", vec![], mana_pool("{3}{W}{W}")).unwrap();
    cite!(["701.23a", "202.3e"]; assert_eq!(offered(&mut t), sorted(found.to_vec())));
}

// Rules: 701.23a, 701.24a
// Given: player 0's library holds Forest, Ifnir Deadlands (a nonbasic Desert), Tranquil Cove
// and Grizzly Bears; they hold Silver Deputy ("When this creature enters, you may search your
// library for a basic land card or a Desert card, reveal it, then shuffle and put it on
// top.").
// When: player 0 casts it and finds Ifnir Deadlands.
// Expect: Forest or Ifnir Deadlands may be found; the Deadlands are on top after the shuffle.
#[test]
fn r701_24a_silver_deputy_puts_the_card_it_finds_on_top_after_the_shuffle() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Silver Deputy"]).library(0, &["Forest", "Ifnir Deadlands", "Tranquil Cove", "Grizzly Bears"]).build();
    let (forest, desert) = (t.find_in(0, Zone::Library, "Forest"), t.find_in(0, Zone::Library, "Ifnir Deadlands"));
    t.mana(0, "{2}").cast(0, "Silver Deputy", vec![], mana_pool("{2}")).unwrap();
    cite!(["701.23a"]; assert_eq!(offered(&mut t), sorted(vec![forest, desert])));
    t.g.act(0, Move::Choose(Answer::Objects(vec![desert]))).unwrap();
    t.resolve();
    let library = &t.g.players[0].library;
    cite!(["701.24a"]; assert_eq!((library.len(), t.g.obj(*library.last().unwrap()).chars.name.as_str()), (4, "Ifnir Deadlands")));
}

// Rules: 602.2, 701.23a
// Given: player 0 holds Spinewoods Armadillo ("{1}{G}, Discard this card: Search your library
// for a basic land card or a Desert card, reveal it, put it into your hand, then shuffle. You
// gain 3 life."); their library holds Forest and Tranquil Cove.
// When: player 0 activates it from the hand.
// Expect: only the Forest may be found; it is put into the hand, the Armadillo is in the
// graveyard and player 0 is at 23.
#[test]
fn r602_2_spinewoods_armadillo_searches_from_the_hand() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Spinewoods Armadillo"]).library(0, &["Forest", "Tranquil Cove"]).build();
    let (armadillo, forest) = (t.find_in(0, Zone::Hand, "Spinewoods Armadillo"), t.find_in(0, Zone::Library, "Forest"));
    t.mana(0, "{1}{G}");
    let ability = (0..6).find(|i| t.g.clone().act(0, paid("CG", Move::Activate { source: armadillo, ability: *i, targets: vec![], paying: vec![] })).is_ok()).expect("its activated ability");
    t.g.act(0, paid("CG", Move::Activate { source: armadillo, ability, targets: vec![], paying: vec![] })).unwrap();
    cite!(["701.23a"]; assert_eq!(offered(&mut t), vec![forest]));
    t.g.act(0, Move::Choose(Answer::Objects(vec![forest]))).unwrap();
    t.resolve();
    cite!(["602.2", "701.23a"]; assert_eq!((named(&t, &t.g.players[0].hand, "Forest"), named(&t, &t.g.players[0].graveyard, "Spinewoods Armadillo"), t.g.players[0].life), (1, 1, 23)));
}
