//! Review of "a card from your hand or graveyard" (58107e6) past the r608_2d checks: Dakkon's −6
//! and Kastral's first mode offer only the cards of both zones that fit, and the one chosen is
//! put with what the text gives it; Swift Warkite's creature from the graveyard returns to the
//! hand, not where it came from. Each test also asserts what must not move. Every card is read
//! from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Dakkon, Shadow Slayer", "Kastral, the Windcrested", "Swift Warkite", "Suntail Hawk", "Birds of Paradise", "Sol Ring", "Ornithopter",
        "Raging Goblin", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }
fn in_zone(t: &T, p: usize, zone: Zone, name: &str) -> usize {
    let cards = match zone { Zone::Hand => &t.g.players[p].hand, Zone::Graveyard => &t.g.players[p].graveyard, _ => &t.g.battlefield };
    cards.iter().filter(|o| t.g.obj(**o).chars.name == name).count()
}

// Rules: 608.2d, 606.6, 400.7
// Given: player 0 controls Dakkon, Shadow Slayer with 6 loyalty ("−6: You may put an artifact card
// from your hand or graveyard onto the battlefield."), holds Sol Ring and Grizzly Bears, and has
// Ornithopter and Hill Giant in the graveyard.
// When: player 0 activates the −6 and chooses the Ornithopter.
// Expect: only Sol Ring and the Ornithopter are offered; the Ornithopter enters; Sol Ring, the
// Bears and the Giant stay where they were; Dakkon, at 0 loyalty, goes to the graveyard.
#[test]
fn r608_2d_dakkon_offers_an_artifact_card_of_either_zone_only() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Dakkon, Shadow Slayer"]).counters("Dakkon, Shadow Slayer", "loyalty", 6)
        .hand(0, &["Sol Ring", "Grizzly Bears"]).graveyard(0, &["Ornithopter", "Hill Giant"]).build();
    let dakkon = t.find_in_battlefield("Dakkon, Shadow Slayer");
    let (ring, thopter) = (t.find_in(0, Zone::Hand, "Sol Ring"), t.find_in(0, Zone::Graveyard, "Ornithopter"));
    let minus_six = t.g.abilities(dakkon).iter().enumerate().filter(|(_, a)| matches!(&***a, ir::Ability::Activated { .. })).nth(2).expect("−6").0;
    t.g.act(0, Move::Activate { source: dakkon, ability: minus_six, targets: vec![], paying: vec![] }).unwrap();
    let Boundary::Question(0, Asked::OptionalObjects { among, count: 1, .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    cite!(["608.2d"]; assert_eq!(sorted(among), sorted(vec![ring, thopter])));
    t.answer(0, Answer::OptionalObjects(Some(vec![thopter]))).unwrap().resolve();
    cite!(["608.2d"]; assert_eq!(in_zone(&t, 0, Zone::Battlefield, "Ornithopter"), 1));
    t.expect().rules(["608.2d", "306.9"]).contains(0, Zone::Hand, "Sol Ring").contains(0, Zone::Hand, "Grizzly Bears")
        .contains(0, Zone::Graveyard, "Hill Giant").contains(0, Zone::Graveyard, "Dakkon, Shadow Slayer").check();
    assert_eq!(in_zone(&t, 0, Zone::Graveyard, "Ornithopter"), 0, "the Ornithopter left the graveyard");
}

// Rules: 608.2d, 700.2, 122.1h
// Given: player 0 controls Kastral, the Windcrested ("Whenever one or more Birds you control deal
// combat damage to a player, choose one — • You may put a Bird creature card from your hand or
// graveyard onto the battlefield with a finality counter on it. …") and Suntail Hawk (a Bird),
// holds Grizzly Bears, and has Birds of Paradise and Hill Giant in the graveyard.
// When: the Hawk attacks player 1 unblocked; player 0 chooses the first mode and the Birds.
// Expect: only the Birds are offered; they enter with a finality counter; the Bears stay in the
// hand and the Giant in the graveyard; player 1 is at 19.
#[test]
fn r608_2d_kastral_puts_a_bird_from_the_graveyard_with_a_finality_counter() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Kastral, the Windcrested", "Suntail Hawk"]).hand(0, &["Grizzly Bears"])
        .graveyard(0, &["Birds of Paradise", "Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let hawk = t.find_in_battlefield("Suntail Hawk");
    let birds = t.find_in(0, Zone::Graveyard, "Birds of Paradise");
    t.pass_all();
    let mut offered = None;
    for _ in 0..200 {
        match t.asked() {
            Some((0, Asked::Attackers(_))) => { t.g.act(0, Move::Attack(vec![(hawk, Target::Player(1))])).unwrap(); }
            Some((0, Asked::Modes { .. })) => { t.g.act(0, Move::Modes(vec![0], Box::new(Move::ChooseTargets(vec![])))).unwrap(); }
            Some((0, Asked::OptionalObjects { among, .. })) => {
                offered = Some(among);
                t.answer(0, Answer::OptionalObjects(Some(vec![birds]))).unwrap();
                t.resolve();
                break;
            }
            Some((_, Asked::Priority)) | None => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
            Some((p, other)) => panic!("player {p}: {other:?}"),
        }
    }
    cite!(["608.2d"]; assert_eq!(offered, Some(vec![birds])));
    let on = t.find_in_battlefield("Birds of Paradise");
    cite!(["122.1h"]; assert_eq!(t.g.counters(Target::Object(on)).get("finality").copied(), Some(1)));
    t.expect().rules(["608.2d"]).contains(0, Zone::Hand, "Grizzly Bears").contains(0, Zone::Graveyard, "Hill Giant").life(1, 19).check();
    assert!(t.g.counters(Target::Object(hawk)).is_empty(), "the Hawk gets nothing");
}

// Rules: 603.7, 400.7
// Given: player 0 holds Swift Warkite and Grizzly Bears and has Raging Goblin in the graveyard.
// When: the Warkite enters, player 0 puts the Goblin from the graveyard, and the turn reaches its
// end step.
// Expect: the Goblin returns to the hand ("Return it to your hand"), not to the graveyard; the
// Warkite stays, and the Bears stay in the hand.
#[test]
fn r603_7_swift_warkites_creature_from_the_graveyard_returns_to_the_hand() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Swift Warkite", "Grizzly Bears"]).graveyard(0, &["Raging Goblin"]).build();
    let goblin = t.find_in(0, Zone::Graveyard, "Raging Goblin");
    t.mana(0, "{4}{B}{R}").cast(0, "Swift Warkite", vec![], mana_pool("{4}{B}{R}")).unwrap();
    let Boundary::Question(0, Asked::OptionalObjects { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.answer(0, Answer::OptionalObjects(Some(vec![goblin]))).unwrap().resolve();
    assert_eq!(in_zone(&t, 0, Zone::Battlefield, "Raging Goblin"), 1);
    t.to_no_combat(0, Part::End);
    cite!(["603.7"]; assert_eq!((in_zone(&t, 0, Zone::Hand, "Raging Goblin"), in_zone(&t, 0, Zone::Graveyard, "Raging Goblin")), (1, 0)));
    t.expect().rules(["603.7"]).contains(0, Zone::Battlefield, "Swift Warkite").contains(0, Zone::Hand, "Grizzly Bears").check();
}
