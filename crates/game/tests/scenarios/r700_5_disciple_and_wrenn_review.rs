//! Review of two cards batch 25 newly runs where two lanes' work met: Disciple of Phenax (devotion,
//! 700.5, and cards revealed from a hand, 701.20a) and Wrenn and Seven (its four loyalty
//! abilities, its Treefolk's defining power and toughness, 604.3, and its emblem, 114). Every
//! card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Disciple of Phenax", "Rakdos Cackler", "Wrenn and Seven", "Grizzly Bears", "Lightning Bolt", "Serra Angel", "Hill Giant",
        "Forest", "Island", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }
/// The Disciple resolves, and its enters trigger targets player 1 (603.3d).
fn target_player_1(t: &mut T) {
    t.pass_all();
    let Some((0, Asked::Targets { .. })) = t.asked() else { panic!("expected the trigger's target: {:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
}
fn loyalty(t: &T, name: &str) -> u32 { let o = t.find_in_battlefield(name); t.g.obj(o).counters.get("loyalty").copied().unwrap_or(0) }

// Rules: 700.5, 701.20a, 608.2c
// Given: player 0 controls Rakdos Cackler ({B/R}); player 1 holds Lightning Bolt, Grizzly Bears,
// Serra Angel and Hill Giant.
// When: player 0 casts Disciple of Phenax ({2}{B}{B}: "When this creature enters, target player
// reveals a number of cards from their hand equal to your devotion to black. You choose one of
// them. That player discards that card.") at player 1.
// Expect: devotion to black is 3, the hybrid {B/R} counting (its ruling): player 1 chooses three
// to reveal; player 0 chooses one of those three, which player 1 discards.
#[test]
fn r700_5_disciple_of_phenax_reveals_as_many_as_the_devotion_with_a_hybrid_symbol() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Disciple of Phenax"]).battlefield(0, &["Rakdos Cackler"])
        .hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel", "Hill Giant"]).build();
    let hand = t.g.players[1].hand.clone();
    t.mana(0, "{2}{B}{B}").cast(0, "Disciple of Phenax", vec![], mana_pool("CCBB")).unwrap();
    target_player_1(&mut t);
    t.pass_all();
    let Some((1, Asked::Objects { among, count, .. })) = t.asked() else { panic!("expected player 1 to choose: {:?}", t.asked()) };
    cite!(["700.5", "701.20a"]; assert_eq!(count, 3));
    assert_eq!(sorted(among), sorted(hand));
    let (bolt, bears, angel) = (t.find_in(1, Zone::Hand, "Lightning Bolt"), t.find_in(1, Zone::Hand, "Grizzly Bears"), t.find_in(1, Zone::Hand, "Serra Angel"));
    t.g.act(1, Move::Choose(Answer::Objects(vec![bolt, bears, angel]))).unwrap();
    let Some((0, Asked::Objects { among, count: 1, .. })) = t.asked() else { panic!("expected player 0 to choose one: {:?}", t.asked()) };
    cite!(["608.2c"]; assert_eq!(sorted(among), sorted(vec![bolt, bears, angel])));
    t.g.act(0, Move::Choose(Answer::Objects(vec![angel]))).unwrap();
    t.resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Serra Angel"]).zone(1, Zone::Hand, &["Lightning Bolt", "Grizzly Bears", "Hill Giant"]).check();
}

// Rules: 700.5, 608.2h
// Given: player 1 holds three cards; player 0 controls no other black permanent.
// When: player 0 casts Disciple of Phenax at player 1.
// Expect: the devotion is counted as the ability resolves, the Disciple on the battlefield giving
// its {B}{B} (its ruling): player 1 reveals two.
#[test]
fn r700_5_disciple_alone_counts_its_own_two_black_symbols() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Disciple of Phenax"]).hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel"]).build();
    t.mana(0, "{2}{B}{B}").cast(0, "Disciple of Phenax", vec![], mana_pool("CCBB")).unwrap();
    target_player_1(&mut t);
    t.pass_all();
    let Some((1, Asked::Objects { count, .. })) = t.asked() else { panic!("expected player 1 to choose: {:?}", t.asked()) };
    cite!(["700.5"]; assert_eq!(count, 2));
}

// Rules: 606.3, 701.20a
// Given: player 0's Wrenn and Seven with 5 loyalty; their library's top four: Forest, Grizzly
// Bears, Island, Lightning Bolt.
// When: player 0 activates its +1 ("Reveal the top four cards of your library. Put all land
// cards revealed this way into your hand and the rest into your graveyard.").
// Expect: Forest and Island to the hand, the Bears and the Bolt to the graveyard; 6 loyalty.
#[test]
fn r606_3_wrenn_plus_one_puts_the_lands_into_the_hand_and_the_rest_into_the_graveyard() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Wrenn and Seven"]).counters("Wrenn and Seven", "loyalty", 5)
        .library(0, &["Forest", "Grizzly Bears", "Island", "Lightning Bolt", "Hill Giant"]).build();
    t.activate(0, "Wrenn and Seven", 0, vec![], mana_pool("")).unwrap();
    cite!(["606.4"]; assert_eq!(loyalty(&t, "Wrenn and Seven"), 6));
    t.pass_all();
    let Some((0, Asked::OrderCards { cards, .. })) = t.asked() else { panic!("expected the graveyard order: {:?}", t.asked()) };
    t.g.act(0, Move::Choose(Answer::Objects(cards))).unwrap();
    t.resolve();
    t.expect().rules(["701.20a"]).zone(0, Zone::Hand, &["Forest", "Island"]).zone(0, Zone::Graveyard, &["Grizzly Bears", "Lightning Bolt"])
        .zone(0, Zone::Library, &["Hill Giant"]).check();
}

// Rules: 608.2d, 305.2, 305.4
// Given: player 0's Wrenn and Seven with 5 loyalty; their hand: Forest, Island, Forest and
// Grizzly Bears.
// When: player 0 activates its 0 ("Put any number of land cards from your hand onto the
// battlefield tapped."), choosing Forest and Island.
// Expect: the Bears can't be chosen; the two lands enter tapped; this is no land played, so player
// 0 may still play the other Forest that turn (305.4); 5 loyalty.
#[test]
fn r305_4_wrenn_zero_puts_lands_tapped_and_is_not_the_land_played() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Wrenn and Seven"]).counters("Wrenn and Seven", "loyalty", 5)
        .hand(0, &["Forest", "Island", "Forest", "Grizzly Bears"]).build();
    t.activate(0, "Wrenn and Seven", 1, vec![], mana_pool("")).unwrap();
    cite!(["606.4"]; assert_eq!(loyalty(&t, "Wrenn and Seven"), 5));
    t.pass_all();
    let Some((0, Asked::Select { among, min: 0, max: 3 })) = t.asked() else { panic!("expected player 0 to choose any number: {:?}", t.asked()) };
    let hand = t.g.players[0].hand.clone();
    let named = |t: &T, n: &str| hand.iter().copied().filter(|o| t.g.obj(*o).chars.name == n).collect::<Vec<_>>();
    let (forests, island, bears) = (named(&t, "Forest"), named(&t, "Island")[0], named(&t, "Grizzly Bears")[0]);
    cite!(["608.2d"]; assert!(!among.contains(&bears)));
    cite!(["608.2d"]; refused("a chosen object is not among the offered objects (608.2d)"): t.g.clone().act(0, Move::Choose(Answer::Objects(vec![forests[0], bears]))));
    t.g.act(0, Move::Choose(Answer::Objects(vec![forests[0], island]))).unwrap();
    t.resolve();
    t.expect().rules(["608.2d"]).zone(0, Zone::Hand, &["Forest", "Grizzly Bears"]).tapped("Island", true).check();
    let lands: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.is_a(*o, ir::CardType::Land)).collect();
    cite!(["608.2d"]; assert!(lands.len() == 2 && lands.iter().all(|o| t.g.obj(*o).tapped)));
    cite!(["305.2", "305.4"]; assert!(t.g.act(0, Move::PlayLand(forests[1])).is_ok()));
}

// Rules: 604.3, 111.4, 702.17
// Given: player 0's Wrenn and Seven with 5 loyalty and three Forests.
// When: player 0 activates its −3 ("Create a green Treefolk creature token with reach and "This
// token's power and toughness are each equal to the number of lands you control.""), then plays a
// fourth land.
// Expect: a 3/3 green Treefolk with reach, then 4/4; Wrenn has 2 loyalty.
#[test]
fn r604_3_wrenn_minus_three_makes_a_treefolk_as_big_as_the_lands() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Wrenn and Seven", "Forest", "Forest", "Forest"])
        .counters("Wrenn and Seven", "loyalty", 5).hand(0, &["Island"]).build();
    t.activate(0, "Wrenn and Seven", 2, vec![], mana_pool("")).unwrap();
    cite!(["606.4"]; assert_eq!(loyalty(&t, "Wrenn and Seven"), 2));
    t.resolve();
    let tree = t.find_in_battlefield("Treefolk Token");
    let seen = t.g.seen(tree, None);
    cite!(["111.4"]; assert!(seen.colors == vec![ir::Color::Green] && t.g.is_a(tree, ir::CardType::Creature)));
    cite!(["702.17"]; assert!(t.g.has(tree, "Reach")));
    cite!(["604.3"]; assert_eq!((t.g.power(tree), t.g.toughness(tree)), (Some(3), Some(3))));
    let island = t.find_in(0, Zone::Hand, "Island");
    t.g.act(0, Move::PlayLand(island)).unwrap();
    cite!(["604.3"]; assert_eq!((t.g.power(tree), t.g.toughness(tree)), (Some(4), Some(4))));
}

// Rules: 114.1, 114.4, 704.5i, 402.2
// Given: player 0's Wrenn and Seven with 8 loyalty; in their graveyard Forest, Grizzly Bears,
// Ornithopter and Lightning Bolt.
// When: player 0 activates its −8 ("Return all permanent cards from your graveyard to your hand.
// You get an emblem with "You have no maximum hand size."").
// Expect: Wrenn, at 0 loyalty, is put into the graveyard before the ability resolves (704.5i), so
// it returns too; the Bolt stays; player 0 has no maximum hand size.
#[test]
fn r114_4_wrenn_minus_eight_returns_itself_and_gives_an_emblem() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Wrenn and Seven"]).counters("Wrenn and Seven", "loyalty", 8)
        .graveyard(0, &["Forest", "Grizzly Bears", "Ornithopter", "Lightning Bolt"]).build();
    t.activate(0, "Wrenn and Seven", 3, vec![], mana_pool("")).unwrap();
    t.resolve();
    t.expect().rules(["704.5i", "400.7"]).zone(0, Zone::Hand, &["Forest", "Grizzly Bears", "Ornithopter", "Wrenn and Seven"])
        .zone(0, Zone::Graveyard, &["Lightning Bolt"]).check();
    cite!(["114.4", "402.2"]; assert_eq!(t.g.maximum_hand_size(0), None));
    assert_eq!(t.g.maximum_hand_size(1), Some(7));
}
