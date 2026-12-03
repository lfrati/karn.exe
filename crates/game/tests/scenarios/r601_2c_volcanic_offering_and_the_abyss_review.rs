//! Review of batch 53's targets of another player's choice (7ea800a) past its builder tests,
//! with Volcanic Offering and The Abyss and their rulings, on the side that must not change: the
//! opponent may choose the very target the caster chose, "you don't control" still means the
//! caster, and The Abyss's creature can't be regenerated. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Volcanic Offering", "The Abyss", "Darksteel Myr", "Drudge Skeletons", "Grizzly Bears", "Tropical Island", "Savannah", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Volcanic Offering aiming its own two targets at `land` and `creature`; player
/// 1 is asked for the other two: what they may choose among, one list per target.
fn offering(t: &mut T, land: ObjId, creature: ObjId) -> Vec<Vec<Target>> {
    let card = t.find_in(0, Zone::Hand, "Volcanic Offering");
    t.mana(0, "{4}{R}");
    t.g.act(0, Move::Paying(mana_pool("CCCCR"), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(land)], Vec::new(), vec![Target::Object(creature)], Vec::new()] }))).unwrap();
    let Some((1, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("player 1 chooses two targets: {:?}", t.g.asked()) };
    slots.into_iter().map(|s| s.among).collect()
}

// Rules: 601.2c, 115.3
// Given: player 1 controls Tropical Island, Forest, Darksteel Myr (indestructible 0/1) and
// Grizzly Bears; player 0 controls Savannah and holds Volcanic Offering.
// When: player 0 aims at the Island and the Myr; player 1 chooses the same two.
// Expect: player 1 may choose among player 1's nonbasic land and creatures only: not the Forest
// (basic), not player 0's Savannah. The ruling: the same targets may be chosen: the Island is
// destroyed and the Myr is dealt 7 twice, 14 damage marked.
#[test]
fn r115_3_volcanic_offering_the_opponent_may_choose_the_casters_targets() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Tropical Island", "Forest", "Darksteel Myr", "Grizzly Bears"])
        .battlefield(0, &["Savannah"]).hand(0, &["Volcanic Offering"]).build();
    let [island, myr, bears] = ["Tropical Island", "Darksteel Myr", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    let among = offering(&mut t, island, myr);
    cite!(["601.2c", "115.3"]; assert_eq!(among, vec![vec![Target::Object(island)], vec![Target::Object(myr), Target::Object(bears)]]));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(island)], vec![Target::Object(myr)]])).unwrap();
    t.resolve();
    t.expect().rules(["115.3"]).zone(1, Zone::Graveyard, &["Tropical Island"]).zone(1, Zone::Battlefield, &["Darksteel Myr", "Forest", "Grizzly Bears"])
        .zone(0, Zone::Battlefield, &["Savannah"]).check();
    cite!(["115.3", "120.3"]; assert_eq!(t.g.obj(myr).damage, 14));
}

// Rules: 601.2c
// Given: as above.
// When: player 1 tries to choose player 0's Savannah, then the Forest, for the land.
// Expect: both refused.
#[test]
fn r601_2c_you_dont_control_is_the_caster() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Tropical Island", "Forest", "Darksteel Myr", "Grizzly Bears"])
        .battlefield(0, &["Savannah"]).hand(0, &["Volcanic Offering"]).build();
    let [island, myr, bears, forest, savannah] = ["Tropical Island", "Darksteel Myr", "Grizzly Bears", "Forest", "Savannah"].map(|n| t.find_in_battlefield(n));
    offering(&mut t, island, myr);
    for land in [savannah, forest] {
        cite!(["601.2c"]; refused("not targets that could be chosen"): t.g.clone().act(1, Move::ChooseTargets(vec![vec![Target::Object(land)], vec![Target::Object(bears)]])));
    }
}

// Rules: 701.19c, 603.3d
// Given: player 0 controls The Abyss; player 1 controls Drudge Skeletons ("{B}: Regenerate this
// creature.") and Darksteel Myr.
// When: player 1's upkeep: player 1 chooses the Skeletons, the only nonartifact creature, and
// regenerates them in response.
// Expect: "It can't be regenerated": the Skeletons go to the graveyard; the Myr stays.
#[test]
fn r701_19c_the_abyss_creature_cant_be_regenerated() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["The Abyss"]).battlefield(1, &["Drudge Skeletons", "Darksteel Myr"]).build();
    let skeletons = t.find_in_battlefield("Drudge Skeletons");
    t.to_no_combat(0, Part::End);
    for _ in 0..200 {
        if matches!(t.g.decision, Some(Decision::Targets { .. })) { break; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    assert_eq!((t.g.active, t.g.part), (1, Part::Upkeep));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(skeletons)]])).unwrap();
    if t.g.priority == 0 { t.g.act(0, Move::Pass).unwrap(); }
    t.mana(1, "{B}");
    t.g.act(1, paid("B", Move::Activate { source: skeletons, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    t.resolve();
    t.resolve();
    t.expect().rules(["701.19c"]).zone(1, Zone::Graveyard, &["Drudge Skeletons"]).zone(1, Zone::Battlefield, &["Darksteel Myr"]).check();
}
