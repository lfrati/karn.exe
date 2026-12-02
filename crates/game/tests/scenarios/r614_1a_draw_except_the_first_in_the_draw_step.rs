//! Alhammarret's Archive: "If you would draw a card except the first one you draw in each of
//! your draw steps, draw two cards instead." The first draw of each of its controller's draw
//! steps is not replaced; every other draw is (614.1a, 504.1, 121.2).
use crate::support::{Board, T, Tgt, cite, mana_pool};
use ir::Part;

fn archive() -> T {
    Board::new(2).fill(30).at(Part::PrecombatMain).battlefield(0, &["Alhammarret's Archive"])
        .hand(0, &["Ancestral Recall"]).build()
}

fn recall(t: &mut T) {
    t.mana(0, "{U}").cast(0, "Ancestral Recall", vec![Tgt::Player(0)], mana_pool("{U}")).unwrap();
    t.resolve();
}

#[test]
fn r614_1a_draws_outside_the_draw_step_are_doubled() {
    let mut t = archive();
    recall(&mut t);
    cite!(["614.1a"]; assert_eq!(t.g.players[0].hand.len(), 6));
}

#[test]
fn r504_1_the_first_draw_of_the_draw_step_is_not_replaced_but_later_ones_are() {
    let mut t = archive();
    let library = t.g.players[0].library.len();
    t.to_no_combat(0, Part::Draw);
    // the turn's draw: one card
    cite!(["504.1", "614.1a"]; assert_eq!(library - t.g.players[0].library.len(), 1));
    recall(&mut t);
    // three more draws in the same draw step, each replaced by two
    cite!(["614.1a"]; assert_eq!(library - t.g.players[0].library.len(), 7));
}

#[test]
fn r614_1a_an_opponents_draws_are_not_replaced() {
    let mut t = archive();
    t.mana(0, "{U}").cast(0, "Ancestral Recall", vec![Tgt::Player(1)], mana_pool("{U}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(t.g.players[1].hand.len(), 3));
}
