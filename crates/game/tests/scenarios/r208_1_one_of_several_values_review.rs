//! Review of "with mana value 4 or 5", "with power 4, 5, or 6" (57b9d4e) past the r208_1 checks:
//! the values listed bind to the one stat, under the rest of the description (an artifact card, a
//! creature spell), not as an alternative to it; and the bounds against the card's "7 or
//! greater" ability. Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Transit Mage", "Kozilek's Unsealing", "Sarkhan's Unsealing", "Su-Chi", "Solemn Simulacrum", "Hill Giant", "Spined Wurm",
        "Craw Wurm", "Pelakka Wurm", "Inspiration", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, among: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = among.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    v.sort();
    v
}
fn spawns(t: &T) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with("Eldrazi Spawn")).count() }

// Rules: 208.1, 202.3, 701.23a
// Given: player 0 holds Transit Mage ("you may search your library for an artifact card with mana
// value 4 or 5"); their library holds Su-Chi (artifact creature, 4), Solemn Simulacrum (artifact
// creature, 4), Hill Giant (creature, 4) and Spined Wurm (creature, 5).
// When: the Mage enters and player 0 searches.
// Expect: only the artifact cards are offered: the values bind to "mana value" under "artifact".
#[test]
fn r208_1_transit_mage_finds_only_an_artifact_card_whatever_the_value() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Transit Mage"]).library(0, &["Su-Chi", "Solemn Simulacrum", "Hill Giant", "Spined Wurm"]).build();
    t.mana(0, "{2}{U}").cast(0, "Transit Mage", vec![], mana_pool("CCU")).unwrap();
    let mut offered = None;
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(0, Asked::Search { among, .. }) => { offered = Some(among); break; }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            other => panic!("{other:?}"),
        }
    }
    let among = offered.expect("the search");
    cite!(["208.1", "202.3", "701.23a"]; assert_eq!(names(&t, &among), vec!["Solemn Simulacrum", "Su-Chi"]));
}

// Rules: 208.1, 202.3, 603.2
// Given: player 0 controls Kozilek's Unsealing ("Whenever you cast a creature spell with mana value
// 4, 5, or 6, create two 0/1 colorless Eldrazi Spawn creature tokens … / Whenever you cast a
// creature spell with mana value 7 or greater, draw three cards.").
// When: player 0 casts, each on its own board, Grizzly Bears (2), Inspiration (an instant, 4), Hill
// Giant (4), Craw Wurm (6) and Pelakka Wurm (7).
// Expect: two Spawn for the Giant and the Wurm of 6 only; three cards for the Wurm of 7 only.
#[test]
fn r208_1_kozileks_unsealing_reads_each_value_and_the_creature_spell() {
    for (card, mana, units, spawned, drawn) in [
        ("Grizzly Bears", "{1}{G}", "CG", 0, 0), ("Inspiration", "{3}{U}", "CCCU", 0, 2), ("Hill Giant", "{3}{R}", "CCCR", 2, 0),
        ("Craw Wurm", "{4}{G}{G}", "CCCCGG", 2, 0), ("Pelakka Wurm", "{4}{G}{G}{G}", "CCCCGGG", 0, 3)] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Kozilek's Unsealing"]).hand(0, &[card]).build();
        let hand = t.g.players[0].hand.len();
        let targets = if card == "Inspiration" { vec![player(0)] } else { vec![] };
        t.mana(0, mana).cast(0, card, targets, mana_pool(units)).unwrap();
        while !t.g.stack.is_empty() { t.pass_all(); }
        cite!(["208.1", "603.2"]; case: card; assert_eq!(spawns(&t), spawned));
        cite!(["208.1", "603.2"]; case: card; assert_eq!(t.g.players[0].hand.len(), hand - 1 + drawn));
    }
}

// Rules: 208.1, 603.2
// Given: player 0 controls Sarkhan's Unsealing ("Whenever you cast a creature spell with power 4, 5,
// or 6, this enchantment deals 4 damage to any target. / … with power 7 or greater, … deals 4
// damage to each opponent and each creature and planeswalker they control."); player 1 controls
// Grizzly Bears.
// When: player 0 casts, each on its own board, Hill Giant (3), Craw Wurm (6) and Pelakka Wurm (7),
// aiming the first ability at player 1.
// Expect: the Giant triggers nothing (20, the Bears live); the Wurm of 6 only the first (16, the
// Bears live); the Wurm of 7 only the second (16, the Bears die).
#[test]
fn r208_1_sarkhans_unsealing_reads_power_6_and_7_apart() {
    for (card, mana, units, asked, life, bears) in [
        ("Hill Giant", "{3}{R}", "CCCR", false, 20, true), ("Craw Wurm", "{4}{G}{G}", "CCCCGG", true, 16, true),
        ("Pelakka Wurm", "{4}{G}{G}{G}", "CCCCGGG", false, 16, false)] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Sarkhan's Unsealing"]).battlefield(1, &["Grizzly Bears"]).hand(0, &[card]).build();
        t.mana(0, mana).cast(0, card, vec![], mana_pool(units)).unwrap();
        let mut targeted = false;
        for _ in 0..10 {
            match t.settle() {
                Boundary::Question(0, Asked::Targets { .. }) => { targeted = true; t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
                Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
                Boundary::Priority(_) => break,
                other => panic!("{card}: {other:?}"),
            }
        }
        cite!(["208.1", "603.2"]; case: card; assert_eq!(targeted, asked));
        cite!(["208.1", "603.2"]; case: card; assert_eq!(t.g.players[1].life, life));
        cite!(["208.1", "603.2"]; case: card; assert_eq!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears"), bears));
        assert_eq!(t.g.players[0].life, if card == "Pelakka Wurm" { 27 } else { 20 }, "{card}: player 0 is dealt nothing");
    }
}
