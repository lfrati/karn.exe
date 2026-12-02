//! "At the beginning of combat on your turn, if you control an artifact, this creature gets
//! +2/+1 until end of turn. If you control three or more artifacts, it also gains first strike
//! until end of turn." (Toolcraft Exemplar): "it" is the creature the text named in the
//! sentence before, whether or not that sentence's condition held (608.2c). Every card is read
//! from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Toolcraft Exemplar", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 608.2c, 603.4, 613.4c
// Given: player 0's Toolcraft Exemplar (1/1) with no, one, or three Ornithopters.
// When: player 0's turn reaches its beginning of combat step and the ability resolves.
// Expect: none: 1/1; one: 3/2 without first strike; three: 3/2 with first strike.
#[test]
fn r608_2c_toolcraft_exemplar_gets_bigger_and_with_three_artifacts_gains_first_strike() {
    for (artifacts, (power, toughness), first_strike) in [(0, (1, 1), false), (1, (3, 2), false), (3, (3, 2), true)] {
        let mut mine = vec!["Toolcraft Exemplar"];
        mine.extend(std::iter::repeat_n("Ornithopter", artifacts));
        let mut t = Board::new(2).battlefield(0, &mine).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let exemplar = t.find_in_battlefield("Toolcraft Exemplar");
        t.pass_all();
        for _ in 0..4 { if t.g.part == Part::BeginningOfCombat && t.g.stack.is_empty() { break; } t.pass_all(); }
        let case = format!("{artifacts} artifacts");
        cite!(["603.4", "608.2c"]; case: case.clone(); assert_eq!(t.g.part, Part::BeginningOfCombat));
        t.expect().rules(["613.4c"]).pt("Toolcraft Exemplar", power, toughness).check();
        cite!(["608.2c"]; case: case; assert_eq!(t.g.has(exemplar, "First Strike"), first_strike));
    }
}
