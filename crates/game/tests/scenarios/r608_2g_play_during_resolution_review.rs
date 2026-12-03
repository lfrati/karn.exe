//! Review of "play the exiled card as the effect is applied" (fa5dda3) past the r608_2g check,
//! with real cards, on the side that must not change: the condition before "you may play" is
//! still tested as the effect is applied, after what comes before it in the same ability, and
//! a card not offered stays exiled face down: Fight Rigging without a creature of power 7,
//! Cemetery Tampering at nineteen cards and twenty, Windbrisk Heights after two attackers and
//! three. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Fight Rigging", "Cemetery Tampering", "Windbrisk Heights", "Hill Giant", "Grizzly Bears", "Forest", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn offered(t: &mut T) -> Option<Vec<ObjId>> {
    match t.g.asked() { Some((0, Asked::Cast { cards })) => Some(cards), _ => None }
}
/// The hideaway of the card just cast or played: exile `hidden` from among the top cards.
fn hide(t: &mut T, hidden: &str) -> ObjId {
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to hide") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == hidden).unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    t.resolve();
    // exiled, it is a new object (400.7)
    *t.g.exile.first().expect("the hidden card")
}

// Rules: 603.4, 608.2c, 406.3
// Given: player 0's Fight Rigging hid Lightning Bolt; player 0's only creature is Hill Giant
// (3/3).
// When: player 0's beginning of combat: "put a +1/+1 counter on target creature you control.
// Then if you control a creature with power 7 or greater, you may play the exiled card without
// paying its mana cost."
// Expect: the Giant gets the counter, at power 4: the Bolt is not offered and stays exiled
// face down.
#[test]
fn r608_2c_fight_rigging_offers_nothing_below_power_7() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Hill Giant"]).hand(0, &["Fight Rigging"])
        .library(0, &["Lightning Bolt", "Memnite", "Ornithopter", "Shock", "Plains"]).build();
    t.mana(0, "{2}{G}").cast(0, "Fight Rigging", vec![], mana_pool("CCG")).unwrap();
    let bolt = hide(&mut t, "Lightning Bolt");
    let giant = t.find_in_battlefield("Hill Giant");
    t.pass_all();
    for _ in 0..10 {
        match t.g.asked() {
            Some((0, Asked::Targets { .. })) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(giant)]])).unwrap(); break }
            Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
            other => panic!("unexpected {other:?}"),
        };
    }
    let _ = t.settle();
    cite!(["608.2c"]; assert_eq!(t.g.power(giant), Some(4), "the counter is put on"));
    cite!(["608.2c"]; assert_eq!(offered(&mut t), None, "no creature of power 7"));
    cite!(["406.3"]; assert!(t.g.exile.contains(&bolt) && t.g.hidden(bolt).is_some()));
}

/// Player 0's Cemetery Tampering hid a Forest; `cards` cards in player 0's graveyard; on to
/// player 0's next upkeep, milling three: "Then if there are twenty or more cards in your
/// graveyard, you may play the exiled card without paying its mana cost."
fn tampering(cards: usize) -> (T, ObjId) {
    let yard = vec!["Grizzly Bears"; cards];
    let mut t = Board::new(2).fill(12).graveyard(0, &yard).hand(0, &["Cemetery Tampering"])
        .library(0, &["Forest", "Memnite", "Ornithopter", "Shock", "Plains"]).build();
    t.mana(0, "{2}{B}").cast(0, "Cemetery Tampering", vec![], mana_pool("CCB")).unwrap();
    let forest = hide(&mut t, "Forest");
    t.to_no_combat(1, Part::End);
    for _ in 0..50 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.answer(0, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(0, Asked::Cast { .. }) => break,
            Boundary::Priority(_) if t.g.active == 0 && t.g.part != Part::Upkeep => break,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    (t, forest)
}

// Rules: 305.2a, 608.2c
// Given: player 0's Cemetery Tampering hid a Forest; 17 cards in player 0's graveyard.
// When: player 0's upkeep: they mill three, to twenty.
// Expect: the Forest is offered and played in the upkeep, the land player 0 played this turn.
#[test]
fn r305_2a_cemetery_tampering_at_twenty_plays_the_land_in_the_upkeep() {
    let (mut t, forest) = tampering(17);
    cite!(["608.2c"]; assert_eq!(t.g.players[0].graveyard.len(), 20));
    cite!(["608.2c"]; assert_eq!(offered(&mut t), Some(vec![forest])));
    cite!(["305.2a"]; ok: t.g.act(0, Move::PlayLand(forest)));
    let _ = t.settle();
    cite!(["305.2a"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Forest") && t.g.players[0].land_played));
    cite!(["305.2a"]; assert_eq!(t.g.part, Part::Upkeep));
}

// Rules: 608.2c, 406.3
// Given: as above, with 16 cards in player 0's graveyard.
// When: player 0's upkeep: they mill three, to nineteen.
// Expect: nothing is offered; the Forest stays exiled face down.
#[test]
fn r608_2c_cemetery_tampering_at_nineteen_offers_nothing() {
    let (mut t, forest) = tampering(16);
    cite!(["608.2c"]; assert_eq!(t.g.players[0].graveyard.len(), 19));
    cite!(["608.2c"]; assert_eq!(offered(&mut t), None));
    cite!(["406.3"]; assert!(t.g.exile.contains(&forest) && t.g.hidden(forest).is_some()));
}

/// Player 0's Windbrisk Heights, played the turn before, hid Lightning Bolt; in player 0's turn
/// these many of their Grizzly Bears attack, unblocked; in the second main phase they activate
/// "{W}, {T}: You may play the exiled card without paying its mana cost if you attacked with
/// three or more creatures this turn."
fn windbrisk(attackers: usize) -> (T, ObjId) {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).hand(0, &["Windbrisk Heights"])
        .library(0, &["Lightning Bolt", "Memnite", "Ornithopter", "Plains"]).build();
    let heights = t.find_in(0, Zone::Hand, "Windbrisk Heights");
    t.g.act(0, Move::PlayLand(heights)).unwrap();
    let bolt = hide(&mut t, "Lightning Bolt");
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    for _ in 0..50 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { break; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").take(attackers).collect();
    t.g.act(0, Move::Attack(bears.iter().map(|b| (*b, Target::Player(1))).collect())).unwrap();
    t.to_no_combat(0, Part::PostcombatMain);
    t.mana(0, "{W}").activate(0, "Windbrisk Heights", 3, vec![], mana_pool("W")).unwrap();
    let _ = t.settle();
    (t, bolt)
}

// Rules: 608.2c, 608.2g
// Given: player 0's Windbrisk Heights hid Lightning Bolt.
// When: three Bears attacked this turn; player 0 activates its last ability.
// Expect: the Bolt is offered and cast without paying its mana cost: player 1, at 14 after
// combat, goes to 11.
#[test]
fn r608_2g_windbrisk_heights_after_three_attackers_casts_the_bolt() {
    let (mut t, bolt) = windbrisk(3);
    cite!(["608.2c"]; assert_eq!(offered(&mut t), Some(vec![bolt])));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 11));
}

// Rules: 608.2c, 406.3
// Given: as above.
// When: only two Bears attacked this turn.
// Expect: nothing is offered; the Bolt stays exiled face down.
#[test]
fn r608_2c_windbrisk_heights_after_two_attackers_offers_nothing() {
    let (mut t, bolt) = windbrisk(2);
    cite!(["608.2c"]; assert_eq!(t.g.players[1].life, 16));
    cite!(["608.2c"]; assert_eq!(offered(&mut t), None));
    cite!(["406.3"]; assert!(t.g.exile.contains(&bolt) && t.g.hidden(bolt).is_some()));
}
