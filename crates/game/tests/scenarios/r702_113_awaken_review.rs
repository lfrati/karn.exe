//! Review of Awaken (7ae16aa): the awakened land keeps its other types and gains no color, and
//! having haste it attacks that turn (702.113a, its rulings); a copy of a spell cast for its
//! awaken cost copies that the cost was paid, and awakens the land it targets too (707.10).
//! Every card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastCost;
use game::legal::Asked;
use game::state::Decision;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Coastal Discovery", "Twincast", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn plus(t: &T, o: ObjId) -> u32 { t.g.counters(o).get("+1/+1").copied().unwrap_or(0) }

/// Player 0 casts Coastal Discovery ({3}{U}, "Draw two cards. / Awaken 4—{5}{U}") for its awaken
/// cost at this land.
fn discover(t: &mut T, land: ObjId) {
    let card = t.find_in(0, Zone::Hand, "Coastal Discovery");
    t.mana(0, "{5}{U}");
    t.g.act(0, paid("CCCCCU", Move::CastFor(CastCost::Alternative(1), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(land)]] })))).unwrap();
}

// Rules: 702.113a, 105.2c, 302.6
// Given: player 0's Forest, in their precombat main phase.
// When: player 0 casts Coastal Discovery for its awaken cost at the Forest, and it resolves.
// Expect: the Forest is a 4/4 colorless Elemental creature land still a Forest; with haste it
// can attack that turn (the rulings).
#[test]
fn r702_113a_the_awakened_forest_is_still_a_forest_colorless_and_attacks_at_once() {
    let mut t = Board::new(2).fill(10).hand(0, &["Coastal Discovery"]).battlefield(0, &["Forest"]).build();
    let forest = t.find_in_battlefield("Forest");
    t.to_no_combat(0, Part::PrecombatMain);
    discover(&mut t, forest);
    t.resolve();
    let seen = t.g.seen(forest, None);
    let subtypes: Vec<&str> = seen.subtypes.iter().map(|s| s.name()).collect();
    cite!(["702.113a"]; assert!(subtypes.contains(&"Forest") && subtypes.contains(&"Elemental"), "{subtypes:?}"));
    cite!(["702.113a"]; assert!(t.g.is_a(forest, ir::CardType::Land) && t.g.is_a(forest, ir::CardType::Creature)));
    cite!(["702.113a"]; assert_eq!((t.g.power(forest), t.g.toughness(forest), plus(&t, forest)), (Some(4), Some(4), 4)));
    cite!(["105.2c"]; assert!(seen.colors.is_empty(), "{:?}", seen.colors));
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) { break; }
        let p = t.g.decision_maker(t.g.priority);
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["702.113a", "302.6"]; assert!(t.g.clone().act(0, Move::Attack(vec![(forest, Target::Player(1))])).is_ok()));
}

// Rules: 707.10, 702.113a
// Given: player 0's two Forests; they hold Coastal Discovery and Twincast ("Copy target instant or
// sorcery spell. You may choose new targets for the copy.").
// When: player 0 casts Coastal Discovery for its awaken cost at the first Forest, then Twincast
// at it, choosing the second Forest for the copy.
// Expect: the copy's awaken cost was paid too: each Forest gets four +1/+1 counters, and player 0
// draws four cards.
#[test]
fn r707_10_a_copy_of_an_awakened_spell_awakens_too() {
    let mut t = Board::new(2).fill(10).hand(0, &["Coastal Discovery", "Twincast"]).battlefield(0, &["Forest", "Forest"]).build();
    let forests: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Forest" && t.g.controller(*o) == 0).collect();
    t.to_no_combat(0, Part::PrecombatMain);
    discover(&mut t, forests[0]);
    let spell = t.g.stack[0];
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{U}{U}").cast(0, "Twincast", vec![Tgt::Object(spell)], mana_pool("UU")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let Some((0, Asked::Retarget { original, .. })) = t.asked() else { panic!("{:?}", t.asked()) };
    cite!(["707.10"]; assert_eq!(original, vec![vec![Target::Object(forests[0])]]));
    t.g.act(0, Move::Choose(Answer::Targets(vec![vec![Target::Object(forests[1])]]))).unwrap();
    t.resolve();
    while !t.g.stack.is_empty() { t.pass_all(); }
    cite!(["707.10", "702.113a"]; assert_eq!((plus(&t, forests[0]), plus(&t, forests[1])), (4, 4)));
    // Twincast left the hand: two cards drawn by each spell
    cite!(["707.10"]; assert_eq!(t.g.players[0].hand.len(), hand - 1 + 4));
}
