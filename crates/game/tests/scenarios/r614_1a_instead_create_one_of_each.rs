//! Academy Manufactor: "If you would create a Clue, Food, or Treasure token, instead create one
//! of each." Its rulings: one makes that many of each in place of those tokens; two make
//! three times that many of each, the second applying to all the first made (614.1a, 614.5).
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use ir::Part;

fn made(t: &T, name: &str) -> usize {
    t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == format!("{name} Token")).count()
}

fn strike(manufactors: usize) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain)
        .battlefield(0, &vec!["Academy Manufactor"; manufactors]).hand(0, &["Strike It Rich"]).build();
    t.mana(0, "{R}").cast(0, "Strike It Rich", vec![], mana_pool("{R}")).unwrap();
    t
}

#[test]
fn r614_1a_a_treasure_becomes_a_clue_a_food_and_a_treasure() {
    let mut t = strike(1);
    t.resolve();
    cite!(["614.1a"]; assert_eq!((made(&t, "Clue"), made(&t, "Food"), made(&t, "Treasure")), (1, 1, 1)));
}

#[test]
fn r614_5_two_make_three_of_each() {
    let mut t = strike(2);
    // each applies once; the second to the three the first makes
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::Replacement { among, .. }) => { t.answer(0, Answer::Replacement(among[0].clone())).unwrap(); }
            _ => break,
        }
    }
    t.resolve();
    cite!(["614.5"]; assert_eq!((made(&t, "Clue"), made(&t, "Food"), made(&t, "Treasure")), (3, 3, 3)));
}

#[test]
fn r614_1a_an_opponents_tokens_are_not_replaced() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain)
        .battlefield(1, &["Academy Manufactor"]).hand(0, &["Strike It Rich"]).build();
    t.mana(0, "{R}").cast(0, "Strike It Rich", vec![], mana_pool("{R}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!((made(&t, "Clue"), made(&t, "Food"), made(&t, "Treasure")), (0, 0, 1)));
}
