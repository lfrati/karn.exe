//! Review of "the greatest number a player has" (d146773) past the r107_3c and r701_9a checks:
//! Jace's Archivist counts the hands as they were, its controller's the largest; Windfall with
//! every other hand empty counts its caster's; Investigator's Journal with no creature enters with
//! none; Cavern-Hoard Dragon's reduction stops at its generic mana. Every card is read from its
//! Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Windfall", "Jace's Archivist", "Investigator's Journal", "Cavern-Hoard Dragon", "Ornithopter", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn settle_ordering(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 107.3c, 701.9a
// Given: player 0 controls Jace's Archivist ("{U}, {T}: Each player discards their hand, then
// draws cards equal to the greatest number of cards a player discarded this way.") and holds
// three cards; player 1 holds one.
// When: player 0 activates it.
// Expect: three, player 0's own count: each draws three; the four cards are in their owners'
// graveyards; the Archivist is tapped.
#[test]
fn r107_3c_jaces_archivist_counts_its_controllers_hand_too() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Jace's Archivist"])
        .hand(0, &["Grizzly Bears", "Hill Giant", "Ornithopter"]).hand(1, &["Grizzly Bears"]).build();
    let archivist = t.find_in_battlefield("Jace's Archivist");
    t.mana(0, "{U}");
    t.g.act(0, paid("U", Move::Activate { source: archivist, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    settle_ordering(&mut t);
    cite!(["107.3c"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (3, 3)));
    cite!(["701.9a"]; assert_eq!((t.g.players[0].graveyard.len(), t.g.players[1].graveyard.len()), (3, 1)));
    t.expect().rules(["701.9a"]).tapped("Jace's Archivist", true).check();
}

// Rules: 107.3c, 701.9a
// Given: player 0 holds Windfall and two Grizzly Bears; player 1's hand is empty.
// When: player 0 casts Windfall.
// Expect: Windfall itself is on the stack, not discarded: two, player 0's; each draws two.
#[test]
fn r107_3c_windfall_counts_its_casters_discards_with_every_other_hand_empty() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Windfall", "Grizzly Bears", "Grizzly Bears"]).build();
    t.mana(0, "{2}{U}").cast(0, "Windfall", vec![], mana_pool("CCU")).unwrap();
    settle_ordering(&mut t);
    cite!(["107.3c"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (2, 2)));
    t.expect().rules(["701.9a"]).zone(0, Zone::Graveyard, &["Grizzly Bears", "Grizzly Bears", "Windfall"]).zone(1, Zone::Graveyard, &[]).check();
}

// Rules: 107.3c, 614.1c
// Given: player 1 controls Ornithopter (an artifact creature) and player 0 nothing; on another
// board, no creature is on the battlefield; player 0 holds Investigator's Journal.
// When: player 0 casts it.
// Expect: one suspect counter, player 1's one creature; with none, the greatest number is 0 and
// it enters with no counter.
#[test]
fn r107_3c_investigators_journal_counts_an_opponents_creature_and_none() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &["Ornithopter"]).hand(0, &["Investigator's Journal"]).build();
    t.mana(0, "{2}").cast(0, "Investigator's Journal", vec![], mana_pool("CC")).unwrap();
    t.resolve();
    let journal = t.find_in_battlefield("Investigator's Journal");
    cite!(["107.3c", "614.1c"]; assert_eq!(t.g.counters(Target::Object(journal)).get("suspect").copied(), Some(1)));
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Investigator's Journal"]).build();
    t.mana(0, "{2}").cast(0, "Investigator's Journal", vec![], mana_pool("CC")).unwrap();
    t.resolve();
    let journal = t.find_in_battlefield("Investigator's Journal");
    cite!(["107.3c", "614.1c"]; assert_eq!(t.g.counters(Target::Object(journal)).get("suspect").copied().unwrap_or(0), 0));
}

// Rules: 107.3c, 601.2f
// Given: player 1 controls nine Ornithopters; player 0 holds Cavern-Hoard Dragon ({7}{R}{R};
// "costs {X} less to cast, where X is the greatest number of artifacts an opponent controls").
// When: player 0 casts it with {R}{R}.
// Expect: the reduction takes only the {7}: it costs {R}{R}, and the pool is empty after.
#[test]
fn r601_2f_cavern_hoard_dragons_reduction_stops_at_its_generic_mana() {
    let nine = vec!["Ornithopter"; 9];
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &nine).hand(0, &["Cavern-Hoard Dragon"]).build();
    t.mana(0, "{R}{R}");
    cite!(["107.3c", "601.2f"]; ok: t.cast(0, "Cavern-Hoard Dragon", vec![], mana_pool("RR")));
    cite!(["601.2f"]; assert_eq!(t.g.players[0].pool.total(), 0));
    t.resolve();
    t.expect().rules(["601.2f"]).contains(0, Zone::Battlefield, "Cavern-Hoard Dragon").check();
}
