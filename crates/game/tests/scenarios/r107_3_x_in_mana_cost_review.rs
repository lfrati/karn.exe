//! Review of "{X} in its mana cost" (bb0e867) past the r107_3 checks: mana spendable only on
//! spells with or without {X} (106.6), whatever X is; "the first spell with {X} … each turn"; and
//! Gaddock Teeg's prohibition left off creature spells. Every card is read from its Oracle text.
use crate::support::*;
use game::state::Pool;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Troyan, Gutsy Explorer", "Titans' Nest", "Zimone, Infinite Analyst", "Gaddock Teeg", "Blaze", "Hill Giant", "Su-Chi", "Endless One", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const RESTRICTED: &str = "that mana can't be spent on that: its text restricts how it can be spent (106.6)";

/// `lots` of player 0's restricted mana and this ordinary mana, to pay with.
fn paying(t: &T, lots: usize, ordinary: &str) -> Pool {
    let mut pool = mana_pool(ordinary);
    pool.restricted = t.g.players[0].pool.restricted[..lots].to_vec();
    pool
}
fn cast(t: &mut T, name: &str, x: Option<u32>, targets: Vec<Vec<Target>>, with: Pool) -> Result<(), String> {
    let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    let cast = Move::Cast { card, targets };
    t.g.act(0, Move::Paying(with, Box::new(match x { Some(x) => Move::WithX(x, Box::new(cast)), None => cast })))
}

// Rules: 106.6, 107.3, 202.1
// Given: player 0 controls Troyan, Gutsy Explorer ("{T}: Add {G}{U}. Spend this mana only to cast
// spells with mana value 5 or greater or spells with {X} in their mana costs.") and holds Hill
// Giant ({3}{R}) and Blaze ({X}{R}).
// When: player 0 taps Troyan, then casts the Giant with its {G}{U}, {1} and {R}; then Blaze with
// X 2, its {G}{U} and {R}.
// Expect: the Giant is refused (mana value 4, no {X}); Blaze, mana value 3, is cast.
#[test]
fn r106_6_troyans_mana_pays_for_an_x_spell_whatever_its_mana_value() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Troyan, Gutsy Explorer"]).hand(0, &["Hill Giant", "Blaze"]).build();
    t.activate(0, "Troyan, Gutsy Explorer", 0, vec![], mana_pool("")).unwrap();
    t.mana(0, "{1}{R}");
    let with = paying(&t, 2, "CR");
    cite!(["106.6"]; refused(RESTRICTED): cast(&mut t, "Hill Giant", None, vec![], with));
    let with = paying(&t, 2, "R");
    cite!(["106.6", "107.3"]; ok: cast(&mut t, "Blaze", Some(2), vec![vec![Target::Player(1)]], with));
    t.resolve();
    cite!(["107.3"]; assert_eq!(t.g.players[1].life, 18));
}

// Rules: 106.6, 107.3, 105.2c
// Given: player 0 controls Titans' Nest ("Exile a card from your graveyard: Add {C}. Spend this
// mana only to cast a spell that's one or more colors without {X} in its mana cost.") with three
// Grizzly Bears in their graveyard, and holds Blaze, Su-Chi ({4}, colorless) and Hill Giant.
// When: player 0 makes {C} three times and spends one on each: Blaze with X 1, Su-Chi, the Giant.
// Expect: Blaze (an {X}) and Su-Chi (colorless) are refused; the Giant is cast.
#[test]
fn r106_6_titans_nest_mana_pays_for_a_colored_spell_without_x() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Titans' Nest"]).graveyard(0, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"])
        .hand(0, &["Blaze", "Su-Chi", "Hill Giant"]).build();
    let nest = t.find_in_battlefield("Titans' Nest");
    let cards = t.g.players[0].graveyard.clone();
    for card in cards {
        t.g.act(0, Move::Activate { source: nest, ability: 1, targets: vec![], paying: vec![vec![card]] }).unwrap();
    }
    assert_eq!(t.g.players[0].pool.restricted.len(), 3);
    t.mana(0, "{R}{3}");
    let with = paying(&t, 1, "R");
    cite!(["106.6", "107.3"]; refused(RESTRICTED): cast(&mut t, "Blaze", Some(1), vec![vec![Target::Player(1)]], with));
    let with = paying(&t, 1, "CCC");
    cite!(["106.6", "105.2c"]; refused(RESTRICTED): cast(&mut t, "Su-Chi", None, vec![], with));
    let with = paying(&t, 3, "R");
    cite!(["106.6"]; ok: cast(&mut t, "Hill Giant", None, vec![], with));
}

// Rules: 601.2f, 603.2, 107.3
// Given: player 0 controls Zimone, Infinite Analyst with two +1/+1 counters ("The first spell you
// cast with {X} in its mana cost each turn costs {1} less to cast for each +1/+1 counter on
// Zimone. / Whenever you cast your first spell with {X} in its mana cost each turn, put two
// +1/+1 counters on Zimone.") and holds two Blazes.
// When: player 0 casts Blaze with X 2 for {R}; then the other with X 2 for {R}, then {2}{R}.
// Expect: the first costs {2} less and Zimone gets two counters; the second costs {2}{R} and adds
// none: 4 counters.
#[test]
fn r601_2f_zimone_reduces_and_triggers_for_the_first_x_spell_only() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Zimone, Infinite Analyst"]).counters("Zimone, Infinite Analyst", "+1/+1", 2)
        .hand(0, &["Blaze", "Blaze"]).build();
    let zimone = t.find_in_battlefield("Zimone, Infinite Analyst");
    let counters = |t: &T| t.g.counters(zimone).get("+1/+1").copied().unwrap_or(0);
    t.mana(0, "{R}");
    cite!(["601.2f"]; ok: cast(&mut t, "Blaze", Some(2), vec![vec![Target::Player(1)]], mana_pool("R")));
    t.resolve();
    t.resolve();
    cite!(["603.2"]; assert_eq!(counters(&t), 4));
    let before = t.g.clone();
    t.mana(0, "{R}");
    cite!(["601.2f"]; refused("does not pay that cost"): cast(&mut t, "Blaze", Some(2), vec![vec![Target::Player(1)]], mana_pool("R")));
    t.g = before;
    t.mana(0, "{2}{R}");
    cite!(["601.2f"]; ok: cast(&mut t, "Blaze", Some(2), vec![vec![Target::Player(1)]], mana_pool("CCR")));
    t.resolve();
    cite!(["603.2"]; assert_eq!(counters(&t), 4));
    assert_eq!(t.g.players[1].life, 16);
}

// Rules: 107.3, 101.2
// Given: player 1 controls Gaddock Teeg ("Noncreature spells with {X} in their mana costs can't be
// cast."); player 0 holds Endless One ({X}, a creature).
// When: player 0 casts it with X 2.
// Expect: a creature spell isn't prohibited: it enters with two +1/+1 counters.
#[test]
fn r107_3_gaddock_teeg_lets_a_creature_spell_with_x_be_cast() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &["Gaddock Teeg"]).hand(0, &["Endless One"]).build();
    t.mana(0, "{2}");
    cite!(["107.3"]; ok: cast(&mut t, "Endless One", Some(2), vec![], mana_pool("CC")));
    t.resolve();
    t.expect().rules(["107.3"]).counters("Endless One", "+1/+1", 2).check();
}
