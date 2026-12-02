//! "Whenever you cast a spell with {X} in its mana cost, … X": X is the value of X of the spell
//! that was cast (107.3e), as it is on the stack, or as it last was there if it has left (Geometer's
//! Arthropod ruling). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Zaxara, the Exemplary", "Geometer's Arthropod", "Nev, the Practical Dean", "Blaze"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 controls these and casts Blaze ({X}{R}) at player 1 with this X.
fn blaze(controls: &[&str], x: u32) -> T {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, controls).hand(0, &["Blaze"]).build();
    let card = t.find_in(0, Zone::Hand, "Blaze");
    let units = format!("{}R", "C".repeat(x as usize));
    t.g.players[0].pool = mana_pool(&units);
    t.g.act(0, paid(&units, Move::WithX(x, Box::new(Move::Cast { card, targets: vec![vec![Target::Player(1)]] })))).unwrap();
    t
}

// Rules: 107.3e, 603.2
// Given: player 0 controls Zaxara, the Exemplary ("Whenever you cast a spell with {X} in its mana
// cost, create a 0/0 green Hydra creature token, then put X +1/+1 counters on it.").
// When: they cast Blaze with X = 3.
// Expect: a Hydra with three +1/+1 counters; Blaze deals 3 to player 1.
#[test]
fn r107_3e_zaxara_puts_the_spells_x_counters_on_the_hydra() {
    let mut t = blaze(&["Zaxara, the Exemplary"], 3);
    t.resolve();
    let hydra = t.find_in_battlefield("Hydra Token");
    cite!(["107.3e"]; assert_eq!(t.g.counters(hydra).get("+1/+1"), Some(&3)));
    t.expect().rules(["120.3"]).life(1, 17).check();
}

// Rules: 107.3e
// Given: player 0 controls Nev, the Practical Dean ("Whenever you cast your first spell with {X}
// in its mana cost each turn, put X +1/+1 counters on Nev.").
// When: they cast Blaze with X = 2.
// Expect: Nev gets two +1/+1 counters.
#[test]
fn r107_3e_nev_gets_the_spells_x_counters() {
    let mut t = blaze(&["Nev, the Practical Dean"], 2);
    t.resolve();
    let nev = t.find_in_battlefield("Nev, the Practical Dean");
    cite!(["107.3e"]; assert_eq!(t.g.counters(nev).get("+1/+1"), Some(&2)));
}

// Rules: 107.3e, 701.20
// Given: player 0 controls Geometer's Arthropod ("Whenever you cast a spell with {X} in its mana
// cost, look at the top X cards of your library. Put one of them into your hand and the rest on
// the bottom of your library in a random order.").
// When: they cast Blaze with X = 2.
// Expect: they choose among the top two cards of their library.
#[test]
fn r107_3e_geometers_arthropod_looks_at_the_top_x_cards() {
    let mut t = blaze(&["Geometer's Arthropod"], 2);
    let top = t.g.top_cards(0, 2);
    match t.settle() {
        Boundary::Question(0, Asked::Objects { among, .. }) => {
            let mut among = among.clone();
            among.sort();
            let mut top = top.clone();
            top.sort();
            cite!(["107.3e"]; assert_eq!(among, top));
        }
        other => panic!("expected player 0 to choose among the top cards: {other:?}"),
    }
}
