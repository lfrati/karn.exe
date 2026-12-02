//! "Each player shuffles their hand and graveyard into their library", "target player
//! untaps all lands they control": what "their" says is the acting player's own (701.24a).
use crate::support;
use support::*;

// Rules: 701.24a, 400.3, 121.2
// Given: three players; player 0 holds Timetwister ("Each player shuffles their hand and
// graveyard into their library, then draws seven cards.") and a Bears; player 1 holds a Bears
// and has two cards in their graveyard; player 2 holds nothing and has one.
// When: player 0 casts Timetwister.
// Expect: each player's hand and graveyard go into their own library; each draws seven;
// only Timetwister is then in a graveyard.
#[test]
fn r701_24a_timetwister_shuffles_each_players_own_hand_and_graveyard() {
    let mut t = Board::new(3).hand(0, &["Timetwister", "Grizzly Bears"]).hand(1, &["Grizzly Bears"])
        .graveyard(1, &["Hill Giant", "Llanowar Elves"]).graveyard(2, &["Hill Giant"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let total = |t: &T, p: usize| { let pl = &t.g.players[p]; pl.hand.len() + pl.graveyard.len() + pl.library.len() };
    let before: Vec<usize> = (0..3).map(|p| total(&t, p)).collect();
    t.mana(0, "{2}{U}");
    t.cast(0, "Timetwister", vec![], mana_pool("CCU")).unwrap();
    t.resolve();
    for p in 0..3 {
        cite!(["121.2"]; assert_eq!(t.g.players[p].hand.len(), 7, "player {p}"));
        cite!(["400.3"]; assert!(t.g.players[p].hand.iter().chain(&t.g.players[p].library).all(|o| t.g.obj(*o).owner == p), "player {p}"));
        cite!(["701.24a"]; assert_eq!(total(&t, p), before[p], "player {p}"));
    }
    cite!(["701.24a"]; assert!(t.g.players[1].graveyard.is_empty() && t.g.players[2].graveyard.is_empty()));
    t.expect().rules(["608.2n"]).zone(0, Zone::Graveyard, &["Timetwister"]).check();
}

// Rules: 701.26b
// Given: player 0 controls two tapped Forests; player 1 controls two tapped Forests;
// player 0 holds Early Harvest ("Target player untaps all basic lands they control.").
// When: player 0 casts it targeting player 1.
// Expect: player 1's Forests untap; player 0's stay tapped.
#[test]
fn r701_26b_early_harvest_untaps_the_target_players_lands_only() {
    let mut t = Board::new(2).hand(0, &["Early Harvest"]).tapped(0, &["Forest", "Forest"]).tapped(1, &["Forest", "Forest"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{1}{G}{G}");
    t.cast(0, "Early Harvest", vec![player(1)], mana_pool("CGG")).unwrap();
    t.resolve();
    let tapped = |t: &T, p: usize| t.g.battlefield.iter().filter(|o| t.g.controller(**o) == p && t.g.obj(**o).tapped).count();
    cite!(["701.26b"]; assert_eq!((tapped(&t, 0), tapped(&t, 1)), (2, 0)));
}

// Rules: 406.1
// Given: each player has a land card and a creature card in their graveyard; player 0 holds
// Mudhole ("Target player exiles all land cards from their graveyard.").
// When: player 0 casts it targeting player 1.
// Expect: only player 1's land card is exiled.
#[test]
fn r406_1_mudhole_exiles_only_the_target_players_land_cards() {
    let mut t = Board::new(2).hand(0, &["Mudhole"]).graveyard(0, &["Forest", "Grizzly Bears"]).graveyard(1, &["Forest", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}{R}");
    t.cast(0, "Mudhole", vec![player(1)], mana_pool("CCR")).unwrap();
    t.resolve();
    t.expect().rules(["406.1"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(0, Zone::Graveyard, &["Forest", "Grizzly Bears", "Mudhole"]).check();
}
