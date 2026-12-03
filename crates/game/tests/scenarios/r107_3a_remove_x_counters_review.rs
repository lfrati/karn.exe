//! Review of "remove X counters from this permanent" (0a20d5f) past the r107_3a check, with real
//! cards and their rulings, on the side that must not change: a storage land's mana ability adds X
//! mana of its two colors in the combination chosen and can't remove more counters than it has;
//! Talon of Pain's own damage doesn't charge it, another source's does; Mercadian Lift puts only a
//! creature card of mana value X, and only if its controller wants. Every card is read from its
//! Oracle text.
use crate::support::*;
use ir::mana::ManaSymbol;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Dreadship Reef", "Talon of Pain", "Mercadian Lift", "Lightning Bolt", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn with_counters(t: &mut T, name: &str, kind: &str, n: u32) -> ObjId {
    let o = t.find_in_battlefield(name);
    t.g.put_counters(o, kind, n);
    o
}
fn count(t: &T, o: ObjId, kind: &str) -> u32 { t.g.counters(o).get(kind).copied().unwrap_or(0) }

/// Dreadship Reef's third ability with this X, paying {1}, adding `adding`.
fn reef(x: u32, adding: Vec<ManaSymbol>, reef: ObjId) -> Move {
    Move::Adding(vec![adding], Box::new(Move::WithX(x, Box::new(paid("C", Move::Activate { source: reef, ability: 2, targets: vec![], paying: vec![] })))))
}

// Rules: 107.3a, 605.3a, 106.1b, 118.3
// Given: player 0's Dreadship Reef with three storage counters ("{1}, Remove X storage counters from
// this land: Add X mana in any combination of {U} and/or {B}.").
// When: player 0 activates it with X = 2, adding {U}{B}; on another board, with X = 4.
// Expect: one storage counter left, and {U}{B} in the pool, with no stack; X = 4 is refused and
// nothing is removed.
#[test]
fn r107_3a_a_storage_land_adds_x_mana_in_any_combination() {
    let board = || {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Dreadship Reef"]).build();
        let o = with_counters(&mut t, "Dreadship Reef", "storage", 3);
        t.g.players[0].pool = mana_pool("C");
        (t, o)
    };
    let (u, b) = (ManaSymbol::Color(Color::Blue), ManaSymbol::Color(Color::Black));
    let (mut t, o) = board();
    t.g.act(0, reef(2, vec![u.clone(), b.clone()], o)).unwrap();
    cite!(["107.3a"]; assert_eq!(count(&t, o, "storage"), 1));
    cite!(["605.3a"]; assert!(t.g.stack.is_empty()));
    cite!(["106.1b"]; assert_eq!(t.g.players[0].pool, mana_pool("UB")));
    let (mut t, o) = board();
    cite!(["118.3"]; refused("Dreadship Reef can't have 4 storage counters removed to pay this cost"): t.g.act(0, reef(4, vec![u.clone(), u.clone(), b.clone(), b.clone()], o)));
    cite!(["118.3"]; assert_eq!(count(&t, o, "storage"), 3));
}

// Rules: 603.2, 120.3
// Given: player 0's Talon of Pain with one charge counter ("Whenever a source you control other
// than this artifact deals damage to an opponent, put a charge counter on this artifact." and "{X},
// {T}, Remove X charge counters from this artifact: It deals X damage to any target.") and
// Lightning Bolt in hand.
// When: player 0 activates it with X = 1 at player 1, then Bolts player 1.
// Expect: the Talon's own damage doesn't charge it: none left at 19; the Bolt's does: one, at 16.
#[test]
fn r603_2_talon_of_pain_charges_only_from_other_sources() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Talon of Pain"]).hand(0, &["Lightning Bolt"]).build();
    let talon = with_counters(&mut t, "Talon of Pain", "charge", 1);
    t.g.players[0].pool = mana_pool("C");
    t.g.act(0, Move::WithX(1, Box::new(paid("C", Move::Activate { source: talon, ability: 1, targets: vec![vec![Target::Player(1)]], paying: vec![] })))).unwrap();
    t.resolve();
    cite!(["603.2"]; assert_eq!((t.g.players[1].life, count(&t, talon, "charge")), (19, 0)));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["603.2"]; assert_eq!((t.g.players[1].life, count(&t, talon, "charge")), (16, 1)));
}

// Rules: 107.3a, 608.2d
// Given: player 0's Mercadian Lift with two winch counters ("{T}, Remove X winch counters from this
// artifact: You may put a creature card with mana value X from your hand onto the battlefield."),
// Grizzly Bears (2) and Hill Giant (4) in hand.
// When: player 0 activates it with X = 2; on another board, they decline.
// Expect: only the Bears are offered, and enter; the ruling: declining is allowed, and both stay
// in hand.
#[test]
fn r107_3a_mercadian_lift_a_creature_card_of_mana_value_x_if_you_want() {
    for take in [true, false] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Mercadian Lift"]).hand(0, &["Grizzly Bears", "Hill Giant"]).build();
        let lift = with_counters(&mut t, "Mercadian Lift", "winch", 2);
        let bears = t.find_in(0, Zone::Hand, "Grizzly Bears");
        t.g.act(0, Move::WithX(2, Box::new(Move::Activate { source: lift, ability: 1, targets: vec![], paying: vec![] }))).unwrap();
        cite!(["107.3a"]; case: take; assert_eq!(count(&t, lift, "winch"), 0));
        for _ in 0..10 {
            match t.settle() {
                Boundary::Question(0, Asked::May) => { t.answer(0, if take { Answer::Yes } else { Answer::No }).unwrap(); }
                Boundary::Question(0, Asked::Objects { among, .. }) => {
                    cite!(["107.3a"]; case: take; assert_eq!(among, vec![bears]));
                    t.answer(0, Answer::Objects(if take { vec![bears] } else { vec![] })).unwrap();
                }
                Boundary::Question(0, Asked::OptionalObjects { among, .. }) => {
                    cite!(["107.3a"]; case: take; assert_eq!(among, vec![bears]));
                    t.answer(0, Answer::OptionalObjects(take.then(|| vec![bears]))).unwrap();
                }
                Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
                Boundary::Priority(_) => break,
                other => panic!("{other:?}"),
            }
        }
        let on = t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears");
        cite!(["608.2d"]; case: take; assert_eq!(on, take));
        cite!(["107.3a"]; case: take; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Hill Giant")));
    }
}
