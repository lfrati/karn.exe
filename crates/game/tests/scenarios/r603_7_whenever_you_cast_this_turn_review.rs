//! "Whenever you cast … this turn" (83ab879) on its cards' rulings:
//! - Glimpse of Nature's delayed ability resolves before the creature spell that triggered it,
//!   and even if that spell is countered (its ruling).
//! - Rediscover the Way's chapter III ability triggers for each noncreature spell its
//!   controller casts that turn, after the Saga has been sacrificed (its ruling), and not for a
//!   creature spell.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Glimpse of Nature", "Rediscover the Way", "Llanowar Elves", "Counterspell", "Shock", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve the whole stack, choosing `creature` for a target and putting triggered abilities on
/// the stack in the order offered.
fn resolve_all(t: &mut T, creature: Option<ObjId>) {
    for _ in 0..60 {
        match t.g.asked() {
            Some((_, Asked::Priority)) if t.g.stack.is_empty() => return,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((p, Asked::Targets { .. })) => { t.g.act(p, Move::ChooseTargets(vec![vec![Target::Object(creature.expect("a target"))]])).unwrap(); }
            Some((p, Asked::Order(abilities))) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("never resolved");
}

// Rules: 603.3b, 405.5
// Given: player 0 has cast Glimpse of Nature ("Whenever you cast a creature spell this turn,
// draw a card.").
// When: player 0 casts Llanowar Elves and both players pass once.
// Expect: the delayed ability, put on the stack above the Elves, resolves first: player 0 has
// drawn while the Elves is still on the stack (its ruling).
#[test]
fn r405_5_glimpse_of_nature_draws_before_the_creature_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Glimpse of Nature", "Llanowar Elves"]).build();
    t.mana(0, "{G}").cast(0, "Glimpse of Nature", vec![], mana_pool("{G}")).unwrap();
    resolve_all(&mut t, None);
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{G}").cast(0, "Llanowar Elves", vec![], mana_pool("{G}")).unwrap();
    let elves = t.g.stack.iter().copied().find(|o| t.g.obj(*o).chars.name == "Llanowar Elves").expect("the Elves on the stack");
    cite!(["603.3b"]; assert_eq!(t.g.stack.len(), 2));
    t.pass_all();
    cite!(["405.5"]; assert_eq!((t.g.stack.clone(), t.g.players[0].hand.len()), (vec![elves], hand)));
}

// Rules: 603.2, 701.6a
// Given: player 0 has cast Glimpse of Nature.
// When: player 0 casts Llanowar Elves; with the delayed ability on the stack, player 1
// counters the Elves with Counterspell.
// Expect: player 0 still draws a card; the Elves is in the graveyard (its ruling).
#[test]
fn r603_2_glimpse_of_nature_draws_for_a_countered_creature_spell() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Glimpse of Nature", "Llanowar Elves"]).hand(1, &["Counterspell"]).build();
    t.mana(0, "{G}").cast(0, "Glimpse of Nature", vec![], mana_pool("{G}")).unwrap();
    resolve_all(&mut t, None);
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{G}").cast(0, "Llanowar Elves", vec![], mana_pool("{G}")).unwrap();
    let elves = t.g.stack.iter().copied().find(|o| t.g.obj(*o).chars.name == "Llanowar Elves").expect("the Elves on the stack");
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{U}{U}").cast(1, "Counterspell", vec![Tgt::Object(elves)], mana_pool("{U}{U}")).unwrap();
    resolve_all(&mut t, None);
    cite!(["603.2"]; assert_eq!(t.g.players[0].hand.len(), hand));
    cite!(["701.6a"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Llanowar Elves")));
}

// Rules: 714.2b, 714.4, 603.7b, 702.4b
// Given: player 0's Rediscover the Way ("III — Whenever you cast a noncreature spell this turn,
// target creature you control gains double strike until end of turn.") has two lore counters;
// player 0 controls Grizzly Bears.
// When: its third lore counter is put on it in player 0's precombat main phase and chapter III
// resolves; player 0 then casts Shock at player 1, and then Llanowar Elves.
// Expect: the Saga is sacrificed; Shock still triggers the ability and the Bears gains double
// strike (its ruling); the Elves triggers nothing.
#[test]
fn r603_7b_rediscover_the_way_triggers_after_the_saga_is_gone() {
    let mut t = Board::new(2).fill(5).active(1).at(Part::PrecombatMain).hand(0, &["Shock", "Llanowar Elves"])
        .battlefield(0, &["Rediscover the Way", "Grizzly Bears"]).counters("Rediscover the Way", "lore", 2).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.to_no_combat(0, Part::PrecombatMain);
    resolve_all(&mut t, Some(bears));
    cite!(["714.4"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Rediscover the Way")));
    cite!(["702.4b"]; assert!(!t.g.has(bears, "Double strike")));
    t.mana(0, "{R}").cast(0, "Shock", vec![player(1)], mana_pool("{R}")).unwrap();
    resolve_all(&mut t, Some(bears));
    cite!(["603.7b", "702.4b"]; assert!(t.g.has(bears, "Double strike")));
    cite!(["603.7b"]; assert_eq!(t.g.players[1].life, 18));
    t.mana(0, "{G}").cast(0, "Llanowar Elves", vec![], mana_pool("{G}")).unwrap();
    cite!(["603.7b"]; assert_eq!(t.g.stack.len(), 1));
}
