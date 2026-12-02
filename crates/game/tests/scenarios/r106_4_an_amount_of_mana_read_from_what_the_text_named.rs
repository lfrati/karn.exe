//! Review of mana in an amount read from what the text named before (Mana Drain's change):
//! the sacrificed creature or artifact of a cost, as it last existed (608.2h); a target the
//! text tapped; and the creature a trigger names. Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Priest of Yawgmoth", "Slobad, Iron Goblin", "Soldevi Adnate", "Illuminor Szeras", "Sacrifice", "Energy Tap", "Mana Echoes",
        "Icy Manipulator", "Hill Giant", "Vampire Nighthawk", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn colored(t: &T, p: usize, c: Color) -> u32 { t.g.players[p].pool.colors[c as usize] }

// Rules: 605.3a, 608.2h, 118.3
// Given: player 0's Priest of Yawgmoth ("{T}, Sacrifice an artifact: Add an amount of {B}
// equal to the sacrificed artifact's mana value."), Slobad, Iron Goblin (the same, {R}) and
// Illuminor Szeras ("{T}, Sacrifice another creature: Add an amount of {B} equal to the
// sacrificed creature's mana value."), each with Icy Manipulator ({4}) or Hill Giant ({3}{R})
// to sacrifice.
// When: player 0 activates each, sacrificing it.
// Expect: four mana of its color (Slobad's spendable only as it says, 106.6), and the
// sacrificed permanent is in the graveyard.
#[test]
fn r605_3a_mana_equal_to_the_sacrificed_permanents_mana_value() {
    for (source, fodder, color) in [("Priest of Yawgmoth", "Icy Manipulator", Color::Black), ("Slobad, Iron Goblin", "Icy Manipulator", Color::Red),
        ("Illuminor Szeras", "Hill Giant", Color::Black)] {
        let mut t = Board::new(2).battlefield(0, &[source, fodder]).fill(10).build();
        let (card, sacrificed) = (t.find_in_battlefield(source), t.find_in_battlefield(fodder));
        cite!(["605.3a"]; case: source; ok: t.g.act(0, Move::Activate { source: card, ability: 0, targets: vec![], paying: vec![vec![sacrificed]] }));
        let restricted = t.g.players[0].pool.restricted.len() as u32;
        let (free, kept) = if source == "Slobad, Iron Goblin" { (0, 4) } else { (4, 0) };
        cite!(["608.2h", "106.6"]; case: source; assert_eq!((colored(&t, 0, color), restricted), (free, kept)));
        t.expect().rules(["118.3"]).zone(0, Zone::Graveyard, &[fodder]).check();
    }
}

// Rules: 605.3a, 118.3
// Given: player 0's Soldevi Adnate ("{T}, Sacrifice a black or artifact creature: Add an
// amount of {B} equal to the sacrificed creature's mana value.") with Vampire Nighthawk
// ({1}{B}{B}) and Hill Giant.
// When: player 0 activates it sacrificing the Giant, then the Nighthawk.
// Expect: the Giant is refused (red, no artifact); the Nighthawk gives {B}{B}{B}.
#[test]
fn r605_3a_soldevi_adnate_sacrifices_only_a_black_or_artifact_creature() {
    let mut t = Board::new(2).battlefield(0, &["Soldevi Adnate", "Vampire Nighthawk", "Hill Giant"]).fill(10).build();
    let (adnate, nighthawk, giant) = (t.find_in_battlefield("Soldevi Adnate"), t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Hill Giant"));
    cite!(["118.3"]; refused("Hill Giant is not what that cost asks for or cannot pay it"): t.g.clone().act(0, Move::Activate { source: adnate, ability: 0, targets: vec![], paying: vec![vec![giant]] }));
    cite!(["605.3a"]; ok: t.g.act(0, Move::Activate { source: adnate, ability: 0, targets: vec![], paying: vec![vec![nighthawk]] }));
    cite!(["605.3a"]; assert_eq!(colored(&t, 0, Color::Black), 3));
}

// Rules: 601.2b, 608.2h
// Given: Sacrifice ("As an additional cost to cast this spell, sacrifice a creature. Add an
// amount of {B} equal to the sacrificed creature's mana value.") in player 0's hand, with
// Hill Giant.
// When: player 0 casts it paying {B} and sacrificing the Giant, and it resolves.
// Expect: {B}{B}{B}{B}.
#[test]
fn r608_2h_sacrifice_adds_the_sacrificed_creatures_mana_value() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant"]).hand(0, &["Sacrifice"]).fill(10).build();
    let (card, giant) = (t.find_in(0, Zone::Hand, "Sacrifice"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{B}");
    cite!(["601.2b"]; ok: t.g.act(0, paid("B", Move::WithCosts(vec![vec![giant]], Box::new(Move::Cast { card, targets: vec![] })))));
    t.pass_all();
    cite!(["608.2h"]; assert_eq!(colored(&t, 0, Color::Black), 4));
}

// Rules: 608.2c
// Given: Energy Tap ("Tap target untapped creature you control. If you do, add an amount of
// {C} equal to that creature's mana value.") in player 0's hand, with Hill Giant.
// When: player 0 casts it at the Giant, and it resolves.
// Expect: the Giant is tapped, and {C}{C}{C}{C} is added.
#[test]
fn r608_2c_energy_tap_adds_the_tapped_creatures_mana_value() {
    let mut t = Board::new(2).battlefield(0, &["Hill Giant"]).hand(0, &["Energy Tap"]).fill(10).build();
    t.mana(0, "{U}").cast(0, "Energy Tap", vec![Tgt::Card("Hill Giant")], mana_pool("U")).unwrap();
    t.pass_all();
    t.expect().rules(["608.2c"]).tapped("Hill Giant", true).check();
    cite!(["608.2c"]; assert_eq!(t.g.players[0].pool.colorless, 4));
}

// Rules: 603.2, 608.2h
// Given: player 0's Mana Echoes ("Whenever a creature enters, you may add an amount of {C}
// equal to the number of creatures you control that share a creature type with it.") and
// Grizzly Bears; Grizzly Bears in player 0's and in player 1's hands.
// When: player 0's Bears enter; player 1's Bears enter.
// Expect: {C}{C} (both Bears, itself included: its ruling); then {C} (player 1's isn't
// player 0's).
#[test]
fn r603_2_mana_echoes_counts_the_creatures_you_control_that_share_a_type_with_it() {
    for (caster, colorless) in [(0, 2), (1, 1)] {
        let mut t = Board::new(2).battlefield(0, &["Mana Echoes", "Grizzly Bears"]).hand(caster, &["Grizzly Bears"]).fill(10).build();
        t.to_no_combat(caster, Part::PrecombatMain);
        t.mana(caster, "{1}{G}").cast(caster, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
        t.pass_all();
        cite!(["603.2"]; case: format!("player {caster}'s Bears"); assert_eq!(t.g.stack.len(), 1));
        t.pass_all();
        if let Some((0, Asked::May)) = t.g.asked() { t.answer(0, game::state::Answer::Yes).unwrap(); }
        cite!(["608.2h"]; case: format!("player {caster}'s Bears"); assert_eq!(t.g.players[0].pool.colorless, colorless));
    }
}
