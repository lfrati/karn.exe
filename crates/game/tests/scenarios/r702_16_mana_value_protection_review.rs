//! Review of protection from a mana value (19410b6) once the spell is on the stack: a spell with
//! {X} has the mana value its X gives it there too (202.3e), so damage it deals as it resolves
//! is prevented by protection from that mana value (702.16e). Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Mistmeadow Skulk", "Earthquake"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 702.16e, 202.3e
// Given: player 1's Mistmeadow Skulk (1/1, "protection from mana value 3 or greater").
// When: player 0 casts Earthquake ({X}{R}: "deals X damage to each creature without flying and
// each player") with X = 2, or X = 1.
// Expect: with X = 2 the spell's mana value is 3 and the damage to the Skulk is prevented; the
// players are dealt 2. With X = 1, mana value 2: the Skulk dies.
#[test]
fn r702_16e_a_resolving_spell_has_the_mana_value_its_x_gives_it() {
    for x in [2u32, 1] {
        let mut t = Board::new(2).fill(10).hand(0, &["Earthquake"]).battlefield(1, &["Mistmeadow Skulk"]).build();
        let (quake, skulk) = (t.find_in(0, Zone::Hand, "Earthquake"), t.find_in_battlefield("Mistmeadow Skulk"));
        let pool = format!("{}R", "C".repeat(x as usize));
        t.mana(0, &format!("{{{x}}}{{R}}"));
        t.g.act(0, paid(&pool, Move::WithX(x, Box::new(Move::Cast { card: quake, targets: vec![] })))).unwrap();
        t.resolve();
        let case = format!("x {x}");
        cite!(["702.16e", "202.3e"]; case: case.clone(); assert_eq!(t.g.obj(skulk).zone == Zone::Battlefield, x == 2));
        assert_eq!(t.g.players[0].life, 20 - x as i32, "{case}");
    }
}
