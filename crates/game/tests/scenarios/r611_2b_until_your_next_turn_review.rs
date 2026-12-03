//! Review of "until your next turn" for resolved continuous effects (8472617) past the r611_2b
//! check, with real cards, on the side that must not change: an effect begun in its
//! controller's own end step outlasts that turn's cleanup; the set of objects it changes is fixed
//! as it begins, so a land or creature arriving later is untouched (611.2c); it ends as its
//! controller's next turn begins even when that is an extra turn; a base power and toughness it
//! sets still takes counters on top (613.4b–c). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Hydro-Man, Fluid Felon", "Sylvan Awakening", "Mouth of the Storm", "Sorin, Solemn Visitor", "Time Walk",
        "Azure Beastbinder", "Serra Angel", "Forest", "Plains", "Hill Giant", "Grizzly Bears", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn creature(t: &T, o: ObjId) -> bool { t.g.is_a(o, ir::CardType::Creature) }
fn land(t: &T, o: ObjId) -> bool { t.g.is_a(o, ir::CardType::Land) }

// Rules: 611.2b, 205.1a
// Given: player 0's Hydro-Man, Fluid Felon ("At the beginning of your end step, untap Hydro-Man.
// Until your next turn, he becomes a land and gains '{T}: Add {U}.' (He's not a creature during
// that time.)").
// When: player 0's end step comes, then player 1's turn, then player 0's next turn.
// Expect: begun in player 0's own turn, the effect outlasts that turn's cleanup: through player
// 1's turn he is a land and not a creature; in player 0's next turn he is a 2/2 creature again.
#[test]
fn r611_2b_begun_in_your_own_end_step_it_lasts_through_the_next_players_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PostcombatMain).battlefield(0, &["Hydro-Man, Fluid Felon"]).build();
    let hydro = t.find_in_battlefield("Hydro-Man, Fluid Felon");
    cite!(["205.1a"]; assert!(creature(&t, hydro) && !land(&t, hydro)));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2b", "205.1a"]; assert!(land(&t, hydro) && !creature(&t, hydro), "a land, not a creature, through player 1's turn"));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert!(creature(&t, hydro) && !land(&t, hydro), "a creature again in player 0's next turn"));
    cite!(["611.2b"]; assert_eq!((t.g.power(hydro), t.g.toughness(hydro)), (Some(2), Some(2))));
}

// Rules: 611.2c, 611.2b, 702.12b
// Given: player 0 has three Forests and a Plains in hand; player 1 holds Lightning Bolt.
// When: player 0 casts Sylvan Awakening ("Until your next turn, all lands you control become 2/2
// Elemental creatures with reach, indestructible, and haste. They're still lands."), then plays
// the Plains; in player 1's turn player 1 Bolts a Forest.
// Expect: the Forests are 2/2 creatures with reach and haste and still lands; the Plains,
// arriving after, is not a creature (611.2c). The Bolted Forest survives, indestructible, in
// player 1's turn. In player 0's next turn the Forests are no longer creatures.
#[test]
fn r611_2c_sylvan_awakening_skips_a_land_played_after_and_ends_in_your_next_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Forest", "Forest", "Forest"]).hand(0, &["Sylvan Awakening", "Plains"])
        .hand(1, &["Lightning Bolt"]).build();
    let forest = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Forest").unwrap();
    t.mana(0, "{2}{G}").cast(0, "Sylvan Awakening", vec![], mana_pool("CCG")).unwrap();
    t.resolve();
    let plains = t.find_in(0, Zone::Hand, "Plains");
    t.g.act(0, Move::PlayLand(plains)).unwrap();
    cite!(["611.2b"]; assert!(creature(&t, forest) && land(&t, forest), "a creature, still a land"));
    cite!(["611.2b"]; assert_eq!((t.g.power(forest), t.g.toughness(forest)), (Some(2), Some(2))));
    cite!(["611.2b"]; assert!(t.g.has(forest, "Reach") && t.g.has(forest, "Haste") && t.g.has(forest, "Indestructible")));
    cite!(["611.2c"]; assert!(!creature(&t, plains), "the Plains arrived after the effect began"));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2b"]; assert!(creature(&t, forest), "still a creature in player 1's turn"));
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(forest)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["702.12b"]; assert!(t.g.battlefield.contains(&forest), "indestructible through player 1's turn"));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert!(!creature(&t, forest) && land(&t, forest), "over as player 0's next turn begins"));
    cite!(["611.2b"]; assert_eq!(t.g.power(forest), None));
}

// Rules: 611.2c, 611.2b
// Given: player 1's Hill Giant (3/3); player 0 holds Mouth of the Storm ("When this creature
// enters, creatures your opponents control get -3/-0 until your next turn."); player 1 holds
// Grizzly Bears.
// When: Mouth of the Storm enters; in player 1's turn player 1 casts the Bears.
// Expect: the Giant is 0/3 through player 1's turn; the Bears, arriving after, are 2/2
// (611.2c); in player 0's next turn the Giant is 3/3.
#[test]
fn r611_2c_mouth_of_the_storm_skips_a_creature_cast_after() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Mouth of the Storm"]).battlefield(1, &["Hill Giant"]).hand(1, &["Grizzly Bears"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    t.mana(0, "{6}{U}").cast(0, "Mouth of the Storm", vec![], mana_pool("CCCCCCU")).unwrap();
    t.resolve();
    cite!(["611.2b"]; assert_eq!((t.g.power(giant), t.g.toughness(giant)), (Some(0), Some(3))));
    t.to_no_combat(1, Part::PrecombatMain);
    t.mana(1, "{1}{G}").cast(1, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["611.2c"]; assert_eq!((t.g.power(bears), t.g.toughness(bears)), (Some(2), Some(2)), "the Bears entered after"));
    cite!(["611.2b"]; assert_eq!(t.g.power(giant), Some(0), "still -3/-0 in player 1's turn"));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert_eq!(t.g.power(giant), Some(3)));
}

// Rules: 611.2b, 500.7, 611.2c
// Given: player 0's Sorin, Solemn Visitor (4 loyalty) and Hill Giant; player 0 holds Grizzly
// Bears and Time Walk ("Take an extra turn after this one.").
// When: Sorin's +1 ("Until your next turn, creatures you control get +1/+0 and gain lifelink.")
// resolves; player 0 casts the Bears, then Time Walk.
// Expect: the Giant is 4/3 with lifelink; the Bears, arriving after, are 2/2 without it
// (611.2c). The extra turn is player 0's next turn: as it begins the Giant is 3/3 without
// lifelink.
#[test]
fn r500_7_until_your_next_turn_ends_as_your_extra_turn_begins() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sorin, Solemn Visitor", "Hill Giant"]).counters("Sorin, Solemn Visitor", "loyalty", 4)
        .hand(0, &["Grizzly Bears", "Time Walk"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    t.activate(0, "Sorin, Solemn Visitor", 0, vec![], mana_pool("")).unwrap();
    t.resolve();
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["611.2b"]; assert!(t.g.power(giant) == Some(4) && t.g.has(giant, "Lifelink")));
    cite!(["611.2c"]; assert!(t.g.power(bears) == Some(2) && !t.g.has(bears, "Lifelink"), "the Bears entered after"));
    t.mana(0, "{1}{U}").cast(0, "Time Walk", vec![], mana_pool("CU")).unwrap();
    t.resolve();
    let turn = t.g.turn;
    t.to_no_combat(0, Part::Upkeep);
    cite!(["500.7"]; assert_eq!(t.g.turn, turn + 1, "the extra turn is the very next"));
    cite!(["611.2b"]; assert!(t.g.power(giant) == Some(3) && !t.g.has(giant, "Lifelink"), "over as player 0's extra turn begins"));
}

// Rules: 613.4b, 613.4c, 613.1f, 611.2b
// Given: player 0's Azure Beastbinder ("Whenever this creature attacks, up to one target
// artifact, creature, or planeswalker an opponent controls loses all abilities until your next
// turn. If it's a creature, it also has base power and toughness 2/2 until your next turn.");
// player 1's Serra Angel (4/4 flying, vigilance) with a +1/+1 counter.
// When: the Beastbinder attacks, targeting the Angel.
// Expect: the Angel is 3/3 (base 2/2, then its counter) without flying or vigilance, still in
// player 1's turn; in player 0's next turn it is 5/5 with flying again.
#[test]
fn r613_4c_azure_beastbinder_sets_base_2_2_under_the_counters() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Azure Beastbinder"]).battlefield(1, &["Serra Angel"]).counters("Serra Angel", "+1/+1", 1).build();
    let (binder, angel) = (t.find_in_battlefield("Azure Beastbinder"), t.find_in_battlefield("Serra Angel"));
    for _ in 0..50 {
        if matches!(t.g.decision, Some(Decision::Attackers { .. })) { break; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    t.g.act(0, Move::Attack(vec![(binder, Target::Player(1))])).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::Targets { .. }) => { t.g.act(p, Move::ChooseTargets(vec![vec![Target::Object(angel)]])).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["613.4b", "613.4c"]; assert_eq!((t.g.power(angel), t.g.toughness(angel)), (Some(3), Some(3)), "base 2/2, then the counter"));
    cite!(["613.1f"]; assert!(!t.g.has(angel, "Flying") && !t.g.has(angel, "Vigilance")));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["611.2b"]; assert!(t.g.power(angel) == Some(3) && !t.g.has(angel, "Flying"), "still in player 1's turn"));
    t.to_no_combat(0, Part::Upkeep);
    cite!(["611.2b"]; assert!(t.g.power(angel) == Some(5) && t.g.has(angel, "Flying"), "over as player 0's next turn begins"));
}
