//! "Take an extra turn after this one. If Nexus of Fate would be put into a graveyard from
//! anywhere, reveal Nexus of Fate and shuffle it into its owner's library instead.": the second
//! sentence is a static ability of the card, not an instruction of the spell; it functions in
//! every zone the card could be put into a graveyard from (113.6), replacing that event
//! (614.1a).
use crate::support::*;

fn in_library(t: &T, p: usize) -> bool {
    t.g.players[p].library.iter().any(|o| t.g.obj(*o).chars.name == "Nexus of Fate")
}

// Rules: 113.6, 614.1a
// Given: Nexus of Fate in player 0's hand.
// When: player 0 casts it and it resolves.
// Expect: it is shuffled into player 0's library, not put into the graveyard.
#[test]
fn r113_6_nexus_of_fate_resolving_is_shuffled_into_its_library() {
    let mut t = Board::new(2).hand(0, &["Nexus of Fate"]).fill(10).build();
    t.mana(0, "{5}{U}{U}").cast(0, "Nexus of Fate", vec![], mana_pool("CCCCCUU")).unwrap();
    t.pass_all();
    assert!(t.g.stack.is_empty());
    cite!(["113.6", "614.1a"]; assert!(in_library(&t, 0)));
    cite!(["614.1a"]; assert!(t.g.players[0].graveyard.is_empty()));
    assert_eq!(t.g.players[0].library.len(), 11);
}

// Rules: 113.6, 614.1a
// Given: Nexus of Fate and Grizzly Bears in player 1's hand; Mind Rot in player 0's.
// When: player 0 casts Mind Rot at player 1, who discards both.
// Expect: Nexus of Fate, discarded from the hand, is shuffled into player 1's library; the
// Bears are in the graveyard.
#[test]
fn r113_6_nexus_of_fate_discarded_is_shuffled_into_its_library() {
    let mut t = Board::new(2).hand(0, &["Mind Rot"]).hand(1, &["Nexus of Fate", "Grizzly Bears"]).fill(10).build();
    t.mana(0, "{2}{B}").cast(0, "Mind Rot", vec![Tgt::Player(1)], mana_pool("CCB")).unwrap();
    t.pass_all();
    assert!(t.g.stack.is_empty());
    cite!(["113.6", "614.1a"]; assert!(in_library(&t, 1)));
    t.expect().rules(["701.9a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}
