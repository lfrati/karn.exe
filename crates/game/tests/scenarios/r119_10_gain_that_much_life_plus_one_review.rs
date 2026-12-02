//! Review of "that much life plus 1, ordered by the player gaining" (a012c2b) past the r119_10
//! checks: the order is asked again only while it still matters; an opponent's gain is replaced
//! by their own permanents, not the caster's; a gain of 0 is not replaced; Leyline of Hope's bonus
//! counts the replaced total; Cleric Class's level 3 gain is replaced and triggers its level 2
//! once; and the lifelink case refused at resolution leaves nothing half done. Every card is read
//! from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Angel of Vitality", "Heron of Hope", "Leyline of Hope", "Cleric Class", "Boon Reflection", "Rhox Faithmender", "Revitalize", "Congregate",
        "Vampire Nighthawk", "Prey Upon", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn revitalize(t: &mut T) { t.mana(0, "{1}{W}").cast(0, "Revitalize", vec![], mana_pool("{1}{W}")).unwrap(); }

/// Resolves, answering each order of replacements with the one from `first` if offered, else the
/// first offered; returns how many times the order was asked.
fn resolve_ordering(t: &mut T, first: ObjId) -> usize {
    let mut asked = 0;
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Replacement { among, .. }) => {
                asked += 1;
                let pick = among.iter().find(|id| id.source == first).unwrap_or(&among[0]).clone();
                t.answer(0, Answer::Replacement(pick)).unwrap();
            }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    asked
}

// Rules: 616.1, 616.1e
// Given: player 0 controls Angel of Vitality and Heron of Hope (each "that much life plus 1") and
// Boon Reflection ("twice that much life"), and holds Revitalize ("You gain 3 life.").
// When: player 0 casts it and applies Boon Reflection first; on another board, the Angel first.
// Expect: doubling first, the two additions left give the same amount in either order: asked
// once, 3 × 2 + 1 + 1 = 8, life 28. The Angel first, the Heron and the doubling left still differ:
// asked again (the Heron), (3 + 1 + 1) × 2 = 10, life 30.
#[test]
fn r616_1_the_order_is_asked_again_only_while_it_matters() {
    for boon_first in [true, false] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Angel of Vitality", "Heron of Hope", "Boon Reflection"]).hand(0, &["Revitalize"]).build();
        let (angel, heron, boon) = (t.find_in_battlefield("Angel of Vitality"), t.find_in_battlefield("Heron of Hope"), t.find_in_battlefield("Boon Reflection"));
        revitalize(&mut t);
        let asked = if boon_first {
            resolve_ordering(&mut t, boon)
        } else {
            let Boundary::Question(0, Asked::Replacement { among, .. }) = t.settle() else { panic!("{:?}", t.asked()) };
            t.answer(0, Answer::Replacement(among.iter().find(|id| id.source == angel).unwrap().clone())).unwrap();
            1 + resolve_ordering(&mut t, heron)
        };
        cite!(["616.1"]; case: boon_first; assert_eq!(asked, if boon_first { 1 } else { 2 }));
        cite!(["616.1e"]; case: boon_first; assert_eq!((t.g.players[0].life, t.g.players[1].life), (if boon_first { 28 } else { 30 }, 20)));
    }
}

// Rules: 119.10, 614.1a
// Given: player 0 controls Angel of Vitality and holds Congregate ("Target player gains 2 life
// for each creature on the battlefield."); player 1 controls Rhox Faithmender ("If you would gain
// life, you gain twice that much life instead.").
// When: player 0 casts Congregate at player 1.
// Expect: two creatures, 4 life, doubled by player 1's own Rhox and not raised by player 0's
// Angel: player 1 at 28; player 0 at 20.
#[test]
fn r119_10_an_opponents_gain_is_replaced_by_their_own_permanents_only() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Angel of Vitality"]).battlefield(1, &["Rhox Faithmender"]).hand(0, &["Congregate"]).build();
    t.mana(0, "{3}{W}").cast(0, "Congregate", vec![player(1)], mana_pool("CCCW")).unwrap();
    t.resolve();
    cite!(["119.10", "614.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 28)));
}

// Rules: 119.10, 614.1a
// Given: player 0 controls Leyline of Hope (an enchantment; "that much life plus 1"), no creature
// is on the battlefield, and player 0 holds Congregate.
// When: player 0 casts it at themselves.
// Expect: 0 life is no gain to replace: player 0 stays at 20, not 21.
#[test]
fn r119_10_a_gain_of_zero_is_not_replaced() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Leyline of Hope"]).hand(0, &["Congregate"]).build();
    t.mana(0, "{3}{W}").cast(0, "Congregate", vec![player(0)], mana_pool("CCCW")).unwrap();
    t.resolve();
    cite!(["119.10"]; assert_eq!(t.g.players[0].life, 20));
}

// Rules: 119.10, 613.4c
// Given: player 0 controls Leyline of Hope ("… plus 1"; "As long as you have at least 7 life more
// than your starting life total, creatures you control get +2/+2.") and Grizzly Bears, and holds
// two Revitalizes.
// When: player 0 casts one, then the other.
// Expect: 24 after the first, the Bears 2/2; 28 after the second, the Bears 4/4.
#[test]
fn r119_10_leyline_of_hope_counts_the_replaced_total() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Leyline of Hope", "Grizzly Bears"]).hand(0, &["Revitalize", "Revitalize"]).build();
    for (life, size) in [(24, 2), (28, 4)] {
        let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == "Revitalize").expect("a Revitalize");
        t.mana(0, "{1}{W}");
        t.g.act(0, paid("CW", Move::Cast { card, targets: vec![] })).unwrap();
        t.resolve();
        t.expect().rules(["119.10", "613.4c"]).life(0, life).pt("Grizzly Bears", size, size).check();
    }
}

// Rules: 119.10, 716.2a, 603.2
// Given: player 0 controls Cleric Class at level 2 ("… plus 1"; "Whenever you gain life, put a
// +1/+1 counter on target creature you control.") and Grizzly Bears, and has Hill Giant (toughness
// 3) in the graveyard.
// When: player 0 levels it to 3 ("return target creature card from your graveyard to the
// battlefield. You gain life equal to that creature's toughness."), the trigger targeting the
// Giant, then the gain's trigger targeting the Bears.
// Expect: the Giant returns; 3 + 1: player 0 at 24; one gain, one trigger: the Bears have one
// counter and the Giant none.
#[test]
fn r119_10_cleric_class_level_three_gains_plus_one_and_triggers_once() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Cleric Class", "Grizzly Bears"]).graveyard(0, &["Hill Giant"]).build();
    let (class, bears, giant) = (t.find_in_battlefield("Cleric Class"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Graveyard, "Hill Giant"));
    let levels: Vec<usize> = t.g.abilities(class).iter().enumerate().filter(|(_, a)| matches!(&***a, ir::Ability::Activated { .. })).map(|(i, _)| i).collect();
    t.mana(0, "{3}{W}");
    t.g.act(0, paid("CCCW", Move::Activate { source: class, ability: levels[0], targets: vec![], paying: vec![] })).unwrap();
    t.resolve();
    t.mana(0, "{4}{W}");
    t.g.act(0, paid("CCCCW", Move::Activate { source: class, ability: levels[1], targets: vec![], paying: vec![] })).unwrap();
    let mut triggers = 0;
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) if triggers == 0 => { triggers += 1; t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(giant)]])).unwrap(); }
            Boundary::Question(0, Asked::Targets { .. }) => { triggers += 1; t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    let giant = t.find_in_battlefield("Hill Giant");
    cite!(["119.10"]; assert_eq!(t.g.players[0].life, 24));
    cite!(["603.2"]; assert_eq!(triggers, 2));
    cite!(["603.2"]; assert_eq!((t.g.counters(Target::Object(bears)).get("+1/+1").copied(), t.g.counters(Target::Object(giant)).get("+1/+1").copied()), (Some(1), None)));
}

// Rules: 616.1, 702.15b
// Given: player 0 controls Angel of Vitality, Boon Reflection and Vampire Nighthawk (lifelink);
// player 1 controls Grizzly Bears; player 0 casts Prey Upon (the Nighthawk fights the Bears).
// When: it would resolve; the gain inside the damage can't ask the order yet, so it is refused.
// Expect: nothing of it happened: the Nighthawk and the Bears are undamaged and on the
// battlefield, player 0 at 20, Prey Upon still on the stack.
#[test]
fn r616_1_the_refused_lifelink_gain_leaves_nothing_half_done() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Angel of Vitality", "Boon Reflection", "Vampire Nighthawk"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Prey Upon"]).build();
    let (hawk, bears) = (t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{G}").cast(0, "Prey Upon", vec![Tgt::Object(hawk), Tgt::Object(bears)], mana_pool("{G}")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    let stack = t.g.stack.clone();
    cite!(["616.1"]; refused(t.g.act(1, Move::Pass), "life gain: an addition and a multiplication"));
    cite!(["616.1"]; assert_eq!((t.g.obj(hawk).damage, t.g.obj(bears).damage), (0, 0)));
    cite!(["616.1"]; assert_eq!((t.g.obj(hawk).zone, t.g.obj(bears).zone), (Zone::Battlefield, Zone::Battlefield)));
    cite!(["616.1"]; assert_eq!((t.g.players[0].life, t.g.players[1].life, t.g.stack.clone()), (20, 20, stack)));
}
