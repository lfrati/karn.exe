//! "You may pay {X}. If you do, …": an X nothing defines is chosen by the controller as the
//! ability resolves, as it is paid (107.3f, 118.12); it is X for the rest of the ability and
//! for a reflexive ability it creates (603.12).
use crate::support;
use support::*;
use game::binding::Value;

/// Answers the X asked for, then pays it from the pool with `units`.
fn pay_x(t: &mut T, x: u32, units: &str) {
    let Some((0, Asked::Number { min: 0, .. })) = t.g.asked() else { panic!("X is asked: {:?}", t.g.asked()) };
    t.g.act(0, Move::Choose(Answer::Value(Value::Number(x)))).unwrap();
    let Some((0, Asked::Pay { cost, .. })) = t.g.asked() else { panic!("the payment is asked: {:?}", t.g.asked()) };
    assert_eq!(cost.0, vec![ir::mana::ManaSymbol::Generic(x)]);
    t.g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool(units)), tapped: vec![] })).unwrap();
}

// Rules: 107.3f, 118.12
// Given: player 0 holds Rise of the Hobgoblins ("When this enchantment enters, you may pay
// {X}. If you do, create X 1/1 red and white Goblin Soldier creature tokens.").
// When: it enters; player 0 chooses X = 3 and pays {3}.
// Expect: three Goblin Soldiers; the pool is spent.
#[test]
fn r107_3f_rise_of_the_hobgoblins_creates_as_many_goblins_as_the_x_paid() {
    let mut t = Board::new(2).hand(0, &["Rise of the Hobgoblins"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{R}{W}{C}{C}{C}");
    t.cast(0, "Rise of the Hobgoblins", vec![], mana_pool("RW")).unwrap();
    asked(&mut t);
    pay_x(&mut t, 3, "CCC");
    let goblins = t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.contains("Goblin Soldier")).count();
    cite!(["107.3f", "118.12"]; assert_eq!(goblins, 3));
    cite!(["118.3a"]; assert_eq!(t.g.players[0].pool.total(), 0));
}

// Rules: 107.3f, 603.12
// Given: player 0 controls Wildborn Preserver ("Whenever another non-Human creature you
// control enters, you may pay {X}. When you do, put X +1/+1 counters on this creature.").
// When: Grizzly Bears enters; player 0 chooses X = 2 and pays {2}; the reflexive ability
// resolves.
// Expect: the Preserver has two +1/+1 counters.
#[test]
fn r107_3f_wildborn_preserver_reflexive_ability_reads_the_x_paid() {
    let mut t = Board::new(2).hand(0, &["Grizzly Bears"]).battlefield(0, &["Wildborn Preserver"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{C}{G}{C}{C}");
    t.cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    asked(&mut t);
    pay_x(&mut t, 2, "CC");
    t.resolve();
    t.expect().rules(["107.3f", "603.12"]).counters("Wildborn Preserver", "+1/+1", 2).check();
}

// Rules: 107.3f, 603.12, 115.1
// Given: player 0 controls Isareth the Awakener ("Whenever Isareth attacks, you may pay {X}.
// When you do, return target creature card with mana value X from your graveyard to the
// battlefield with a corpse counter on it. …") and has Grizzly Bears (mana value 2) and Hill
// Giant (4) in their graveyard.
// When: Isareth attacks; player 0 chooses X = 2 and pays {2}; the reflexive ability is put
// on the stack.
// Expect: Hill Giant is no legal target, Grizzly Bears is; the Bears return with a corpse
// counter.
#[test]
fn r107_3f_isareth_reflexive_target_is_described_by_the_x_paid() {
    let mut t = Board::new(2).battlefield(0, &["Isareth the Awakener"]).graveyard(0, &["Grizzly Bears", "Hill Giant"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (isareth, bears, giant) = (t.find_in_battlefield("Isareth the Awakener"), t.find_in(0, Zone::Graveyard, "Grizzly Bears"), t.find_in(0, Zone::Graveyard, "Hill Giant"));
    let mut asked_targets = false;
    for _ in 0..200 {
        if t.g.part == Part::PostcombatMain && t.g.stack.is_empty() { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.mana(0, "{C}{C}"); t.g.act(player, Move::Attack(vec![(isareth, Target::Player(1))])).unwrap(); }
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((0, Asked::Number { .. })) => pay_x(&mut t, 2, "CC"),
                Some((0, Asked::Targets { .. })) => {
                    let before = t.g.clone();
                    cite!(["115.1"]; refused("Hill Giant: its mana value is 4, and the target says mana value 2"): t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(giant)]])));
                    t.g = before;
                    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
                    asked_targets = true;
                }
                Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                other => panic!("unexpected {other:?}"),
            },
        }
    }
    assert!(asked_targets, "the reflexive ability's target is asked");
    t.expect().rules(["107.3f", "603.12"]).counters("Grizzly Bears", "corpse", 1).zone(0, Zone::Graveyard, &["Hill Giant"]).check();
}

// Rules: 107.3f, 601.2c
// Given: Relentless Dead ("When this creature dies, you may pay {X}. If you do, return
// another target Zombie creature card with mana value X from your graveyard to the
// battlefield.").
// Expect: refused: the target is chosen as the ability is put on the stack, before the X it
// is described by is chosen as it is paid.
#[test]
fn r107_3f_relentless_dead_whose_target_reads_the_x_paid_is_refused() {
    cite!(["601.2c"]; refused("amount: X"): game::play::check(&oracle_read("Relentless Dead")).map_err(|e| e.0));
}

/// Passes priority until a player is asked something other than priority.
fn asked(t: &mut T) {
    let boundary = t.settle();
    assert!(matches!(boundary, Boundary::Question(0, _)), "a question: {boundary:?}");
}
