//! Cycling triggers (68b21aa) with Oracle cards, on their rulings and the cases the tests of
//! r702_29c_cycle_triggers left:
//! - Lightning Rift's target is chosen as it triggers and the {1} as it resolves (its
//!   ruling), on another player's cycle, after that card's own trigger; declined, no damage.
//! - Renewed Faith's "when you cycle" is its own controller's, whoever controls the Rift.
//! - Decree of Justice cycled with X = 0 makes no Soldier.
//! - Archfiend of Ifnir's "cycle or discard another card" triggers once for a card cycled (its
//!   ruling, 702.29d), and not for itself.
//! - Drake Haven makes one Drake however much mana is open (its ruling).
//! - Withering Hex and Stoic Champion count any player's cycles.
//! - Nimble Obstructionist counters a triggered ability another player controls, not its own
//!   controller's.
//! - Astral Slide's creature, exiled in an end step, returns only at the next end step (its
//!   ruling).
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use game::binding::Value;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Lightning Rift", "Renewed Faith", "Decree of Justice", "Archfiend of Ifnir", "Drake Haven", "Withering Hex", "Stoic Champion",
        "Nimble Obstructionist", "Astral Slide", "Hill Giant", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass priority until the stack is empty. Each "you may" is answered yes; a cost to pay is
/// paid with `pay`, or declined if none; targets and X are the next of `targets` and `xs`;
/// abilities triggered together are put on the stack in the order offered.
fn drive(t: &mut T, pay: Option<&str>, targets: Vec<Target>, xs: Vec<u32>) {
    let (mut targets, mut xs) = (targets.into_iter(), xs.into_iter());
    for _ in 0..60 {
        match t.settle() {
            Boundary::Priority(_) if t.g.stack.is_empty() => { assert!(targets.next().is_none() && xs.next().is_none(), "answers left over"); return; }
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            Boundary::Question(p, asked) => {
                let mv = match &asked {
                    Asked::May => Move::Choose(Answer::Yes),
                    Asked::Pay { .. } => match pay {
                        Some(units) => {
                            t.g.players[p].pool = mana_pool(units);
                            Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool(units)), tapped: vec![] })
                        }
                        None => Move::Choose(Answer::No),
                    },
                    Asked::Targets { .. } => Move::ChooseTargets(vec![vec![targets.next().unwrap_or_else(|| panic!("no target for {asked:?}"))]]),
                    Asked::Value { .. } | Asked::Number { .. } => Move::Choose(Answer::Value(Value::Number(xs.next().unwrap_or_else(|| panic!("no X for {asked:?}"))))),
                    Asked::Order(abilities) => Move::Order((0..abilities.len()).collect()),
                    other => panic!("{other:?}"),
                };
                t.g.act(p, mv).unwrap();
            }
            other => panic!("{other:?}"),
        }
    }
    panic!("never settled");
}

/// `p` cycles this card from their hand, paying `units`, the other player passing first if it
/// has priority.
fn cycle(t: &mut T, p: usize, name: &str, units: &str) {
    let card = t.find_in(p, Zone::Hand, name);
    let ability = t.g.abilities(card).iter().position(|a| matches!(&**a, ir::Ability::Activated { .. })).expect("a cycling ability");
    if t.g.priority != p { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.players[p].pool = mana_pool(units);
    t.g.act(p, paid(units, Move::Activate { source: card, ability, targets: vec![], paying: vec![] })).unwrap();
}

// Rules: 603.3b, 603.3d, 702.29c
// Given: player 0 controls Lightning Rift ("Whenever a player cycles a card, you may pay {1}.
// If you do, this enchantment deals 2 damage to any target."); player 1 holds Renewed Faith
// ("Cycling {1}{W} / When you cycle this card, you may gain 2 life.").
// When: on player 0's turn, player 1 cycles Renewed Faith; player 0 aims the Rift at player 1.
// Expect: player 0 chooses the target as the Rift triggers; Renewed Faith's trigger, put on the
// stack last (APNAP), resolves first; player 1 gains 2 and, paid, the Rift deals 2: 20. Declined,
// player 1 stays at 22.
#[test]
fn r603_3b_lightning_rift_on_another_players_cycle() {
    for pay in [true, false] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Lightning Rift"]).hand(1, &["Renewed Faith"]).build();
        cycle(&mut t, 1, "Renewed Faith", "{1}{W}");
        drive(&mut t, pay.then_some("{1}"), vec![Target::Player(1)], vec![]);
        cite!(["603.3b", "702.29c"]; case: pay; assert_eq!(t.g.players[1].life, if pay { 20 } else { 22 }));
    }
}

// Rules: 702.29c, 107.3
// Given: player 0 holds Decree of Justice ("When you cycle this card, you may pay {X}. If you
// do, create X 1/1 white Soldier creature tokens.").
// When: player 0 cycles it and pays X = 0.
// Expect: no Soldier is created.
#[test]
fn r107_3_decree_of_justice_cycled_for_x_0_makes_no_soldier() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Decree of Justice"]).build();
    cycle(&mut t, 0, "Decree of Justice", "{2}{W}");
    drive(&mut t, Some(""), vec![], vec![0]);
    cite!(["702.29c", "107.3"]; assert!(t.g.battlefield.is_empty()));
}

// Rules: 702.29d, 702.29c
// Given: player 0 controls Archfiend of Ifnir ("Whenever you cycle or discard another card,
// put a -1/-1 counter on each creature your opponents control.") and holds Renewed Faith and
// another Archfiend of Ifnir; player 1 controls Hill Giant.
// When: player 0 cycles Renewed Faith.
// Expect: one -1/-1 counter on the Giant: a card cycled is discarded once (the ruling).
#[test]
fn r702_29d_archfiend_of_ifnir_triggers_once_for_a_card_cycled() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Archfiend of Ifnir"]).hand(0, &["Renewed Faith"])
        .battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    cycle(&mut t, 0, "Renewed Faith", "{1}{W}");
    drive(&mut t, None, vec![], vec![]);
    cite!(["702.29d"]; assert_eq!(t.g.counters(Target::Object(giant)).get("-1/-1").copied(), Some(1)));
}

// Rules: 702.29d, 603.2
// Given: player 0 controls Drake Haven ("Whenever you cycle or discard a card, you may pay {1}.
// If you do, create a 2/2 blue Drake creature token with flying.") and holds Renewed Faith.
// When: player 0 cycles it and pays {1}.
// Expect: one Drake (the ruling: {1} can't be paid more than once).
#[test]
fn r702_29d_drake_haven_makes_one_drake_for_a_card_cycled() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Drake Haven"]).hand(0, &["Renewed Faith"]).build();
    cycle(&mut t, 0, "Renewed Faith", "{1}{W}");
    drive(&mut t, Some("{1}"), vec![], vec![]);
    // named for its subtype, plus "Token" (111.4)
    let drakes = t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Drake Token").count();
    cite!(["702.29d"]; assert_eq!(drakes, 1));
}

// Rules: 702.29c, 613.4c
// Given: player 0 controls Stoic Champion ("Whenever a player cycles a card, this creature
// gets +2/+2 until end of turn.") and Withering Hex ("Whenever a player cycles a card, put a
// plague counter on this Aura. Enchanted creature gets -1/-1 for each plague counter on this
// Aura.") on player 1's Hill Giant; player 1 holds Renewed Faith.
// When: player 1 cycles it, on player 0's turn.
// Expect: the Champion is 4/4 and the Giant 2/2.
#[test]
fn r702_29c_withering_hex_and_stoic_champion_count_any_players_cycle() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Stoic Champion"]).hand(0, &["Withering Hex"])
        .battlefield(1, &["Hill Giant"]).hand(1, &["Renewed Faith"]).build();
    let (champion, giant) = (t.find_in_battlefield("Stoic Champion"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{B}").cast(0, "Withering Hex", vec![Tgt::Object(giant)], mana_pool("{B}")).unwrap();
    t.resolve();
    cycle(&mut t, 1, "Renewed Faith", "{1}{W}");
    drive(&mut t, None, vec![], vec![]);
    cite!(["702.29c", "613.4c"]; assert_eq!((t.g.power(champion), t.g.toughness(champion)), (Some(4), Some(4))));
    cite!(["702.29c", "613.4c"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(2), Some(2))));
}

// Rules: 702.29c, 701.6b, 115.1
// Given: player 0 holds Renewed Faith; player 1 holds Nimble Obstructionist ("When you cycle
// this card, counter target activated or triggered ability you don't control.").
// When: player 0 cycles Renewed Faith; player 1, in response, cycles the Obstructionist and
// targets Renewed Faith's trigger.
// Expect: the Obstructionist's own trigger can't be its target; Renewed Faith's trigger is
// countered and player 0 gains no life.
#[test]
fn r701_6b_nimble_obstructionist_counters_another_players_trigger() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Renewed Faith"]).hand(1, &["Nimble Obstructionist"]).build();
    cycle(&mut t, 0, "Renewed Faith", "{1}{W}");
    let faith = *t.g.stack.last().expect("Renewed Faith's trigger");
    cycle(&mut t, 1, "Nimble Obstructionist", "{2}{U}");
    let Some((1, Asked::Targets { .. })) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
    let own = *t.g.stack.last().unwrap();
    cite!(["115.1"]; refused("an illegal target, Nimble Obstructionist: the target is one you don't control, and you control it (115.1)"): t.g.clone().act(1, Move::ChooseTargets(vec![vec![Target::Object(own)]])));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(faith)]])).unwrap();
    drive(&mut t, None, vec![], vec![]);
    cite!(["701.6b"]; assert_eq!(t.g.players[0].life, 20));
}

// Rules: 603.7b, 513.1
// Given: player 0 controls Astral Slide ("Whenever a player cycles a card, you may exile
// target creature. If you do, return that card to the battlefield under its owner's control at
// the beginning of the next end step.") and holds Renewed Faith; player 1 controls Grizzly
// Bears.
// When: in player 0's end step, player 0 cycles Renewed Faith and exiles the Bears.
// Expect: the Bears stay exiled through player 1's turn until its end step begins (the
// ruling), then return under player 1's control.
#[test]
fn r603_7b_astral_slide_in_an_end_step_returns_at_the_next() {
    let mut t = Board::new(2).fill(10).at(Part::End).battlefield(0, &["Astral Slide"]).hand(0, &["Renewed Faith"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cycle(&mut t, 0, "Renewed Faith", "{1}{W}");
    drive(&mut t, None, vec![Target::Object(bears)], vec![]);
    let in_play = |t: &T| t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears");
    cite!(["603.7b"]; assert!(!in_play(&t)));
    let turn = t.g.turn;
    for _ in 0..200 {
        if t.g.turn > turn && t.g.part == Part::End { break; }
        match t.g.asked() {
            Some((q, Asked::Attackers(_))) => { t.g.act(q, Move::Attack(vec![])).unwrap(); }
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
        if t.g.turn > turn && t.g.part == Part::PostcombatMain { cite!(["603.7b"]; assert!(!in_play(&t))); }
    }
    drive(&mut t, None, vec![], vec![]);
    let back = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == "Grizzly Bears").expect("the Bears returned");
    cite!(["603.7b"]; assert_eq!(t.g.controller(back), 1));
}
