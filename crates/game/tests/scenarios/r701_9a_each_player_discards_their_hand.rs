//! "Each player discards their hand": the hand is each discarding player's own (701.9a).
use crate::support;
use support::*;

// Rules: 701.9a, 121.2
// Given: three players; player 0 holds Wheel of Fortune ("Each player discards their hand,
// then draws seven cards.") and two Grizzly Bears; player 1 holds one Bears, player 2 three.
// When: player 0 casts Wheel of Fortune.
// Expect: each player's own hand goes to their own graveyard, and each draws seven.
#[test]
fn r701_9a_wheel_of_fortune_discards_each_players_own_hand() {
    let mut t = Board::new(3).hand(0, &["Wheel of Fortune", "Grizzly Bears", "Grizzly Bears"]).hand(1, &["Grizzly Bears"])
        .hand(2, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let hand_sizes: Vec<usize> = t.g.players.iter().map(|p| p.hand.len()).collect();
    let graveyards: Vec<usize> = t.g.players.iter().map(|p| p.graveyard.len()).collect();
    t.mana(0, "{2}{R}");
    t.cast(0, "Wheel of Fortune", vec![], mana_pool("CCR")).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    for p in 0..3 {
        // player 0's hand had the Wheel, which is now in the graveyard too
        let discarded = if p == 0 { hand_sizes[p] - 1 } else { hand_sizes[p] };
        let wheel = usize::from(p == 0);
        cite!(["701.9a"]; assert_eq!(t.g.players[p].graveyard.len(), graveyards[p] + discarded + wheel, "player {p}"));
        cite!(["121.2"]; assert_eq!(t.g.players[p].hand.len(), 7, "player {p}"));
    }
}

// Rules: 701.9a, 400.3
// Given: three players; player 0 holds Windfall ("Each player discards their hand, then draws
// cards equal to the greatest number of cards a player discarded this way.") and one Bears;
// player 1 holds four Bears; player 2 holds none.
// When: player 0 casts Windfall.
// Expect: player 1 discarded the most, four; each player draws four.
#[test]
fn r701_9a_windfall_draws_the_greatest_number_a_player_discarded() {
    let mut t = Board::new(3).hand(0, &["Windfall", "Grizzly Bears"]).hand(1, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears", "Grizzly Bears"])
        .fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}{U}");
    t.cast(0, "Windfall", vec![], mana_pool("CCU")).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    let graveyards: Vec<usize> = t.g.players.iter().map(|p| p.graveyard.len()).collect();
    cite!(["701.9a"]; assert_eq!(graveyards, vec![2, 4, 0]));
    for p in 0..3 {
        cite!(["121.2"]; assert_eq!(t.g.players[p].hand.len(), 4, "player {p}"));
    }
}
