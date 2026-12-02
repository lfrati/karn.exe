//! Review of "X chosen as it is paid" (134b712) past the r107_3f checks: X = 0 is a payment made
//! (Rise of the Hobgoblins makes none, Isareth returns a card of mana value 0); declining after
//! choosing X does nothing and spends nothing; a pool that can't pay the X chosen is refused with
//! the game unchanged; Flameblast Dragon's {X}{R} deals X to the target chosen before X. Every card
//! is read from its Oracle text.
use crate::support::*;
use game::binding::Value;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Rise of the Hobgoblins", "Wildborn Preserver", "Isareth the Awakener", "Flameblast Dragon", "Grizzly Bears", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn goblins(t: &T) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.contains("Goblin Soldier")).count() }
fn choose_x(t: &mut T, x: u32) {
    let Some((0, Asked::Number { min: 0, .. })) = t.g.asked() else { panic!("X is asked: {:?}", t.g.asked()) };
    t.g.act(0, Move::Choose(Answer::Value(Value::Number(x)))).unwrap();
}
fn pay(units: &str) -> Move { Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool(units)), tapped: vec![] }) }
/// Player 0 casts Rise of the Hobgoblins ("When this enchantment enters, you may pay {X}. If you
/// do, create X 1/1 red and white Goblin Soldier creature tokens.") with `extra` left in the pool,
/// and its trigger asks X.
fn hobgoblins(extra: &str) -> T {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Rise of the Hobgoblins"]).build();
    t.mana(0, &format!("{{R}}{{W}}{extra}"));
    t.cast(0, "Rise of the Hobgoblins", vec![], mana_pool("RW")).unwrap();
    assert!(matches!(t.settle(), Boundary::Question(0, _)));
    t
}

// Rules: 107.3f, 118.12
// Given: player 0 has {C}{C} left after casting Rise of the Hobgoblins.
// When: its trigger resolves; player 0 chooses X = 0 and pays {0}.
// Expect: no Goblin; the {C}{C} stays in the pool.
#[test]
fn r107_3f_x_zero_paid_makes_nothing_and_spends_nothing() {
    let mut t = hobgoblins("{C}{C}");
    choose_x(&mut t, 0);
    if let Some((0, Asked::Pay { .. })) = t.g.asked() { t.g.act(0, pay("")).unwrap(); }
    t.resolve();
    cite!(["107.3f"]; assert_eq!(goblins(&t), 0));
    cite!(["118.12"]; assert_eq!(t.g.players[0].pool.total(), 2));
}

// Rules: 118.12
// Given: player 0 has {C}{C} left after casting Rise of the Hobgoblins.
// When: player 0 chooses X = 2, then declines to pay.
// Expect: no Goblin; the {C}{C} stays in the pool.
#[test]
fn r118_12_declining_after_choosing_x_does_nothing() {
    let mut t = hobgoblins("{C}{C}");
    choose_x(&mut t, 2);
    let Some((0, Asked::Pay { .. })) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    cite!(["118.12"]; assert_eq!((goblins(&t), t.g.players[0].pool.total()), (0, 2)));
}

// Rules: 118.3a, 118.12
// Given: player 0 has {C}{C} left after casting Rise of the Hobgoblins.
// When: player 0 chooses X = 3 and offers the {C}{C}.
// Expect: refused, the game unchanged and the payment still asked; declining then makes nothing.
#[test]
fn r118_3a_a_pool_that_cant_pay_the_x_chosen_is_refused() {
    let mut t = hobgoblins("{C}{C}");
    choose_x(&mut t, 3);
    let before = format!("{:?}", t.g);
    cite!(["118.3a"]; refused("does not pay that cost"): t.g.act(0, pay("CC")));
    cite!(["118.3a"]; assert_eq!(format!("{:?}", t.g), before));
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    cite!(["118.12"]; assert_eq!((goblins(&t), t.g.players[0].pool.total()), (0, 2)));
}

// Rules: 118.12, 603.12
// Given: player 0 controls Wildborn Preserver ("Whenever another non-Human creature you control
// enters, you may pay {X}. When you do, put X +1/+1 counters on this creature.").
// When: Grizzly Bears enters; player 0 chooses X = 2 and declines.
// Expect: no reflexive ability: the Preserver has no counter; the Bears have none either.
#[test]
fn r603_12_wildborn_preserver_declined_has_no_reflexive_ability() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Grizzly Bears"]).battlefield(0, &["Wildborn Preserver"]).build();
    t.mana(0, "{1}{G}{C}{C}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    assert!(matches!(t.settle(), Boundary::Question(0, _)));
    choose_x(&mut t, 2);
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    let (preserver, bears) = (t.find_in_battlefield("Wildborn Preserver"), t.find_in_battlefield("Grizzly Bears"));
    cite!(["603.12"]; assert!(t.g.counters(Target::Object(preserver)).is_empty() && t.g.counters(Target::Object(bears)).is_empty()));
    assert_eq!(t.g.players[0].pool.total(), 2);
}

/// Player 0's `attacker` attacks player 1 unblocked; `on_ask` answers each question of its trigger.
fn attack(t: &mut T, attacker: ObjId, on_ask: &mut dyn FnMut(&mut T, Asked)) {
    for _ in 0..300 {
        if t.g.part == Part::PostcombatMain && t.g.stack.is_empty() { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![(attacker, Target::Player(1))])).unwrap(); }
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                Some((0, asked)) => on_ask(t, asked),
                other => panic!("unexpected {other:?}"),
            },
        }
    }
}

// Rules: 107.3f, 603.12
// Given: player 0 controls Isareth the Awakener and has Ornithopter (mana value 0) and Grizzly
// Bears in the graveyard.
// When: Isareth attacks; player 0 chooses X = 0 and pays {0}; the reflexive ability targets the
// Ornithopter.
// Expect: the Bears are no legal target; the Ornithopter returns with a corpse counter; the Bears
// stay in the graveyard.
#[test]
fn r603_12_isareth_at_x_zero_returns_a_card_of_mana_value_zero() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Isareth the Awakener"]).graveyard(0, &["Ornithopter", "Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (isareth, thopter, bears) = (t.find_in_battlefield("Isareth the Awakener"), t.find_in(0, Zone::Graveyard, "Ornithopter"), t.find_in(0, Zone::Graveyard, "Grizzly Bears"));
    t.pass_all();
    let mut targeted = false;
    attack(&mut t, isareth, &mut |t, asked| match asked {
        Asked::Number { .. } => { t.g.act(0, Move::Choose(Answer::Value(Value::Number(0)))).unwrap(); }
        Asked::Pay { .. } => { t.g.act(0, pay("")).unwrap(); }
        Asked::Targets { .. } => {
            let before = t.g.clone();
            cite!(["115.1"]; refused("Grizzly Bears"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])));
            t.g = before;
            t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(thopter)]])).unwrap();
            targeted = true;
        }
        other => panic!("{other:?}"),
    });
    cite!(["603.12"]; assert!(targeted));
    t.expect().rules(["107.3f", "603.12"]).counters("Ornithopter", "corpse", 1).zone(0, Zone::Graveyard, &["Grizzly Bears"]).life(1, 17).check();
}

// Rules: 107.3f, 118.12
// Given: player 0 controls Flameblast Dragon ("Whenever this creature attacks, you may pay {X}{R}.
// If you do, it deals X damage to any target.") and Grizzly Bears; player 1 controls Grizzly Bears.
// When: the Dragon attacks, its trigger targets player 1; player 0 chooses X = 3 and pays {3}{R}.
// Expect: 3 to player 1 and 5 combat damage: player 1 at 12; both Bears untouched.
#[test]
fn r107_3f_flameblast_dragon_pays_x_and_red() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Flameblast Dragon", "Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let dragon = t.find_in_battlefield("Flameblast Dragon");
    t.pass_all();
    let mut cost = None;
    attack(&mut t, dragon, &mut |t, asked| match asked {
        Asked::Targets { .. } => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
        Asked::Number { .. } => { t.g.act(0, Move::Choose(Answer::Value(Value::Number(3)))).unwrap(); }
        Asked::Pay { cost: c, .. } => { cost = Some(c.0.clone()); t.g.players[0].pool = mana_pool("CCCR"); t.g.act(0, pay("CCCR")).unwrap(); }
        other => panic!("{other:?}"),
    });
    let mut cost = cost.expect("the payment is asked");
    cost.sort_by_key(|s| format!("{s:?}"));
    cite!(["107.3f"]; assert_eq!(cost, vec![ir::mana::ManaSymbol::Color(ir::Color::Red), ir::mana::ManaSymbol::Generic(3)]));
    cite!(["107.3f", "118.12"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 12)));
    assert!(t.g.battlefield.iter().all(|o| t.g.obj(*o).damage == 0), "nothing on the battlefield is damaged");
}
