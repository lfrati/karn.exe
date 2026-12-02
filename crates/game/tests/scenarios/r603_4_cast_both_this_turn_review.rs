//! Review of "if you've cast both a creature spell and a noncreature spell this turn" (fdd5ad7)
//! past the r603_4 checks: a countered spell still counts (Fae Offering's ruling), two creature
//! spells are not both, the spells are the controller's own, and Eshki Dragonclaw checks as its
//! step begins (its ruling) and puts its counters on itself only. Every card is read from its
//! Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Fae Offering", "Eshki Dragonclaw", "Grizzly Bears", "Ornithopter", "Shock", "Cancel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The Clue, Food and Treasure tokens player `p` controls.
fn tokens(t: &T, p: usize) -> usize {
    t.g.battlefield.iter().filter(|o| t.g.controller(**o) == p && ["Clue", "Food", "Treasure"].iter().any(|n| t.g.obj(**o).chars.name.starts_with(n))).count()
}
fn bears(t: &mut T, p: usize) { t.mana(p, "{1}{G}").cast(p, "Grizzly Bears", vec![], mana_pool("CG")).unwrap(); }
fn shock(t: &mut T, p: usize) { t.mana(p, "{R}").cast(p, "Shock", vec![player(1 - p)], mana_pool("R")).unwrap(); }

// Rules: 603.4, 701.6a
// Given: player 0 controls Fae Offering ("At the beginning of each end step, if you've cast both a
// creature spell and a noncreature spell this turn, create a Clue token, a Food token, and a
// Treasure token.") and holds Grizzly Bears and Shock; player 1 holds Cancel.
// When: player 0 casts the Bears, which player 1 counters, then Shocks player 1; the turn reaches
// its end step.
// Expect: the countered spell was still cast (its ruling): player 0 gets the three tokens, player 1
// none.
#[test]
fn r603_4_fae_offering_counts_a_countered_spell() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Fae Offering"]).hand(0, &["Grizzly Bears", "Shock"]).hand(1, &["Cancel"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    bears(&mut t, 0);
    let spell = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    let cancel = t.find_in(1, Zone::Hand, "Cancel");
    t.mana(1, "{1}{U}{U}");
    t.g.act(1, paid("CUU", Move::Cast { card: cancel, targets: vec![vec![Target::Object(spell)]] })).unwrap();
    t.resolve();
    t.expect().rules(["701.6a"]).contains(0, Zone::Graveyard, "Grizzly Bears").check();
    shock(&mut t, 0);
    t.resolve();
    t.to_no_combat(0, Part::End);
    cite!(["603.4"]; assert_eq!((tokens(&t, 0), tokens(&t, 1)), (3, 0)));
}

// Rules: 603.4
// Given: player 0 controls Fae Offering and holds Grizzly Bears and Ornithopter (an artifact
// creature).
// When: player 0 casts both; the turn reaches its end step.
// Expect: two creature spells are not a creature and a noncreature spell: no tokens.
#[test]
fn r603_4_fae_offering_wants_a_noncreature_spell_besides_a_creature_spell() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Fae Offering"]).hand(0, &["Grizzly Bears", "Ornithopter"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    bears(&mut t, 0);
    t.resolve();
    t.cast(0, "Ornithopter", vec![], mana_pool("")).unwrap();
    t.resolve();
    assert_eq!(t.g.battlefield.len(), 3);
    t.to_no_combat(0, Part::End);
    cite!(["603.4"]; assert_eq!(tokens(&t, 0), 0));
}

// Rules: 603.4, 109.5
// Given: player 0 controls Fae Offering; player 1 holds Grizzly Bears and Shock.
// When: on player 1's turn, player 1 casts both, Shocking player 0; the turn reaches its end step.
// Expect: "you" is Fae Offering's controller: nobody gets tokens; player 0 is at 18.
#[test]
fn r603_4_fae_offering_counts_only_its_controllers_spells() {
    let mut t = Board::new(2).fill(10).active(1).battlefield(0, &["Fae Offering"]).hand(1, &["Grizzly Bears", "Shock"]).build();
    t.to_no_combat(1, Part::PrecombatMain);
    bears(&mut t, 1);
    t.resolve();
    shock(&mut t, 1);
    t.resolve();
    t.to_no_combat(1, Part::End);
    cite!(["603.4", "109.5"]; assert_eq!((tokens(&t, 0), tokens(&t, 1)), (0, 0)));
    assert_eq!(t.g.players[0].life, 18);
}

/// Player 0 controls Eshki Dragonclaw ("At the beginning of combat on your turn, if you've cast both
/// a creature spell and a noncreature spell this turn, draw a card and put two +1/+1 counters on
/// Eshki Dragonclaw."), casts Grizzly Bears in the main phase, and Shocks player 1 in the main
/// phase or, with `late`, in the beginning of combat step; returns the cards drawn.
fn eshki(late: bool) -> (T, usize) {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Eshki Dragonclaw"]).hand(0, &["Grizzly Bears", "Shock"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    bears(&mut t, 0);
    t.resolve();
    if !late { shock(&mut t, 0); t.resolve(); }
    let hand = t.g.players[0].hand.len();
    while t.g.part != Part::BeginningOfCombat {
        let Some((p, Asked::Priority)) = t.asked() else { panic!("{:?}", t.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    if late {
        assert!(t.g.stack.is_empty(), "nothing triggered");
        shock(&mut t, 0);
    }
    t.resolve();
    let drawn = t.g.players[0].hand.len() + usize::from(late) - hand;
    (t, drawn)
}

// Rules: 603.4, 122.1a
// Given: as above, both spells cast in the main phase.
// When: combat begins.
// Expect: player 0 draws a card and Eshki gets two +1/+1 counters (6/6); the Bears get none.
#[test]
fn r603_4_eshki_draws_and_grows_itself_only() {
    let (t, drawn) = eshki(false);
    cite!(["603.4"]; assert_eq!(drawn, 1));
    t.expect().rules(["603.4", "122.1a"]).pt("Eshki Dragonclaw", 6, 6).pt("Grizzly Bears", 2, 2).life(1, 18).check();
    assert!(t.g.counters(Target::Object(t.find_in_battlefield("Grizzly Bears"))).is_empty());
}

// Rules: 603.4
// Given: as above, the Shock cast in the beginning of combat step.
// When: the step goes on.
// Expect: too late (its ruling): no card drawn, Eshki stays 4/4; player 1 is at 18.
#[test]
fn r603_4_eshki_checks_as_combat_begins() {
    let (t, drawn) = eshki(true);
    cite!(["603.4"]; assert_eq!(drawn, 0));
    t.expect().rules(["603.4"]).pt("Eshki Dragonclaw", 4, 4).life(1, 18).check();
}
