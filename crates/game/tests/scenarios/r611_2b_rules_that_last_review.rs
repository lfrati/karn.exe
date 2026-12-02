//! Review of the rules a resolving ability puts in force for as long as its source holds
//! (e36b1d4): such a rule ends once the duration does, and is not back if it holds again; if it
//! already doesn't hold as the ability resolves, the rule does nothing (611.2b, the rulings of
//! Tidebinder Mage and Dungeon Geists). One for the rest of the game outlasts its turn (611.2a).
//! Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;
use game::state::Decision;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Tidebinder Mage", "Dungeon Geists", "Act of Treason", "Unsummon", "Extraction Specialist", "Wisdom of Ages", "Grizzly Bears", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until `stop` holds, declaring no attackers or blockers, ordering triggers as offered,
/// and handing every other question to `answer`.
fn run(t: &mut T, stop: &dyn Fn(&mut T) -> bool, answer: &mut dyn FnMut(&mut T, usize, Asked)) {
    for _ in 0..2000 {
        if stop(t) { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); continue; }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); continue; }
            Some(Decision::Order { player, abilities }) => { t.g.act(player, Move::Order((0..abilities.len()).collect())).unwrap(); continue; }
            _ => {}
        }
        match t.g.asked() {
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            Some((q, asked)) => answer(t, q, asked),
            None => panic!("no question"),
        }
    }
    panic!("never stopped");
}
fn at(p: usize, part: Part) -> impl Fn(&mut T) -> bool {
    move |t: &mut T| t.g.active == p && t.g.part == part && t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority)))
}
fn none(_: &mut T, q: usize, asked: Asked) { panic!("unexpected question to {q}: {asked:?}") }
/// Answer a trigger's target question with this target.
fn targeting(target: Target) -> impl FnMut(&mut T, usize, Asked) {
    move |t: &mut T, q: usize, asked: Asked| match asked {
        Asked::Targets { .. } => { t.g.act(q, Move::ChooseTargets(vec![vec![target]])).unwrap(); }
        other => panic!("unexpected question to {q}: {other:?}"),
    }
}

// Rules: 611.2b, 502.3
// Given: player 0 holds Tidebinder Mage ("When this creature enters, tap target red or green
// creature an opponent controls. That creature doesn't untap during its controller's untap step
// for as long as you control this creature."); player 1 controls Grizzly Bears and holds Unsummon.
// When: the Mage enters and its trigger targets the Bears; in response, player 1 returns the Mage
// to its owner's hand; then player 1's untap step comes.
// Expect: the Bears are tapped, and untap as normal (its ruling).
#[test]
fn r611_2b_tidebinder_mage_gone_before_its_trigger_resolves_only_taps() {
    let mut t = Board::new(2).fill(10).hand(0, &["Tidebinder Mage"]).battlefield(1, &["Grizzly Bears"]).hand(1, &["Unsummon"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{U}{U}").cast(0, "Tidebinder Mage", vec![], mana_pool("UU")).unwrap();
    run(&mut t, &|t: &mut T| t.g.stack.len() == 1 && t.g.decision_maker(t.g.priority) == 1 && t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Tidebinder Mage"),
        &mut targeting(Target::Object(bears)));
    let mage = t.find_in_battlefield("Tidebinder Mage");
    t.mana(1, "{U}").cast(1, "Unsummon", vec![Tgt::Object(mage)], mana_pool("U")).unwrap();
    run(&mut t, &|t: &mut T| t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut none);
    cite!(["611.2b"]; assert!(t.g.obj(bears).tapped && t.g.obj(mage).zone == Zone::Gone));
    run(&mut t, &at(1, Part::Upkeep), &mut none);
    cite!(["611.2b", "502.3"]; assert!(!t.g.obj(bears).tapped));
}

// Rules: 611.2b, 502.3
// Given: player 0 holds Dungeon Geists ("... doesn't untap during its controller's untap step for
// as long as you control this creature."); player 1 controls Grizzly Bears and holds Act of
// Treason.
// When: the Geists enters tapping the Bears; in their turn player 1 gains control of the Geists
// until end of turn, which then returns to player 0; then player 1's next untap step comes.
// Expect: the Bears stay tapped through player 1's first untap step, and untap in the next,
// though player 0 controls the Geists again (its ruling).
#[test]
fn r611_2b_dungeon_geists_rule_is_not_back_when_control_returns() {
    let mut t = Board::new(2).fill(10).hand(0, &["Dungeon Geists"]).battlefield(1, &["Grizzly Bears"]).hand(1, &["Act of Treason"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}{U}{U}").cast(0, "Dungeon Geists", vec![], mana_pool("CCUU")).unwrap();
    run(&mut t, &|t: &mut T| t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut targeting(Target::Object(bears)));
    cite!(["611.2b"]; assert!(t.g.obj(bears).tapped));
    run(&mut t, &at(1, Part::PrecombatMain), &mut none);
    cite!(["611.2b", "502.3"]; assert!(t.g.obj(bears).tapped, "it stays tapped while player 0 controls the Geists"));
    let geists = t.find_in_battlefield("Dungeon Geists");
    t.mana(1, "{2}{R}").cast(1, "Act of Treason", vec![Tgt::Object(geists)], mana_pool("CCR")).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(geists), 1);
    run(&mut t, &at(0, Part::PrecombatMain), &mut none);
    assert_eq!(t.g.controller(geists), 0, "control returned");
    assert!(t.g.obj(bears).tapped);
    run(&mut t, &at(1, Part::Upkeep), &mut none);
    cite!(["611.2b", "502.3"]; assert!(!t.g.obj(bears).tapped, "the rule ended as player 0 lost control"));
}

// Rules: 611.2b, 508.1c
// Given: Grizzly Bears in player 0's graveyard; player 0 holds Extraction Specialist ("When this
// creature enters, return target creature card with mana value 2 or less from your graveyard to
// the battlefield. That creature can't attack or block for as long as you control this
// creature."); player 1 holds Unsummon.
// When: the Specialist enters returning the Bears; player 1 returns the Specialist to its owner's
// hand in response, or later, on their turn.
// Expect: in response, the Bears return and can attack on player 0's next turn. Later: on player
// 0's next turn after, the Bears can attack; while player 0 controlled the Specialist, they
// couldn't.
#[test]
fn r611_2b_extraction_specialists_creature_attacks_once_the_specialist_is_gone() {
    for early in [true, false] {
        let mut t = Board::new(2).fill(10).hand(0, &["Extraction Specialist"]).graveyard(0, &["Grizzly Bears"]).hand(1, &["Unsummon"]).build();
        let in_yard = t.find_in(0, Zone::Graveyard, "Grizzly Bears");
        t.to_no_combat(0, Part::PrecombatMain);
        t.mana(0, "{2}{W}").cast(0, "Extraction Specialist", vec![], mana_pool("CCW")).unwrap();
        run(&mut t, &|t: &mut T| t.g.stack.len() == 1 && t.g.decision_maker(t.g.priority) == 1 && t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Extraction Specialist"),
            &mut targeting(Target::Object(in_yard)));
        let specialist = t.find_in_battlefield("Extraction Specialist");
        if early { t.mana(1, "{U}").cast(1, "Unsummon", vec![Tgt::Object(specialist)], mana_pool("U")).unwrap(); }
        run(&mut t, &|t: &mut T| t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut none);
        let bears = t.find_in_battlefield("Grizzly Bears");
        let case = format!("early {early}");
        if !early {
            // on player 0's next turn, the Specialist still theirs
            run(&mut t, &|t: &mut T| matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) && t.g.turn > 1, &mut none);
            cite!(["611.2b", "508.1c"]; case: case.clone(); assert!(t.g.clone().act(0, Move::Attack(vec![(bears, Target::Player(1))])).err().as_deref() == Some("Grizzly Bears can't attack that (508.1c)")));
            t.g.act(0, Move::Attack(vec![])).unwrap();
            run(&mut t, &at(1, Part::PrecombatMain), &mut none);
            t.mana(1, "{U}").cast(1, "Unsummon", vec![Tgt::Object(specialist)], mana_pool("U")).unwrap();
            t.resolve();
        }
        let turn = t.g.turn;
        run(&mut t, &move |t: &mut T| matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) && t.g.turn > turn, &mut none);
        cite!(["611.2b", "508.1c"]; case: case; assert!(t.g.clone().act(0, Move::Attack(vec![(bears, Target::Player(1))])).is_ok()));
    }
}

// Rules: 611.2a, 402.2, 514.1
// Given: player 0 holds Wisdom of Ages ("... You have no maximum hand size for the rest of the
// game.") and nine Islands.
// When: player 0 casts it, then three of their turns end.
// Expect: player 0 never discards to hand size.
#[test]
fn r611_2a_wisdom_of_ages_lifts_the_maximum_hand_size_for_the_rest_of_the_game() {
    let mut hand = vec!["Wisdom of Ages"];
    hand.extend(["Island"; 9]);
    let mut t = Board::new(2).fill(20).hand(0, &hand).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{4}{U}{U}{U}").cast(0, "Wisdom of Ages", vec![], mana_pool("CCCCUUU")).unwrap();
    t.resolve();
    for _ in 0..3 {
        let turn = t.g.turn;
        run(&mut t, &move |t: &mut T| t.g.active == 0 && t.g.turn > turn && t.g.part == Part::PrecombatMain && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut |t, q, a| match a {
            Asked::Discard { among, count } if q == 1 => { t.g.act(1, Move::Discard(among[..count].to_vec())).unwrap(); }
            other => panic!("unexpected question to {q}: {other:?}"),
        });
    }
    cite!(["611.2a", "402.2"]; assert!(t.g.players[0].hand.len() >= 12));
}
