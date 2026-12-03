//! "Play with the top card of your library revealed.", "Your opponents play with their hands
//! revealed.": a player who plays with a hand or the top card of a library revealed lets
//! every player see it, for as long as the ability says so (701.18c, 401.5). Drawing several
//! cards reveals each before it is drawn. Every card is read from its Oracle text.
use crate::support::{Board, T, cite};
use game::observation::Kind;
use game::{Move, ObjId};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Goblin Spy", "Telepathy", "Revelation", "Wandering Eye", "Courser of Kruphix"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn top(t: &T, p: usize) -> ObjId { t.g.top_cards(p, 1)[0] }
fn second(t: &T, p: usize) -> ObjId { t.g.top_cards(p, 2)[1] }
fn hand(t: &T, p: usize) -> ObjId { t.g.players[p].hand[0] }

/// Goblin Spy, player 0's: "Play with the top card of your library revealed."
#[test]
fn r401_5_every_player_sees_the_top_card_of_the_spys_controllers_library() {
    let t = Board::new(2).battlefield(0, &["Goblin Spy"]).library(0, &["Forest", "Island"]).library(1, &["Plains", "Swamp"]).build();
    cite!(["401.5", "701.18c"]; assert!(t.g.sees(1, top(&t, 0)) && t.g.sees(0, top(&t, 0))));
    // only the top card, and only of its controller's library
    cite!(["401.5"]; assert!(!t.g.sees(1, second(&t, 0))));
    cite!(["401.5"]; assert!(!t.g.sees(0, top(&t, 1)) && !t.g.sees(1, top(&t, 1))));
}

#[test]
fn r401_5_without_the_spy_the_top_card_is_hidden() {
    let t = Board::new(2).battlefield(1, &["Grizzly Bears"]).library(0, &["Forest", "Island"]).build();
    cite!(["401.2"]; assert!(!t.g.sees(1, top(&t, 0)) && !t.g.sees(0, top(&t, 0))));
}

/// "While playing with the top card of your library revealed, if you draw multiple cards,
/// reveal each one before you draw it." (Courser of Kruphix's rulings)
#[test]
fn r401_5_drawing_two_cards_reveals_each_and_then_the_new_top_card() {
    let mut t = Board::new(2).battlefield(0, &["Goblin Spy"]).library(0, &["Forest", "Island", "Plains"]).build();
    t.g.take_observations(1);
    t.g.draw(0, 2);
    let shown: Vec<_> = t.g.take_observations(1).iter().filter(|d| d.kind == Kind::Revealed && d.by == 0)
        .flat_map(|d| d.cards.iter().map(|c| c.name.clone())).collect();
    cite!(["401.5"]; assert_eq!(shown, ["Forest", "Island"]));
    let plains = top(&t, 0);
    cite!(["401.5"]; assert_eq!(t.g.obj(plains).chars.name, "Plains"));
    cite!(["401.5"]; assert!(t.g.sees(1, plains)));
}

/// Courser of Kruphix, player 0's: "Play with the top card of your library revealed. You may
/// play lands from the top of your library." Once the land from the top is played, the next
/// card is revealed.
#[test]
fn r401_5_after_a_land_is_played_from_the_top_the_new_top_card_is_revealed() {
    let mut t = Board::new(2).battlefield(0, &["Courser of Kruphix"]).library(0, &["Forest", "Island"]).build();
    let forest = top(&t, 0);
    cite!(["305.1"]; ok: t.g.act(0, Move::PlayLand(forest)));
    let _ = t.settle();
    let island = top(&t, 0);
    cite!(["401.5"]; assert_eq!(t.g.obj(island).chars.name, "Island"));
    cite!(["401.5"]; assert!(t.g.sees(1, island)));
}

/// Telepathy, player 0's: "Your opponents play with their hands revealed."
#[test]
fn r701_18c_telepathy_reveals_its_opponents_hands_not_its_controllers() {
    let t = Board::new(3).battlefield(0, &["Telepathy"]).hand(0, &["Forest"]).hand(1, &["Island"]).hand(2, &["Plains"]).build();
    cite!(["701.18c", "402.3"]; assert!(t.g.sees(0, hand(&t, 1)) && t.g.sees(2, hand(&t, 1)) && t.g.sees(1, hand(&t, 2))));
    cite!(["402.3"]; assert!(!t.g.sees(1, hand(&t, 0)) && !t.g.sees(2, hand(&t, 0))));
}

/// Revelation and Wandering Eye: "Players play with their hands revealed."
#[test]
fn r701_18c_players_play_with_their_hands_revealed() {
    for card in ["Revelation", "Wandering Eye"] {
        let t = Board::new(2).battlefield(1, &[card]).hand(0, &["Forest"]).hand(1, &["Island"]).build();
        cite!(["701.18c"]; case: card; assert!(t.g.sees(1, hand(&t, 0)) && t.g.sees(0, hand(&t, 1))));
    }
}
