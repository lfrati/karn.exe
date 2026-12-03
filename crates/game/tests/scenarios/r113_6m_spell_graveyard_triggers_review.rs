//! Review of triggered abilities of instants and sorceries (6b6e447) past the r113_6 check,
//! with the cards it runs that no test named. A "return this card from your graveyard"
//! ability functions only in the graveyard (113.6m), and only on what its trigger names: Spit
//! Flame (a Dragon you control, not in a hand), Sosuke's Summons (a nontoken Snake: its own
//! tokens don't count), Unconventional Tactics (a Zombie; declining to pay leaves it), Killian's
//! Confidence (one trigger for two attackers), Council's Deliberation (a scry, only if you
//! control an Island), Asgardian Inspiration (noncombat damage to an opponent); "When you cast
//! this spell, copy it if …" copies Mentor's Guidance only with a Wizard. Every card is read
//! from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Spit Flame", "Sosuke's Summons", "Unconventional Tactics", "Killian's Confidence", "Council's Deliberation", "Asgardian Inspiration",
        "Mentor's Guidance", "Shivan Dragon", "Sakura-Tribe Elder", "Walking Corpse", "Opt", "Shock", "Prodigal Sorcerer", "Grizzly Bears", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// How a question is answered.
#[derive(Clone, Copy, Debug)]
enum Step { Yes, Pay(&'static str), Decline }

/// Resolves the stack, answering each question with the next step; scry keeps every card on
/// top. Panics if a question is left without a step or a step without a question.
fn drive(t: &mut T, steps: &[Step]) {
    let mut steps = steps.iter().copied();
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::Arrange { cards, .. }) => { t.answer(p, Answer::Arrange { top: cards, away: vec![] }).unwrap(); }
            Boundary::Question(p, asked) => match (asked, steps.next()) {
                (Asked::May, Some(Step::Yes)) => { t.answer(p, Answer::Yes).unwrap(); }
                (Asked::Pay { .. }, Some(Step::Pay(mana))) => {
                    t.g.players[p].pool = mana_pool(mana);
                    t.answer(p, Answer::Pay { plan: vec![], with: Some(mana_pool(mana)), tapped: vec![] }).unwrap();
                }
                (Asked::Pay { .. }, Some(Step::Decline)) => { t.answer(p, Answer::No).unwrap(); }
                (asked, step) => panic!("{p} asked {asked:?}, step {step:?}"),
            },
            _ => break,
        }
    }
    assert!(steps.next().is_none(), "a step was not asked");
}

/// Player 0 casts the first card of that name in their hand, paying `mana`.
fn cast_first(t: &mut T, name: &str, mana: &str, targets: Vec<Vec<Target>>) {
    let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    t.g.players[0].pool = mana_pool(mana);
    t.g.act(0, paid(mana, Move::Cast { card, targets })).unwrap();
}

fn in_hand(t: &T, p: usize, name: &str) -> usize { t.g.players[p].hand.iter().filter(|o| t.g.obj(**o).chars.name == name).count() }
fn in_graveyard(t: &T, p: usize, name: &str) -> usize { t.g.players[p].graveyard.iter().filter(|o| t.g.obj(**o).chars.name == name).count() }

// Rules: 113.6m, 603.2
// Given: Spit Flame ("Whenever a Dragon you control enters, you may pay {R}. If you do, return
// this card from your graveyard to your hand.") is in player 0's graveyard; on another board,
// in their hand. Player 0 holds Shivan Dragon.
// When: player 0 casts the Dragon and pays {R}.
// Expect: from the graveyard it returns to the hand; in the hand nothing is asked.
#[test]
fn r113_6m_spit_flame_returns_when_a_dragon_enters_only_from_the_graveyard() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Spit Flame"]).hand(0, &["Shivan Dragon"]).build();
    t.mana(0, "{4}{R}{R}").cast(0, "Shivan Dragon", vec![], mana_pool("CCCCRR")).unwrap();
    drive(&mut t, &[Step::Pay("R")]);
    cite!(["113.6m"]; assert_eq!((in_hand(&t, 0, "Spit Flame"), in_graveyard(&t, 0, "Spit Flame")), (1, 0)));
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Spit Flame", "Shivan Dragon"]).build();
    t.mana(0, "{4}{R}{R}").cast(0, "Shivan Dragon", vec![], mana_pool("CCCCRR")).unwrap();
    drive(&mut t, &[]);
    cite!(["113.6"]; assert_eq!(in_hand(&t, 0, "Spit Flame"), 1));
}

// Rules: 113.6m, 111.1
// Given: player 0 holds Sosuke's Summons ("Create two 1/1 green Snake creature tokens. Whenever a
// nontoken Snake you control enters, you may return this card from your graveyard to your
// hand.") and Sakura-Tribe Elder (a Snake).
// When: player 0 casts the Summons; then the Elder, and returns it.
// Expect: the Snake tokens ask nothing; the Elder's entering returns the Summons.
#[test]
fn r113_6m_sosukes_summons_returns_for_a_nontoken_snake_only() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Sosuke's Summons", "Sakura-Tribe Elder"]).build();
    t.mana(0, "{2}{G}").cast(0, "Sosuke's Summons", vec![], mana_pool("CCG")).unwrap();
    drive(&mut t, &[]);
    cite!(["111.1"]; assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with("Snake")).count(), 2));
    cite!(["113.6m"]; assert_eq!(in_graveyard(&t, 0, "Sosuke's Summons"), 1));
    t.mana(0, "{1}{G}").cast(0, "Sakura-Tribe Elder", vec![], mana_pool("CG")).unwrap();
    drive(&mut t, &[Step::Yes]);
    cite!(["113.6m"]; assert_eq!(in_hand(&t, 0, "Sosuke's Summons"), 1));
}

// Rules: 113.6m, 118.12
// Given: Unconventional Tactics ("Whenever a Zombie you control enters, you may pay {W}. If you
// do, return this card from your graveyard to your hand.") is in player 0's graveyard; player 0
// holds two Walking Corpses.
// When: the first Corpse enters and player 0 declines; the second, and they pay {W}.
// Expect: it stays the first time, returns the second.
#[test]
fn r118_12_unconventional_tactics_returns_only_when_paid() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Unconventional Tactics"]).hand(0, &["Walking Corpse", "Walking Corpse"]).build();
    cast_first(&mut t, "Walking Corpse", "CB", vec![]);
    drive(&mut t, &[Step::Decline]);
    cite!(["118.12"]; assert_eq!(in_graveyard(&t, 0, "Unconventional Tactics"), 1));
    cast_first(&mut t, "Walking Corpse", "CB", vec![]);
    drive(&mut t, &[Step::Pay("W")]);
    cite!(["113.6m"]; assert_eq!(in_hand(&t, 0, "Unconventional Tactics"), 1));
}

// Rules: 603.2c, 113.6m
// Given: Killian's Confidence ("Whenever one or more creatures you control deal combat damage to
// a player, you may pay {W/B}. If you do, return this card from your graveyard to your hand.")
// is in player 0's graveyard; player 0 controls two Grizzly Bears.
// When: both attack unblocked; player 0 pays {B}.
// Expect: one trigger; player 1 at 16; the card is in player 0's hand.
#[test]
fn r603_2c_killians_confidence_one_trigger_for_two_attackers() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Killian's Confidence"]).battlefield(0, &["Grizzly Bears", "Grizzly Bears"]).build();
    let bears: Vec<ObjId> = t.g.battlefield.clone();
    t.pass_all();
    for _ in 0..20 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.g.act(0, Move::Attack(bears.iter().map(|b| (*b, Target::Player(1))).collect())).unwrap();
    for _ in 0..40 {
        match t.g.asked() {
            Some((0, Asked::Pay { .. })) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            None if matches!(t.g.decision, Some(Decision::Blockers { .. })) => { t.g.act(1, Move::Block(vec![])).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["510.2"]; assert_eq!(t.g.players[1].life, 16));
    t.g.players[0].pool = mana_pool("B");
    t.answer(0, Answer::Pay { plan: vec![], with: Some(mana_pool("B")), tapped: vec![] }).unwrap();
    drive(&mut t, &[]);
    cite!(["603.2c", "113.6m"]; assert_eq!(in_hand(&t, 0, "Killian's Confidence"), 1));
}

// Rules: 603.4, 701.22a
// Given: Council's Deliberation ("Whenever you scry, if you control an Island, you may exile this
// card from your graveyard. If you do, draw a card.") is in player 0's graveyard; player 0 holds
// two Opts ("Scry 1. Draw a card.") and, on the first board, controls no Island.
// When: player 0 casts Opt with no Island; plays an Island; casts the other Opt and exiles it.
// Expect: the first scry asks nothing; the second exiles it and player 0 draws two.
#[test]
fn r603_4_councils_deliberation_needs_an_island() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Council's Deliberation"]).hand(0, &["Opt", "Opt", "Island"]).build();
    cast_first(&mut t, "Opt", "U", vec![]);
    drive(&mut t, &[]);
    cite!(["603.4"]; assert_eq!(in_graveyard(&t, 0, "Council's Deliberation"), 1));
    let island = t.find_in(0, Zone::Hand, "Island");
    t.g.act(0, Move::PlayLand(island)).unwrap();
    drive(&mut t, &[]);
    let before = t.g.players[0].hand.len();
    cast_first(&mut t, "Opt", "U", vec![]);
    drive(&mut t, &[Step::Yes]);
    cite!(["603.4"]; assert_eq!(in_graveyard(&t, 0, "Council's Deliberation"), 0));
    cite!(["701.22a"]; assert_eq!(t.g.players[0].hand.len(), before + 1));
}

// Rules: 113.6m, 120.3
// Given: Asgardian Inspiration ("Whenever a source you control deals noncombat damage to an
// opponent, you may pay {2}. If you do, return this card from your graveyard to your hand.") is
// in player 0's graveyard; player 0 holds two Shocks.
// When: player 0 Shocks themselves; then Shocks player 1 and pays {2}.
// Expect: damage to themselves asks nothing; to player 1 it returns the card.
#[test]
fn r113_6m_asgardian_inspiration_noncombat_damage_to_an_opponent() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Asgardian Inspiration"]).hand(0, &["Shock", "Shock"]).build();
    cast_first(&mut t, "Shock", "R", vec![vec![Target::Player(0)]]);
    drive(&mut t, &[]);
    cite!(["120.3"]; assert_eq!(t.g.players[0].life, 18));
    cast_first(&mut t, "Shock", "R", vec![vec![Target::Player(1)]]);
    drive(&mut t, &[Step::Pay("CC")]);
    cite!(["113.6m"]; assert_eq!(in_hand(&t, 0, "Asgardian Inspiration"), 1));
}

// Rules: 707.10, 603.4
// Given: player 0 holds Mentor's Guidance ("When you cast this spell, copy it if you control a
// planeswalker, Cleric, Druid, Shaman, Warlock, or Wizard. Scry 1, then draw a card."); on a
// second board player 0 also controls Prodigal Sorcerer (a Wizard).
// When: player 0 casts it.
// Expect: without the Wizard player 0 draws one; with it, the copy draws one more.
#[test]
fn r707_10_mentors_guidance_is_copied_only_with_a_wizard() {
    for (wizard, draws) in [(false, 1), (true, 2)] {
        let board = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Mentor's Guidance"]);
        let mut t = if wizard { board.battlefield(0, &["Prodigal Sorcerer"]) } else { board }.build();
        t.mana(0, "{2}{U}").cast(0, "Mentor's Guidance", vec![], mana_pool("CCU")).unwrap();
        drive(&mut t, &[]);
        cite!(["707.10", "603.4"]; case: if wizard { "a Wizard" } else { "no Wizard" }; assert_eq!(t.g.players[0].hand.len(), draws));
    }
}
