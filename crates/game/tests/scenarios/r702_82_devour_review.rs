//! Review of Devour (5d9917c) past the r702_82 checks: two devourers entering together offer
//! neither themselves, each other, nor what enters with them, and share no sacrifice (Mycoloth's
//! rulings); a Clone entering as a copy devours; the counters are N times the number devoured for
//! devour Food 3 and devour land 3; each devoured creature's death triggers; and the devourer's own
//! entry trigger sees its counters. Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Predator Dragon", "Mycoloth", "Caldera Hellion", "Feasting Hobbit", "Famished Worldsire", "Rally the Ancestors", "Clone", "Gilded Goose",
        "Blood Artist", "Grizzly Bears", "Hill Giant", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn plus(t: &T, o: ObjId) -> u32 { t.g.counters(Target::Object(o)).get("+1/+1").copied().unwrap_or(0) }
fn named(t: &T, name: &str) -> Vec<ObjId> { t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == name).collect() }
fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }

/// Settles to an empty stack, answering the first `devours` Selects of any number (the devour
/// choices) with `pick` of what they offer, recorded in order; the graveyard order as given; any
/// other choice with nothing.
fn run(t: &mut T, devours: usize, pick: &mut dyn FnMut(&T, &[ObjId]) -> Vec<ObjId>) -> Vec<Vec<ObjId>> {
    let mut offers = Vec::new();
    for _ in 0..50 {
        match t.settle() {
            Boundary::Question(p, Asked::Select { among, min: 0, .. }) if p == 0 && offers.len() < devours => {
                let chosen = pick(t, &among);
                offers.push(sorted(among));
                t.answer(0, Answer::Objects(chosen)).unwrap();
            }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Select { .. }) => { t.answer(p, Answer::Objects(vec![])).unwrap(); }
            Boundary::Question(p, Asked::OptionalObjects { .. }) => { t.answer(p, Answer::OptionalObjects(None)).unwrap(); }
            Boundary::Question(p, Asked::Targets { .. }) => { t.g.act(p, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
            Boundary::Question(p, Asked::Order(triggered)) => { t.g.act(p, Move::Order((0..triggered.len()).collect())).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    offers
}

// Rules: 702.82a, 614.12
// Given: player 0 has Predator Dragon (devour 2), Mycoloth (devour 2) and Grizzly Bears in the
// graveyard, controls Hill Giant, and holds Rally the Ancestors ("Return each creature card with
// mana value X or less from your graveyard to the battlefield.").
// When: player 0 casts it for X = 6; the first devour asked takes the Giant.
// Expect: the first devourer is offered only the Giant: not itself, the other devourer, or the
// Bears entering with them; the second is offered nothing, the Giant already chosen (rulings).
// One of them has 2 counters, the other none; the Bears have none.
#[test]
fn r702_82a_devourers_entering_together_offer_only_what_was_there_and_share_nothing() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Predator Dragon", "Mycoloth", "Grizzly Bears"]).battlefield(0, &["Hill Giant"])
        .hand(0, &["Rally the Ancestors"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    let rally = t.find_in(0, Zone::Hand, "Rally the Ancestors");
    t.mana(0, "{6}{W}{W}");
    t.g.act(0, paid("CCCCCCWW", Move::WithX(6, Box::new(Move::Cast { card: rally, targets: vec![] })))).unwrap();
    let offers = run(&mut t, 2, &mut |_, among| among.to_vec());
    cite!(["702.82a", "614.12"]; assert_eq!(offers, vec![vec![giant]]));
    let (dragon, mycoloth, bears) = (t.find_in_battlefield("Predator Dragon"), t.find_in_battlefield("Mycoloth"), t.find_in_battlefield("Grizzly Bears"));
    let (a, b) = (plus(&t, dragon), plus(&t, mycoloth));
    cite!(["702.82a"]; assert_eq!((a.min(b), a.max(b)), (0, 2)));
    assert_eq!(plus(&t, bears), 0);
    t.expect().rules(["702.82a"]).contains(0, Zone::Graveyard, "Hill Giant").check();
}

// Rules: 707.2, 702.82a
// Given: player 0 controls Predator Dragon and Grizzly Bears and holds Clone ("You may have this
// creature enter as a copy of any creature on the battlefield.").
// When: Clone enters as a copy of the Dragon and devours the Bears.
// Expect: the copy has devour 2: offered the Dragon and the Bears, not itself; it enters with 2
// counters (6/6); the original Dragon has none.
#[test]
fn r707_2_a_clone_copying_a_devourer_devours() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Predator Dragon", "Grizzly Bears"]).hand(0, &["Clone"]).build();
    let (dragon, bears) = (t.find_in_battlefield("Predator Dragon"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("CCCU")).unwrap();
    // the first choice is what Clone copies, the second what the copy devours
    let (mut copied, mut offers) = (false, Vec::new());
    for _ in 0..20 {
        match t.settle() {
            Boundary::Question(0, Asked::Select { .. } | Asked::Objects { .. }) if !copied => { copied = true; t.answer(0, Answer::Objects(vec![dragon])).unwrap(); }
            Boundary::Question(0, Asked::Select { among, .. }) => { offers.push(sorted(among)); t.answer(0, Answer::Objects(vec![bears])).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["707.2", "702.82a"]; assert_eq!(offers, vec![sorted(vec![dragon, bears])]));
    let copy = *named(&t, "Predator Dragon").iter().find(|o| **o != dragon).expect("the Clone, a Dragon");
    cite!(["702.82a"]; assert_eq!((plus(&t, copy), t.g.power(copy)), (2, Some(6))));
    assert_eq!(plus(&t, dragon), 0, "the original devoured nothing");
    t.expect().rules(["702.82a"]).contains(0, Zone::Graveyard, "Grizzly Bears").check();
}

// Rules: 702.82c, 111.10b
// Given: player 0 controls Gilded Goose, whose entry made a Food, and holds Feasting Hobbit
// ("Devour Food 3").
// When: the Hobbit enters and devours the Food.
// Expect: only the Food is offered (the Goose is a creature, not a Food); the Hobbit enters with 3
// counters (5/5); the Goose stays.
#[test]
fn r702_82c_feasting_hobbit_devours_a_food_for_three_counters() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Gilded Goose", "Feasting Hobbit"]).build();
    t.mana(0, "{G}").cast(0, "Gilded Goose", vec![], mana_pool("G")).unwrap();
    t.resolve();
    let food = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name.starts_with("Food")).expect("the Food");
    t.mana(0, "{1}{G}").cast(0, "Feasting Hobbit", vec![], mana_pool("CG")).unwrap();
    let offers = run(&mut t, 1, &mut |_, among| among.to_vec());
    cite!(["702.82c"]; assert_eq!(offers, vec![vec![food]]));
    let hobbit = t.find_in_battlefield("Feasting Hobbit");
    cite!(["702.82c"]; assert_eq!((plus(&t, hobbit), t.g.power(hobbit)), (3, Some(5))));
    assert!(!t.g.battlefield.contains(&food));
    assert_eq!(named(&t, "Gilded Goose").len(), 1, "the Goose stays");
}

// Rules: 702.82c, 608.2h
// Given: player 0 controls three Forests and Grizzly Bears and holds Famished Worldsire ("Devour
// land 3 … When this creature enters, look at the top X cards of your library, where X is this
// creature's power.").
// When: it enters and devours two Forests.
// Expect: only the Forests are offered; it enters with 6 counters (6/6); one Forest and the Bears
// stay.
#[test]
fn r702_82c_famished_worldsire_devours_lands_three_counters_each() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Forest", "Forest", "Forest", "Grizzly Bears"]).hand(0, &["Famished Worldsire"]).build();
    let forests = named(&t, "Forest");
    t.mana(0, "{5}{G}{G}{G}").cast(0, "Famished Worldsire", vec![], mana_pool("CCCCCGGG")).unwrap();
    let offers = run(&mut t, 1, &mut |_, among| among[..2].to_vec());
    cite!(["702.82c"]; assert_eq!(offers, vec![sorted(forests)]));
    let worldsire = t.find_in_battlefield("Famished Worldsire");
    cite!(["702.82c"]; assert_eq!((plus(&t, worldsire), t.g.power(worldsire)), (6, Some(6))));
    assert_eq!((named(&t, "Forest").len(), named(&t, "Grizzly Bears").len()), (1, 1));
}

// Rules: 702.82a, 700.4, 603.10a
// Given: player 0 controls Blood Artist ("Whenever this creature or another creature dies, target
// player loses 1 life and you gain 1 life.") and two Grizzly Bears, and holds Mycoloth (devour 2).
// When: Mycoloth enters and devours both Bears; Blood Artist's triggers target player 1.
// Expect: Mycoloth has 4 counters (8/8); each Bear's death triggers: player 1 at 18, player 0 at
// 22; Blood Artist stays.
#[test]
fn r702_82a_each_devoured_creature_dies() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Blood Artist", "Grizzly Bears", "Grizzly Bears"]).hand(0, &["Mycoloth"]).build();
    let bears = named(&t, "Grizzly Bears");
    t.mana(0, "{3}{G}{G}").cast(0, "Mycoloth", vec![], mana_pool("CCCGG")).unwrap();
    run(&mut t, 1, &mut |t, among| among.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect());
    let mycoloth = t.find_in_battlefield("Mycoloth");
    cite!(["702.82a"]; assert_eq!((plus(&t, mycoloth), t.g.power(mycoloth)), (4, Some(8))));
    cite!(["700.4", "603.10a"]; assert_eq!((t.g.players[1].life, t.g.players[0].life), (18, 22)));
    assert!(bears.iter().all(|b| !t.g.battlefield.contains(b)));
    assert_eq!(named(&t, "Blood Artist").len(), 1);
}

// Rules: 702.82a, 614.12
// Given: player 0 controls Grizzly Bears and holds Caldera Hellion (3/3, devour 1; "When this
// creature enters, it deals 3 damage to each creature."); player 1 controls Hill Giant (3/3).
// When: the Hellion enters, devours the Bears, and its trigger resolves.
// Expect: it entered with its counter, 4/4, and survives the 3; the Giant dies.
#[test]
fn r702_82a_caldera_hellion_enters_with_its_counter_before_its_trigger() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Caldera Hellion"]).build();
    t.mana(0, "{3}{R}{R}").cast(0, "Caldera Hellion", vec![], mana_pool("CCCRR")).unwrap();
    run(&mut t, 1, &mut |_, among| among.to_vec());
    let hellion = t.find_in_battlefield("Caldera Hellion");
    cite!(["702.82a"]; assert_eq!((plus(&t, hellion), t.g.obj(hellion).damage), (1, 3)));
    t.expect().rules(["702.82a"]).pt("Caldera Hellion", 4, 4).contains(1, Zone::Graveyard, "Hill Giant").contains(0, Zone::Graveyard, "Grizzly Bears").check();
}
