//! Review of "other than" (cbf9ebb), of each kind of thing it leaves out: this creature, as it
//! still is after it has left (Lord of the Pit's ruling) and as it looks back (Yomiji's ruling);
//! enchanted creature; the creature a trigger names ("that creature"); the controller of a
//! permanent the spell exiled; and "you" in a requirement to attack (Kardur's and Maximum
//! Carnage's rulings). Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;
use game::state::Decision;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Lord of the Pit", "Yomiji, Who Bars the Way", "Isamaru, Hound of Konda", "Wrath of God", "Fractured Identity", "Sporogenic Infection",
        "Kjeldoran Pride", "Pawpatch Recruit", "Shock", "Thopter Assembly", "Ornithopter", "Kardur, Doomscourge", "Maximum Carnage", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, objs: &[ObjId]) -> Vec<String> {
    let mut n: Vec<String> = objs.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    n.sort();
    n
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
            Some((q, Asked::Discard { among, count })) => { t.g.act(q, Move::Discard(among[..count].to_vec())).unwrap(); }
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

// Rules: 109.2, 701.21a
// Given: player 0's Lord of the Pit ("At the beginning of your upkeep, sacrifice a creature other
// than this creature. If you can't, this creature deals 7 damage to you.") with Grizzly Bears,
// alone, or with a second Lord of the Pit.
// When: player 0's next upkeep.
// Expect: with the Bears, only the Bears are offered and sacrificed; alone, 7 damage; with two,
// each Lord's trigger offers only the other, and both are sacrificed, to each other (its ruling).
#[test]
fn r109_2_lord_of_the_pit_sacrifices_another_creature_or_hurts_you() {
    for (mine, offered, life, left) in [(&["Lord of the Pit", "Grizzly Bears"][..], vec![vec!["Grizzly Bears"]], 20, 1), (&["Lord of the Pit"][..], vec![], 13, 1),
        (&["Lord of the Pit", "Lord of the Pit"][..], vec![vec!["Lord of the Pit"]], 20, 0)] {
        let mut t = Board::new(2).fill(10).battlefield(0, mine).build();
        run(&mut t, &at(1, Part::PrecombatMain), &mut none);
        let mut asked = Vec::new();
        run(&mut t, &at(0, Part::Draw), &mut |t, q, a| match a {
            Asked::Objects { among, count, .. } | Asked::Select { among, min: count, .. } if q == 0 => {
                assert!(!among.is_empty());
                asked.push(names(t, &among));
                t.answer(0, Answer::Objects(among[..count].to_vec())).unwrap();
            }
            other => panic!("unexpected {other:?}"),
        });
        let case = format!("{mine:?}");
        // a single creature that can be sacrificed may be taken without asking
        cite!(["109.2"]; case: case.clone(); assert!(asked.iter().all(|a| offered.iter().any(|o| a == o)), "{asked:?}"));
        cite!(["701.21a"]; case: case.clone(); assert_eq!(t.g.players[0].life, life));
        assert_eq!(t.g.battlefield.iter().filter(|o| t.g.controller(**o) == 0 && t.g.obj(**o).chars.name != "Wastes").count(), left, "{case}");
    }
}

// Rules: 603.10a, 109.2
// Given: player 0's Yomiji, Who Bars the Way ("Whenever a legendary permanent other than Yomiji
// is put into a graveyard from the battlefield, return that card to its owner's hand.") and
// Isamaru, Hound of Konda (legendary).
// When: player 0 casts Wrath of God, destroying both at once.
// Expect: Isamaru returns to player 0's hand, Yomiji does not (its rulings).
#[test]
fn r603_10a_yomiji_dying_with_another_legend_returns_only_the_other() {
    let mut t = Board::new(2).fill(10).hand(0, &["Wrath of God"]).battlefield(0, &["Yomiji, Who Bars the Way", "Isamaru, Hound of Konda"]).build();
    t.mana(0, "{2}{W}{W}").cast(0, "Wrath of God", vec![], mana_pool("CCWW")).unwrap();
    run(&mut t, &|t: &mut T| t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut |t, q, a| match a {
        Asked::OrderCards { cards, .. } => { t.answer(q, Answer::Objects(cards)).unwrap(); }
        other => panic!("unexpected {other:?}"),
    });
    t.expect().rules(["603.10a", "109.2"]).contains(0, Zone::Hand, "Isamaru, Hound of Konda").contains(0, Zone::Graveyard, "Yomiji, Who Bars the Way").check();
}

// Rules: 109.2, 608.2h
// Given: three players; player 1's Grizzly Bears.
// When: player 0 casts Fractured Identity ("Exile target nonland permanent. Each player other than
// its controller creates a token that's a copy of it.") at the Bears.
// Expect: players 0 and 2 each create a Bears token; player 1, its controller, none.
#[test]
fn r109_2_fractured_identity_leaves_out_the_exiled_permanents_controller() {
    let mut t = Board::new(3).fill(10).hand(0, &["Fractured Identity"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{3}{W}{U}").cast(0, "Fractured Identity", vec![Tgt::Object(bears)], mana_pool("CCCWU")).unwrap();
    t.resolve();
    let bears_of = |p: usize| t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Grizzly Bears" && t.g.controller(**o) == p).count();
    cite!(["109.2", "608.2h"]; assert_eq!((bears_of(0), bears_of(1), bears_of(2)), (1, 0, 1)));
}

// Rules: 109.2, 303.4
// Given: player 1's Grizzly Bears and Hill Giant, or the Bears alone.
// When: player 0 casts Sporogenic Infection ("When this Aura enters, target player sacrifices a
// creature of their choice other than enchanted creature.") on the Bears, the trigger at player 1.
// Expect: player 1 is offered only the Giant; with the Bears alone, nothing is sacrificed.
#[test]
fn r109_2_sporogenic_infection_spares_the_enchanted_creature() {
    for giant in [true, false] {
        let theirs: &[&str] = if giant { &["Grizzly Bears", "Hill Giant"] } else { &["Grizzly Bears"] };
        let mut t = Board::new(2).fill(10).hand(0, &["Sporogenic Infection"]).battlefield(1, theirs).build();
        let bears = t.find_in_battlefield("Grizzly Bears");
        t.mana(0, "{1}{B}").cast(0, "Sporogenic Infection", vec![Tgt::Object(bears)], mana_pool("CB")).unwrap();
        let mut asked = Vec::new();
        run(&mut t, &|t: &mut T| t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut |t, q, a| match a {
            Asked::Targets { .. } => { t.g.act(q, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
            Asked::Objects { among, count, .. } | Asked::Select { among, min: count, .. } => {
                assert_eq!(q, 1);
                asked = names(t, &among);
                t.answer(1, Answer::Objects(among[..count].to_vec())).unwrap();
            }
            other => panic!("unexpected {other:?}"),
        });
        let case = format!("giant {giant}");
        // a single creature that can be sacrificed may be taken without asking
        cite!(["109.2"]; case: case.clone(); assert!(asked.is_empty() || asked == ["Hill Giant"], "{asked:?}"));
        cite!(["109.2"]; case: case.clone(); assert_eq!(t.g.obj(bears).zone, Zone::Battlefield));
        if giant { cite!(["109.2"]; case: case; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Hill Giant"))); }
    }
}

// Rules: 109.2, 115.1
// Given: player 0's Kjeldoran Pride ("{2}{U}: Attach this Aura to target creature other than
// enchanted creature.") on their Grizzly Bears; their Hill Giant.
// When: player 0 activates it at the Bears, then at the Giant.
// Expect: the Bears can't be targeted; the Giant can, and the Aura moves to it.
#[test]
fn r109_2_kjeldoran_pride_can_move_only_to_another_creature() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Grizzly Bears", "Hill Giant", "Kjeldoran Pride"]).build();
    let (bears, giant, pride) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Kjeldoran Pride"));
    t.g.attach(pride, Target::Object(bears));
    assert_eq!(t.g.obj(pride).attached_to, Some(Target::Object(bears)));
    t.mana(0, "{2}{U}");
    cite!(["109.2", "115.1"]; assert!(t.g.clone().act(0, Move::Paying(mana_pool("CCU"), Box::new(Move::Activate { source: pride, ability: 2, targets: vec![vec![Target::Object(bears)]], paying: vec![] }))).err().as_deref() == Some("an illegal target, Grizzly Bears: it doesn't match the target's description (115.1)")));
    t.activate(0, "Kjeldoran Pride", 2, vec![Tgt::Object(giant)], mana_pool("CCU")).unwrap();
    t.resolve();
    cite!(["109.2"]; assert_eq!(t.g.obj(pride).attached_to, Some(Target::Object(giant))));
}

// Rules: 109.2, 603.2
// Given: player 0's Pawpatch Recruit ("Whenever a creature you control becomes the target of a
// spell or ability an opponent controls, put a +1/+1 counter on target creature you control other
// than that creature.") and Grizzly Bears.
// When: in their turn, player 1 casts Shock at the Bears.
// Expect: the trigger can target the Recruit, not the Bears.
#[test]
fn r109_2_pawpatch_recruit_counters_a_creature_other_than_the_one_targeted() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Pawpatch Recruit", "Grizzly Bears"]).hand(1, &["Shock"]).build();
    let (recruit, bears) = (t.find_in_battlefield("Pawpatch Recruit"), t.find_in_battlefield("Grizzly Bears"));
    run(&mut t, &at(1, Part::PrecombatMain), &mut none);
    t.mana(1, "{R}").cast(1, "Shock", vec![Tgt::Object(bears)], mana_pool("R")).unwrap();
    let Some((0, Asked::Targets { slots, .. })) = t.asked() else { panic!("{:?}", t.asked()) };
    cite!(["109.2", "603.2"]; assert_eq!(slots[0].among, vec![Target::Object(recruit)]));
}

// Rules: 603.4, 109.2
// Given: player 0's Thopter Assembly ("At the beginning of your upkeep, if you control no Thopters
// other than this creature, return this creature to its owner's hand and create five 1/1
// colorless Thopter artifact creature tokens with flying."), alone or with Ornithopter.
// When: player 0's next upkeep.
// Expect: alone, it returns to hand with five Thopters; with Ornithopter, it stays.
#[test]
fn r603_4_thopter_assembly_counts_only_other_thopters() {
    for other in [false, true] {
        let mine: &[&str] = if other { &["Thopter Assembly", "Ornithopter"] } else { &["Thopter Assembly"] };
        let mut t = Board::new(2).fill(10).battlefield(0, mine).build();
        run(&mut t, &at(1, Part::PrecombatMain), &mut none);
        run(&mut t, &at(0, Part::Draw), &mut none);
        let thopters = t.g.battlefield.iter().filter(|o| t.g.controller(**o) == 0 && t.g.obj(**o).chars.name == "Thopter Token").count();
        let case = format!("ornithopter {other}");
        cite!(["603.4", "109.2"]; case: case.clone(); assert_eq!((t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Thopter Assembly"), thopters), (!other, if other { 0 } else { 5 })));
    }
}

/// What this creature may attack as attackers are declared, and whether it must.
fn may_attack(t: &mut T, creature: ObjId) -> (Vec<Target>, bool) {
    let Some((_, Asked::Attackers(able))) = t.asked() else { panic!("{:?}", t.asked()) };
    let a = able.iter().find(|a| a.creature == creature).expect("able to attack");
    (a.attacks.clone(), a.must)
}
fn to_attackers(t: &mut T, p: usize) {
    run(t, &move |t: &mut T| matches!(t.g.decision, Some(Decision::Attackers { player }) if player == p), &mut none);
}

// Rules: 508.1d, 109.2
// Given: three players, or two; player 1's Grizzly Bears.
// When: player 0 casts Kardur, Doomscourge ("When Kardur enters, until your next turn, creatures
// your opponents control attack each combat if able and attack a player other than you if
// able."), and player 1 declares attackers.
// Expect: of three players, the Bears must attack player 2: attacking player 0, or nothing, is
// refused. Of two, they must attack player 0, the only one they can (its ruling).
#[test]
fn r508_1d_kardur_sends_opponents_creatures_at_a_player_other_than_you() {
    for players in [3, 2] {
        let mut t = Board::new(players).fill(10).hand(0, &["Kardur, Doomscourge"]).battlefield(1, &["Grizzly Bears"]).build();
        let bears = t.find_in_battlefield("Grizzly Bears");
        t.mana(0, "{2}{B}{R}").cast(0, "Kardur, Doomscourge", vec![], mana_pool("CCBR")).unwrap();
        run(&mut t, &|t: &mut T| t.g.stack.is_empty() && t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name.starts_with("Kardur")) && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut none);
        to_attackers(&mut t, 1);
        let (_, must) = may_attack(&mut t, bears);
        let case = format!("{players} players");
        cite!(["508.1d"]; case: case.clone(); assert!(must));
        let declare = |to: Vec<(ObjId, Target)>| t.g.clone().act(1, Move::Attack(to));
        cite!(["508.1d"]; case: case.clone(); assert!(declare(vec![]).err().as_deref() == Some("Grizzly Bears attacks if able (508.1d)")));
        if players == 3 {
            cite!(["508.1d", "109.2"]; case: case.clone(); assert!(declare(vec![(bears, Target::Player(0))]).err().as_deref() == Some("Grizzly Bears attacks what an effect says it attacks if able (508.1d)")));
            cite!(["508.1d", "109.2"]; case: case; assert!(declare(vec![(bears, Target::Player(2))]).is_ok()));
        } else {
            cite!(["508.1d"]; case: case; assert!(declare(vec![(bears, Target::Player(0))]).is_ok()));
        }
    }
}

// Rules: 508.1d, 109.2
// Given: three players; player 1's Grizzly Bears.
// When: player 0 casts Maximum Carnage ("I — Until your next turn, each creature attacks each
// combat if able and attacks a player other than you if able."), and player 1 declares attackers.
// Expect: the Bears must attack player 2, not player 0.
#[test]
fn r508_1d_maximum_carnage_sends_each_creature_at_a_player_other_than_you() {
    let mut t = Board::new(3).fill(10).hand(0, &["Maximum Carnage"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{4}{R}").cast(0, "Maximum Carnage", vec![], mana_pool("CCCCR")).unwrap();
    run(&mut t, &|t: &mut T| t.g.stack.is_empty() && t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Maximum Carnage") && matches!(t.g.asked(), Some((_, Asked::Priority))), &mut none);
    to_attackers(&mut t, 1);
    let (_, must) = may_attack(&mut t, bears);
    cite!(["508.1d"]; assert!(must));
    let declare = |to: Vec<(ObjId, Target)>| t.g.clone().act(1, Move::Attack(to));
    cite!(["508.1d", "109.2"]; assert!(declare(vec![(bears, Target::Player(0))]).err().as_deref() == Some("Grizzly Bears attacks what an effect says it attacks if able (508.1d)")));
    cite!(["508.1d", "109.2"]; assert!(declare(vec![(bears, Target::Player(2))]).is_ok()));
}
