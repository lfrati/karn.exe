//! "Each player can't draw more than one card each turn." (Spirit of the Labyrinth) and
//! "Each opponent can't draw more than one card each turn." (Narset, Parter of Veils): a draw
//! the rule forbids doesn't happen (101.2), and the cards a player drew this turn before the
//! rule applied count toward it (rulings).
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Spirit of the Labyrinth", "Narset, Parter of Veils", "Leovold, Emissary of Trest", "Ancestral Recall", "Alhammarret's Archive", "Indentured Djinn", "Consecrated Sphinx"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn recall(t: &mut T, at: usize) {
    t.mana(0, "{U}").cast(0, "Ancestral Recall", vec![Tgt::Player(at)], mana_pool("{U}")).unwrap();
    t.resolve();
}

// Rules: 101.2, 121.2
// Given: Spirit of the Labyrinth on player 0's battlefield; player 0 holds Ancestral Recall.
// When: player 0 casts it at themself, then each player draws a card.
// Expect: player 0 draws one card of the three and none after; player 1 draws their first.
#[test]
fn r101_2_spirit_of_the_labyrinth_stops_the_second_draw_of_each_player() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Spirit of the Labyrinth"])
        .hand(0, &["Ancestral Recall"]).build();
    let (mine, theirs) = (t.g.players[0].library.len(), t.g.players[1].library.len());
    recall(&mut t, 0);
    cite!(["101.2", "121.2"]; assert_eq!(mine - t.g.players[0].library.len(), 1));
    t.g.draw(0, 1);
    t.g.draw(1, 1);
    cite!(["101.2"]; assert_eq!(mine - t.g.players[0].library.len(), 1));
    cite!(["101.2"]; assert_eq!(theirs - t.g.players[1].library.len(), 1));
    t.g.draw(1, 1);
    cite!(["101.2"]; assert_eq!(theirs - t.g.players[1].library.len(), 1));
}

// Rules: 101.2
// Given: Narset, Parter of Veils on player 0's battlefield; player 0 holds Ancestral Recall.
// When: player 0 casts it at player 1, then player 0 draws three cards.
// Expect: player 1 draws one card of the three; player 0, Narset's controller, draws all three.
#[test]
fn r101_2_narset_limits_only_her_controllers_opponents() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Narset, Parter of Veils"])
        .hand(0, &["Ancestral Recall"]).build();
    let narset = t.find_in(0, Zone::Battlefield, "Narset, Parter of Veils");
    t.g.put_counters(narset, "loyalty", 5);
    let (mine, theirs) = (t.g.players[0].library.len(), t.g.players[1].library.len());
    recall(&mut t, 1);
    cite!(["101.2"]; assert_eq!(theirs - t.g.players[1].library.len(), 1));
    t.g.draw(0, 3);
    cite!(["101.2"]; assert_eq!(mine - t.g.players[0].library.len(), 3));
}

// Rules: 101.2, 614.1a
// Given: player 0 controls Alhammarret's Archive ("If you would draw a card except the
// first one you draw in each of your draw steps, draw two cards instead.").
// When: player 0 draws, casts Spirit of the Labyrinth, then would draw a card.
// Expect: the cards drawn before Spirit entered count, so player 0 can't draw, and the Archive
// can't replace a draw that can't happen (rulings).
#[test]
fn r101_2_a_draw_before_the_rule_applied_counts_and_no_replacement_applies() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Alhammarret's Archive"])
        .hand(0, &["Spirit of the Labyrinth"]).build();
    let mine = t.g.players[0].library.len();
    t.g.draw(0, 1);
    cite!(["614.1a"]; assert_eq!(mine - t.g.players[0].library.len(), 2));
    t.mana(0, "{1}{W}").cast(0, "Spirit of the Labyrinth", vec![], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    t.g.draw(0, 1);
    cite!(["101.2"]; assert_eq!(mine - t.g.players[0].library.len(), 2));
}

// Rules: 101.2, 608.2d
// Given: three players; Spirit of the Labyrinth on player 0's battlefield; player 1 has drawn
// a card this turn; player 0 holds Indentured Djinn ("When this creature enters, each other
// player may draw up to three cards.").
// When: player 0 casts it and its trigger resolves.
// Expect: player 1 may draw none and player 2 at most one; player 2 draws one.
#[test]
fn r608_2d_indentured_djinn_offers_only_the_draws_a_player_may_make() {
    use game::state::{Choice, Decision};
    let mut t = Board::new(3).fill(10).at(Part::PrecombatMain).battlefield(0, &["Spirit of the Labyrinth"])
        .hand(0, &["Indentured Djinn"]).build();
    t.g.draw(1, 1);
    t.mana(0, "{1}{U}{U}").cast(0, "Indentured Djinn", vec![], mana_pool("{1}{U}{U}")).unwrap();
    let number = |player, max| Some(Decision::Choose { player, choice: Choice::Number { min: 0, max } });
    assert!(matches!(t.settle(), Boundary::Question(1, _)));
    cite!(["101.2", "608.2d"]; assert_eq!(t.g.decision, number(1, 0)));
    t.answer(1, Answer::Value(game::binding::Value::Number(0))).unwrap();
    cite!(["101.2", "608.2d"]; assert_eq!(t.g.decision, number(2, 1)));
    t.answer(2, Answer::Value(game::binding::Value::Number(1))).unwrap();
    t.resolve();
    cite!(["101.2"]; assert_eq!((t.g.players[1].hand.len(), t.g.players[2].hand.len()), (1, 1)));
}

// Rules: 101.2, 608.2d
// Given: player 0 controls Consecrated Sphinx ("Whenever an opponent draws a card, you may
// draw two cards.") and Spirit of the Labyrinth, and has drawn no card this turn.
// When: player 0 casts Ancestral Recall at player 1, who draws one card of the three.
// Expect: player 0 can't choose to draw, though one card of the two could be drawn
// (Narset, Parter of Veils ruling).
#[test]
fn r608_2d_an_optional_draw_beyond_the_limit_cant_be_chosen() {
    use game::state::{Choice, Decision};
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Consecrated Sphinx", "Spirit of the Labyrinth"])
        .hand(0, &["Ancestral Recall"]).build();
    t.mana(0, "{U}").cast(0, "Ancestral Recall", vec![Tgt::Player(1)], mana_pool("{U}")).unwrap();
    assert!(matches!(t.settle(), Boundary::Question(0, _)));
    cite!(["101.2"]; assert_eq!(t.g.players[1].hand.len(), 1));
    cite!(["608.2d"]; assert_eq!(t.g.decision, Some(Decision::Choose { player: 0, choice: Choice::May { possible: false } })));
    cite!(["608.2d"]; refused("that option is impossible (608.2d)"): t.answer(0, Answer::Yes).map(|_| ()));
    t.answer(0, Answer::No).unwrap();
    t.resolve();
    cite!(["101.2"]; assert_eq!(t.g.players[0].hand.len(), 0));
}
