//! Review of "each player chooses what they keep and sacrifices or discards the rest"
//! (d249935) past the r101_4 check, with the cards it runs that no test named: Balancing Act
//! counts every permanent, then cards in hand; Magus of the Balance, sacrificed to pay for it,
//! leaves its controller with no creatures, so the other player sacrifices all of theirs, and
//! with no cards in hand, discards all of theirs (its ruling); Restore Balance, cast from
//! suspend, does lands, then creatures, then cards (its ruling); Covetous Elegy keeps up to two,
//! fewer allowed, and counts its Treasures after; Planetary Annihilation keeps six lands and
//! then deals 6 to each creature. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Balancing Act", "Magus of the Balance", "Restore Balance", "Covetous Elegy", "Planetary Annihilation", "Hill Giant", "Grizzly Bears",
        "Serra Angel", "Craw Wurm", "Ornithopter", "Shock", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve until a player is asked something other than priority, or the order of cards put
/// into their graveyard at once.
fn question(t: &mut T) -> (usize, Asked) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, asked) => return (p, asked),
            other => panic!("no question: {other:?}"),
        }
    }
}

/// Resolve the rest, putting cards into a graveyard in any order.
fn finish(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => return,
            other => panic!("unexpected: {other:?}"),
        }
    }
}

fn names(t: &T, objects: &[ObjId]) -> Vec<String> {
    let mut names: Vec<_> = objects.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

fn field(t: &T, p: usize) -> Vec<String> {
    let objects: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.controller(*o) == p).collect();
    names(t, &objects)
}

fn kept(asked: &Asked) -> usize {
    match asked { Asked::Objects { count, .. } => *count, other => panic!("{other:?}") }
}

// Rules: 101.4, 608.2e, 701.21a, 701.9a
// Given: player 0 controls Plains, Island, Grizzly Bears and Hill Giant, and holds Balancing Act
// and Shock; player 1 controls Forest and Ornithopter, and holds Lightning Bolt, Shock and an
// Island.
// When: player 0 casts Balancing Act, keeps Plains and the Giant; player 1 keeps the Bolt.
// Expect: player 0 keeps two of four permanents (player 1, with two, is asked nothing); then
// player 1 keeps one card (player 0 holds one, and is asked nothing); Island and the Bears are
// sacrificed, Shock and the Island card discarded.
#[test]
fn r101_4_balancing_act_counts_every_permanent_then_cards() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Plains", "Island", "Grizzly Bears", "Hill Giant"])
        .battlefield(1, &["Forest", "Ornithopter"]).hand(0, &["Balancing Act", "Shock"]).hand(1, &["Lightning Bolt", "Shock", "Island"]).build();
    t.mana(0, "{2}{W}{W}").cast(0, "Balancing Act", vec![], mana_pool("CCWW")).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["101.4"]; assert_eq!((p, kept(&asked)), (0, 2)));
    t.choose(0, &["Plains", "Hill Giant"]).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["608.2e"]; assert_eq!((p, kept(&asked)), (1, 1)));
    let bolt = t.find_in(1, Zone::Hand, "Lightning Bolt");
    t.answer(1, Answer::Objects(vec![bolt])).unwrap();
    finish(&mut t);
    cite!(["701.21a"]; assert_eq!(field(&t, 0), ["Hill Giant", "Plains"]));
    cite!(["701.21a"]; assert_eq!(field(&t, 1), ["Forest", "Ornithopter"]));
    t.expect().rules(["701.9a", "701.21a"]).zone(0, Zone::Hand, &["Shock"]).zone(1, Zone::Hand, &["Lightning Bolt"])
        .zone(1, Zone::Graveyard, &["Shock", "Island"]).zone(0, Zone::Graveyard, &["Balancing Act", "Island", "Grizzly Bears"]).check();
}

// Rules: 602.2b, 701.21a, 701.9a
// Given: player 0 controls Magus of the Balance ("{4}{W}, {T}, Sacrifice this creature: Each
// player chooses a number of lands ... Players discard cards and sacrifice creatures the same
// way."), Plains and Island, with no cards in hand; player 1 controls Forest, Swamp, Wastes,
// Hill Giant and Grizzly Bears, and holds Shock and Lightning Bolt.
// When: player 0 activates the Magus; player 1 keeps Forest and Swamp.
// Expect: the Magus is gone before the count, so player 0 has no creatures: player 1 sacrifices
// both of theirs and, as player 0 holds no cards, discards both; only the lands are asked.
#[test]
fn r602_2b_magus_of_the_balance_sacrificed_counts_no_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Magus of the Balance", "Plains", "Island"])
        .battlefield(1, &["Forest", "Swamp", "Wastes", "Hill Giant", "Grizzly Bears"]).hand(1, &["Shock", "Lightning Bolt"]).build();
    let magus = t.find_in_battlefield("Magus of the Balance");
    t.mana(0, "{4}{W}");
    t.g.act(0, paid("CCCCW", Move::Activate { source: magus, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["101.4"]; assert_eq!((p, kept(&asked)), (1, 2)));
    t.choose(1, &["Forest", "Swamp"]).unwrap();
    finish(&mut t);
    cite!(["701.21a"]; assert_eq!(field(&t, 0), ["Island", "Plains"]));
    cite!(["701.21a"]; assert_eq!(field(&t, 1), ["Forest", "Swamp"]));
    t.expect().rules(["701.9a", "701.21a"]).zone(1, Zone::Hand, &[]).zone(1, Zone::Graveyard, &["Wastes", "Hill Giant", "Grizzly Bears", "Shock", "Lightning Bolt"])
        .zone(0, Zone::Graveyard, &["Magus of the Balance"]).check();
}

// Rules: 702.62a, 608.2e
// Given: Restore Balance ("Suspend 6—{W} / Each player chooses a number of lands ... Players
// sacrifice creatures and discard cards the same way.") is exiled with one time counter; player
// 0 controls Plains, Island, Swamp, Grizzly Bears and Hill Giant and holds Shock and Lightning
// Bolt; player 1 controls Forest, Wastes and Craw Wurm and holds Shock, Lightning Bolt and an
// Island.
// When: in player 0's next upkeep the last counter is removed and they cast it; player 0 keeps
// Plains and Island, then the Giant; player 1 keeps Shock and the Bolt.
// Expect: lands, then creatures, then cards, as its ruling orders them: player 0 is asked for
// lands, then creatures, and only then player 1 for cards (in player 0's upkeep, before their
// draw, player 0 holds two; player 1 holds four, having drawn in their turn).
#[test]
fn r608_2e_restore_balance_lands_then_creatures_then_cards() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Plains", "Island", "Swamp", "Grizzly Bears", "Hill Giant"])
        .hand(0, &["Shock", "Lightning Bolt"]).exile(0, &["Restore Balance"])
        .battlefield(1, &["Forest", "Wastes", "Craw Wurm"]).hand(1, &["Shock", "Lightning Bolt", "Island"]).build();
    let card = t.find_in(0, Zone::Exile, "Restore Balance");
    t.g.put_counters(card, "time", 1);
    let turn = t.g.turn;
    for _ in 0..300 {
        if t.g.turn != turn && matches!(t.g.decision, Some(Decision::Choose { player: 0, choice: Choice::Cast { .. } })) { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    cite!(["702.62a"]; assert_eq!(t.g.part, Part::Upkeep));
    t.g.act(0, Move::Cast { card, targets: vec![] }).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["101.4"]; assert_eq!((p, kept(&asked)), (0, 2)));
    let keep = vec![t.find_in(0, Zone::Battlefield, "Plains"), t.find_in(0, Zone::Battlefield, "Island")];
    t.answer(0, Answer::Objects(keep)).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["608.2e"]; assert_eq!((p, kept(&asked)), (0, 1)));
    t.choose(0, &["Hill Giant"]).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["608.2e"]; assert_eq!((p, kept(&asked)), (1, 2)));
    let keep = vec![t.find_in(1, Zone::Hand, "Shock"), t.find_in(1, Zone::Hand, "Lightning Bolt")];
    t.answer(1, Answer::Objects(keep)).unwrap();
    finish(&mut t);
    cite!(["701.21a"]; assert_eq!(field(&t, 0), ["Hill Giant", "Island", "Plains"]));
    cite!(["701.21a"]; assert_eq!(field(&t, 1), ["Craw Wurm", "Forest", "Wastes"]));
    t.expect().rules(["701.9a", "701.21a"]).zone(0, Zone::Graveyard, &["Swamp", "Grizzly Bears", "Restore Balance"])
        .zone(1, Zone::Hand, &["Shock", "Lightning Bolt"]).contains(1, Zone::Graveyard, "Island").check();
    // player 1 drew a card in their turn: four in hand, two discarded
    cite!(["701.9a"]; assert_eq!(t.g.players[1].graveyard.len(), 2));
}

// Rules: 101.4, 701.21a, 111.10a
// Given: player 0 controls Grizzly Bears, Hill Giant and Ornithopter and holds Covetous Elegy
// ("Each player chooses up to two creatures they control, then sacrifices the rest. Then you
// create a tapped Treasure token for each creature your opponents control."); player 1
// controls Serra Angel, Craw Wurm and Grizzly Bears.
// When: player 0 keeps only the Giant; player 1 keeps the Angel and the Wurm.
// Expect: player 0 chooses first and fewer than two is accepted; four creatures are sacrificed;
// player 0 gets two tapped Treasures, counted after the sacrifice.
#[test]
fn r101_4_covetous_elegy_up_to_two_and_treasures_after() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Hill Giant", "Ornithopter"])
        .battlefield(1, &["Serra Angel", "Craw Wurm", "Grizzly Bears"]).hand(0, &["Covetous Elegy"]).build();
    t.mana(0, "{4}{W}{B}").cast(0, "Covetous Elegy", vec![], mana_pool("CCCCWB")).unwrap();
    let (p, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(p, 0));
    t.choose(0, &["Hill Giant"]).unwrap();
    let (p, _) = question(&mut t);
    cite!(["101.4"]; assert_eq!(p, 1));
    let keep = vec![t.find_in(1, Zone::Battlefield, "Serra Angel"), t.find_in(1, Zone::Battlefield, "Craw Wurm")];
    t.answer(1, Answer::Objects(keep)).unwrap();
    finish(&mut t);
    let treasures: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name.starts_with("Treasure")).collect();
    cite!(["111.10a"]; assert_eq!(treasures.len(), 2));
    cite!(["111.10a"]; assert!(treasures.iter().all(|o| t.g.obj(*o).tapped && t.g.controller(*o) == 0)));
    cite!(["701.21a"]; assert_eq!(field(&t, 1), ["Craw Wurm", "Serra Angel"]));
    t.expect().rules(["701.21a"]).zone(0, Zone::Graveyard, &["Covetous Elegy", "Grizzly Bears", "Ornithopter"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 101.4, 701.21a, 120.3
// Given: player 0 controls seven Plains and Craw Wurm and holds Planetary Annihilation ("Each
// player chooses six lands they control, then sacrifices the rest. Planetary Annihilation
// deals 6 damage to each creature."); player 1 controls three Forests and Serra Angel.
// When: player 0 keeps six Plains.
// Expect: player 1, with three, is asked nothing; one Plains is sacrificed; both creatures die.
#[test]
fn r101_4_planetary_annihilation_keeps_six_then_deals_six() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Plains"; 7]).battlefield(0, &["Craw Wurm"])
        .battlefield(1, &["Forest", "Forest", "Forest", "Serra Angel"]).hand(0, &["Planetary Annihilation"]).build();
    t.mana(0, "{3}{R}{R}").cast(0, "Planetary Annihilation", vec![], mana_pool("CCCRR")).unwrap();
    let (p, asked) = question(&mut t);
    cite!(["101.4"]; assert_eq!((p, kept(&asked)), (0, 6)));
    let plains: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Plains").take(6).collect();
    t.answer(0, Answer::Objects(plains)).unwrap();
    finish(&mut t);
    cite!(["701.21a"]; assert_eq!(field(&t, 0), vec!["Plains"; 6]));
    cite!(["701.21a"]; assert_eq!(field(&t, 1), ["Forest", "Forest", "Forest"]));
    t.expect().rules(["120.3"]).zone(0, Zone::Graveyard, &["Planetary Annihilation", "Plains", "Craw Wurm"]).zone(1, Zone::Graveyard, &["Serra Angel"]).check();
}
