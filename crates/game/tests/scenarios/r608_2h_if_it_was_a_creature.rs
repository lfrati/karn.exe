//! "When Enduring Curiosity dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)": what it was is asked of the
//! permanent as it last existed on the battlefield (608.2h, 603.10a), not of the card it is in
//! the graveyard. Every card is read from its Oracle text.
use crate::support::*;
use ir::CardType;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Enduring Curiosity", "Weatherseed Totem", "Infernal Vessel", "Slayer's Plate", "Elite Vanguard", "Raging Goblin", "Murder", "Hero's Downfall", "Disenchant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass, putting any cards into a graveyard in the order offered, until priority with an
/// empty stack.
fn settle(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 608.2h, 603.10a
// Given: player 0 controls Enduring Curiosity and holds Murder and Disenchant.
// When: player 0 destroys it with Murder, then the enchantment it returns as with Disenchant.
// Expect: the first time it was a creature, so it returns, an enchantment and not a creature;
// the second time it was not, so it stays in the graveyard.
#[test]
fn r608_2h_enduring_curiosity_returns_only_when_it_died_a_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Enduring Curiosity"])
        .hand(0, &["Murder", "Disenchant"]).build();
    let curiosity = t.find_in(0, Zone::Battlefield, "Enduring Curiosity");
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(curiosity)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    let back = t.find_in(0, Zone::Battlefield, "Enduring Curiosity");
    let types = t.g.seen(back, None).types;
    cite!(["608.2h"]; assert!(types.contains(&CardType::Enchantment) && !types.contains(&CardType::Creature)));
    t.mana(0, "{1}{W}").cast(0, "Disenchant", vec![Tgt::Object(back)], mana_pool("{1}{W}")).unwrap();
    settle(&mut t);
    cite!(["603.10a", "608.2h"]; assert!(!t.g.battlefield.iter().any(|o| t.g.controller(*o) == 0)));
    cite!(["603.10a"]; assert_eq!(t.g.players[0].graveyard.iter().filter(|o| t.g.obj(**o).chars.name == "Enduring Curiosity").count(), 1));
}

// Rules: 608.2h
// Given: player 0 controls Weatherseed Totem ("{2}{G}{G}{G}: This artifact becomes a 5/3 green
// Treefolk artifact creature with trample until end of turn. When this artifact is put into a
// graveyard from the battlefield, if it was a creature, return this card to its owner's
// hand.") and holds Disenchant and Murder.
// When: player 0 destroys it while it is not a creature; on another board, animates it and
// destroys it with Murder.
// Expect: not a creature, it stays in the graveyard; a creature, it returns to the hand.
#[test]
fn r608_2h_weatherseed_totem_returns_only_if_it_was_a_creature() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Weatherseed Totem"])
        .hand(0, &["Disenchant", "Murder"]).build();
    let mut t = board();
    let totem = t.find_in(0, Zone::Battlefield, "Weatherseed Totem");
    t.mana(0, "{1}{W}").cast(0, "Disenchant", vec![Tgt::Object(totem)], mana_pool("{1}{W}")).unwrap();
    settle(&mut t);
    cite!(["608.2h"]; assert_eq!((t.g.players[0].graveyard.len(), t.g.players[0].hand.len()), (2, 1)));
    let mut t = board();
    let totem = t.find_in(0, Zone::Battlefield, "Weatherseed Totem");
    t.mana(0, "{2}{G}{G}{G}").activate(0, "Weatherseed Totem", 1, vec![], mana_pool("{2}{G}{G}{G}")).unwrap();
    t.resolve();
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(totem)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    cite!(["608.2h"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Weatherseed Totem")));
}

// Rules: 608.2h, 603.10a
// Given: player 0 controls Infernal Vessel ("When this creature dies, if it wasn't a Demon,
// return it to the battlefield under its owner's control with two +1/+1 counters on it. It's a
// Demon in addition to its other types.") and holds Murder and Hero's Downfall.
// When: player 0 destroys it with Murder, then the Vessel that returned with Hero's Downfall.
// Expect: the first time it wasn't a Demon, so it returns a Demon with two counters; the
// second time it was one, so it stays in the graveyard.
#[test]
fn r608_2h_infernal_vessel_returns_only_when_it_died_not_a_demon() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Infernal Vessel"])
        .hand(0, &["Murder", "Hero's Downfall"]).build();
    let vessel = t.find_in(0, Zone::Battlefield, "Infernal Vessel");
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(vessel)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    let back = t.find_in(0, Zone::Battlefield, "Infernal Vessel");
    cite!(["608.2h"]; assert!(t.g.seen(back, None).subtypes.iter().any(|s| s.name() == "Demon")));
    cite!(["608.2h"]; assert_eq!(t.g.counters(Target::Object(back)).get("+1/+1").copied(), Some(2)));
    t.mana(0, "{1}{B}{B}").cast(0, "Hero's Downfall", vec![Tgt::Object(back)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    cite!(["603.10a", "608.2h"]; assert!(!t.g.battlefield.iter().any(|o| t.g.controller(*o) == 0)));
}

// Rules: 608.2h, 603.10a
// Given: player 0 controls Slayer's Plate ("Whenever equipped creature dies, if it was a
// Human, create a 1/1 white Spirit creature token with flying.") attached to Elite Vanguard
// (a Human Soldier); on another board, to Raging Goblin (a Goblin Berserker).
// When: player 0 destroys the equipped creature with Murder.
// Expect: the Human leaves a Spirit token; the Goblin doesn't.
#[test]
fn r608_2h_slayers_plate_asks_what_the_equipped_creature_was() {
    for (creature, spirits) in [("Elite Vanguard", 1), ("Raging Goblin", 0)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Slayer's Plate", creature])
            .hand(0, &["Murder"]).build();
        let (plate, it) = (t.find_in(0, Zone::Battlefield, "Slayer's Plate"), t.find_in(0, Zone::Battlefield, creature));
        assert!(t.g.attach(plate, Target::Object(it)));
        t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(it)], mana_pool("{1}{B}{B}")).unwrap();
        settle(&mut t);
        let tokens = t.g.battlefield.iter().filter(|o| t.g.seen(**o, None).subtypes.iter().any(|s| s.name() == "Spirit")).count();
        cite!(["608.2h"]; case: creature; assert_eq!(tokens, spirits));
    }
}
