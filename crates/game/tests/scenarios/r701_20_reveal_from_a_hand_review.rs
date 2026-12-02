//! Review of cards chosen from a hand (93d7626) past the r701_20 checks: what the other player
//! sees while the revealed cards are chosen among (402.3, 701.20a); a number of cards counted as
//! the ability resolves, larger than the hand or zero (the Bala Ged Thief and Cinder Seer
//! rulings); and a count of the controller's own graveyard (Klaw). Every card is read from its
//! Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Blackmail", "Cabal Interrogator", "Bala Ged Thief", "Hagra Sharpshooter", "Klaw, Sonic Subjugator", "Cinder Seer", "Murder",
        "Lightning Bolt", "Grizzly Bears", "Serra Angel", "Hill Giant", "Shock"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }
fn hand(t: &T, p: usize, name: &str) -> ObjId { t.find_in(p, Zone::Hand, name) }

// Rules: 402.3, 701.20a, 608.2d
// Given: player 1 holds Lightning Bolt, Grizzly Bears, Serra Angel and Hill Giant; player 0 holds
// Blackmail ("Target player reveals three cards from their hand and you choose one of them.").
// When: player 0 casts it at player 1; player 1 reveals the Bolt, the Bears and the Angel.
// Expect: while player 1 chooses, player 0 sees none of their hand; while player 0 chooses, they
// see the three revealed and not the Giant kept back.
#[test]
fn r402_3_blackmail_shows_the_caster_only_the_revealed_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Blackmail"]).hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel", "Hill Giant"]).build();
    let (bolt, bears, angel, giant) = (hand(&t, 1, "Lightning Bolt"), hand(&t, 1, "Grizzly Bears"), hand(&t, 1, "Serra Angel"), hand(&t, 1, "Hill Giant"));
    t.mana(0, "{B}").cast(0, "Blackmail", vec![player(1)], mana_pool("B")).unwrap();
    let Boundary::Question(1, Asked::Objects { count: 3, .. }) = t.settle() else { panic!("player 1 chooses three: {:?}", t.asked()) };
    cite!(["402.3"]; assert!([bolt, bears, angel, giant].iter().all(|c| !t.g.sees(0, *c))));
    t.answer(1, Answer::Objects(vec![bolt, bears, angel])).unwrap();
    let Boundary::Question(0, Asked::Objects { count: 1, .. }) = t.settle() else { panic!("player 0 chooses one: {:?}", t.asked()) };
    cite!(["701.20a"]; assert!([bolt, bears, angel].iter().all(|c| t.g.sees(0, *c))));
    cite!(["402.3"]; assert!(!t.g.sees(0, giant)));
    t.answer(0, Answer::Objects(vec![bolt])).unwrap().resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Lightning Bolt"]).check();
}

// Rules: 107.3, 701.20a, 701.9b
// Given: player 0 controls Cabal Interrogator ("{X}{B}, {T}: Target player reveals X cards from
// their hand and you choose one of them. That player discards that card. Activate only as a
// sorcery."); player 1 holds Grizzly Bears and Serra Angel.
// When: player 0 activates it with X 0; on another board, with X 3.
// Expect: with X 0 nothing is revealed or discarded; with X 3 both cards are revealed without
// player 1 choosing, and player 0 chooses the Angel.
#[test]
fn r701_20a_cabal_interrogator_with_x_zero_and_x_beyond_the_hand() {
    for x in [0, 3] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Cabal Interrogator"]).hand(1, &["Grizzly Bears", "Serra Angel"]).build();
        let (source, bears, angel) = (t.find_in_battlefield("Cabal Interrogator"), hand(&t, 1, "Grizzly Bears"), hand(&t, 1, "Serra Angel"));
        let (mana, units) = if x == 0 { ("{B}", "B") } else { ("{3}{B}", "CCCB") };
        t.mana(0, mana);
        t.g.act(0, paid(units, Move::WithX(x, Box::new(Move::Activate { source, ability: 0, targets: vec![vec![Target::Player(1)]], paying: vec![] })))).unwrap();
        let boundary = t.settle();
        if x == 0 {
            cite!(["107.3", "609.3"]; assert!(matches!(boundary, Boundary::Priority(_)), "{boundary:?}"));
            t.expect().rules(["609.3"]).zone(1, Zone::Hand, &["Grizzly Bears", "Serra Angel"]).check();
        } else {
            let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = boundary else { panic!("player 0 chooses one: {boundary:?}") };
            cite!(["701.20a"]; assert_eq!(sorted(among), sorted(vec![bears, angel])));
            t.answer(0, Answer::Objects(vec![angel])).unwrap().resolve();
            t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Serra Angel"]).zone(1, Zone::Hand, &["Grizzly Bears"]).check();
        }
    }
}

// Rules: 608.2h, 701.20a
// Given: player 0 controls Hagra Sharpshooter (an Ally) and holds Bala Ged Thief ("Whenever this
// creature or another Ally you control enters, target player reveals a number of cards from their
// hand equal to the number of Allies you control."); player 1 holds Murder, Lightning Bolt,
// Grizzly Bears and Serra Angel.
// When: the Thief enters and its trigger targets player 1; player 1 murders the Sharpshooter in
// response.
// Expect: the Allies are counted as it resolves (its ruling): one; player 1 reveals one card.
#[test]
fn r608_2h_bala_ged_thief_counts_allies_as_it_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Bala Ged Thief"]).battlefield(0, &["Hagra Sharpshooter"])
        .hand(1, &["Murder", "Lightning Bolt", "Grizzly Bears", "Serra Angel"]).build();
    let sharpshooter = t.find_in_battlefield("Hagra Sharpshooter");
    t.mana(0, "{3}{B}").cast(0, "Bala Ged Thief", vec![], mana_pool("CCCB")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("the trigger's target: {:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    let murder = hand(&t, 1, "Murder");
    t.mana(1, "{1}{B}{B}");
    t.g.act(1, paid("CBB", Move::Cast { card: murder, targets: vec![vec![Target::Object(sharpshooter)]] })).unwrap();
    let boundary = t.settle();
    let Boundary::Question(1, Asked::Objects { count, .. }) = boundary else { panic!("player 1 chooses: {boundary:?}") };
    cite!(["608.2h"]; assert_eq!(count, 1));
    let bolt = hand(&t, 1, "Lightning Bolt");
    t.answer(1, Answer::Objects(vec![bolt])).unwrap();
    if let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() {
        cite!(["701.20a"]; assert_eq!(among, vec![bolt]));
        t.answer(0, Answer::Objects(vec![bolt])).unwrap();
    }
    t.resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Murder", "Lightning Bolt"]).check();
}

// Rules: 701.20a, 109.5
// Given: player 0 holds Klaw, Sonic Subjugator ("target player reveals a number of cards from their
// hand equal to one plus the number of creature cards in your graveyard") with Grizzly Bears in
// their graveyard; player 1 has Hill Giant and Serra Angel in theirs, and holds Lightning Bolt,
// Grizzly Bears, Serra Angel and Shock.
// When: Klaw enters and its trigger targets player 1.
// Expect: "your graveyard" is player 0's: player 1 reveals two cards.
#[test]
fn r109_5_klaw_counts_its_controllers_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Klaw, Sonic Subjugator"]).graveyard(0, &["Grizzly Bears"])
        .graveyard(1, &["Hill Giant", "Serra Angel"]).hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel", "Shock"]).build();
    t.mana(0, "{2}{B}").cast(0, "Klaw, Sonic Subjugator", vec![], mana_pool("CCB")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("the trigger's target: {:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    let Boundary::Question(1, Asked::Objects { count, .. }) = t.settle() else { panic!("player 1 chooses: {:?}", t.asked()) };
    cite!(["109.5", "701.20a"]; assert_eq!(count, 2));
}

// Rules: 701.20a, 107.3
// Given: player 0 controls Cinder Seer ("{2}{R}, {T}: Reveal any number of red cards in your hand.
// This creature deals X damage to any target, where X is the number of cards revealed this way.")
// and holds Lightning Bolt and Shock.
// When: player 0 activates it at player 1, revealing none; on another board, both.
// Expect: none deals 0 (its ruling): 20; both deal 2: 18; the cards revealed stay in the hand, and
// player 0 is dealt nothing.
#[test]
fn r701_20a_cinder_seer_deals_as_many_as_it_reveals_even_none() {
    for reveal in [false, true] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Cinder Seer"]).hand(0, &["Lightning Bolt", "Shock"]).build();
        let source = t.find_in_battlefield("Cinder Seer");
        t.mana(0, "{2}{R}");
        t.g.act(0, paid("CCR", Move::Activate { source, ability: 0, targets: vec![vec![Target::Player(1)]], paying: vec![] })).unwrap();
        let Boundary::Question(0, Asked::Select { among, .. }) = t.settle() else { panic!("player 0 chooses: {:?}", t.asked()) };
        t.answer(0, Answer::Objects(if reveal { among } else { vec![] })).unwrap().resolve();
        cite!(["701.20a", "107.3"]; case: reveal; assert_eq!(t.g.players[1].life, if reveal { 18 } else { 20 }));
        cite!(["701.20a"]; case: reveal; assert_eq!((t.g.players[0].hand.len(), t.g.players[0].life), (2, 20)));
    }
}
