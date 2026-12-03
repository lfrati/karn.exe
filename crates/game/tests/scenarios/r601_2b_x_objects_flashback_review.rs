//! Review of X objects as a cost (149c942) past r601_2b_x_objects_in_a_cost and its review: the
//! flashback costs with X objects (Conflagrate, Firecat Blitz, Flash of Insight), each exiled
//! after, and Springjack Pasture's mana ability, sacrificing X Goats. Every card is read from
//! its Oracle text.
use crate::support::*;
use game::announcement::CastRoute;
use game::state::{Answer, Choice, Decision};
use ir::mana::ManaSymbol;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Conflagrate", "Firecat Blitz", "Flash of Insight", "Springjack Pasture", "Mountain Goat", "Grizzly Bears", "Wind Drake",
        "Counterspell", "Mountain", "Plains", "Hill Giant", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts `card` from their graveyard for its flashback cost with this X, these
/// objects paying the X part, this division of damage (if any) and these targets.
fn flashback(t: &mut T, card: ObjId, x: u32, mana: &str, paying: Vec<ObjId>, division: Option<Vec<Vec<u32>>>, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let cast = paid(mana, Move::CastVia(CastRoute::Flashback, Box::new(Move::WithCosts(vec![paying], Box::new(Move::Cast { card, targets })))));
    let cast = match division { Some(d) => Move::WithDivision(d, Box::new(cast)), None => cast };
    t.g.act(0, Move::WithX(x, Box::new(cast))).map(|_| ())
}
fn order_graveyard(t: &mut T) {
    while let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() {
        t.g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}
fn exiled(t: &T, name: &str) -> bool { t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == name) }

// Rules: 702.34a, 601.2b, 601.2d, 107.3a
// Given: Conflagrate ("deals X damage divided as you choose among any number of targets.
// Flashback—{R}{R}, Discard X cards.") in player 0's graveyard, Hill Giant and Lightning Bolt
// in hand; player 1 controls Grizzly Bears.
// When: player 0 casts it for its flashback cost with X = 3, then X = 2 discarding both,
// dividing 1 to player 1 and 1 to the Bears.
// Expect: X = 3 is refused with two cards in hand; X = 2 discards both, deals 1 to each, and
// Conflagrate is exiled.
#[test]
fn r702_34a_conflagrate_flashback_discards_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Conflagrate"]).hand(0, &["Hill Giant", "Lightning Bolt"])
        .battlefield(1, &["Grizzly Bears"]).build();
    let card = t.find_in(0, Zone::Graveyard, "Conflagrate");
    let hand = t.g.players[0].hand.clone();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{R}{R}");
    let targets = vec![vec![Target::Player(1), Target::Object(bears)]];
    cite!(["601.2h"]; refused("that selection does not satisfy the cost, which asks for exactly 3 card(s): 2 chosen (601.2h, 701.9a)"): flashback(&mut t.clone(), card, 3, "RR", hand.clone(), Some(vec![vec![1, 1, 1]]), vec![vec![Target::Player(1), Target::Object(bears), Target::Player(0)]]));
    flashback(&mut t, card, 2, "RR", hand, Some(vec![vec![1, 1]]), targets).unwrap();
    order_graveyard(&mut t);
    t.pass_all();
    cite!(["601.2d"]; assert_eq!((t.g.players[1].life, t.g.obj(bears).damage), (19, 1)));
    cite!(["702.34a"]; assert!(exiled(&t, "Conflagrate")));
    t.expect().rules(["601.2b"]).zone(0, Zone::Hand, &[]).zone(0, Zone::Graveyard, &["Hill Giant", "Lightning Bolt"]).check();
}

// Rules: 702.34a, 601.2b
// Given: Firecat Blitz ("Create X 1/1 red Elemental Cat creature tokens with haste. Exile them
// at the beginning of the next end step. Flashback—{R}{R}, Sacrifice X Mountains.") in player
// 0's graveyard; player 0 controls two Mountains and a Plains.
// When: they cast it for its flashback cost with X = 2, sacrificing a Mountain and the Plains;
// then sacrificing both Mountains.
// Expect: the Plains is refused; with both Mountains, two hasty Cats are created, the Blitz is
// exiled, and the Cats are exiled at the end step.
#[test]
fn r702_34a_firecat_blitz_flashback_sacrifices_x_mountains() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Firecat Blitz"]).battlefield(0, &["Mountain", "Mountain", "Plains"]).build();
    let card = t.find_in(0, Zone::Graveyard, "Firecat Blitz");
    let mountains: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Mountain").collect();
    let plains = t.find_in_battlefield("Plains");
    t.mana(0, "{R}{R}");
    cite!(["601.2b"]; refused("Plains is not what that cost asks for or cannot pay it (701.21a, 118.3)"): flashback(&mut t.clone(), card, 2, "RR", vec![mountains[0], plains], None, vec![]));
    flashback(&mut t, card, 2, "RR", mountains, None, vec![]).unwrap();
    order_graveyard(&mut t);
    t.pass_all();
    let cats: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).token()).collect();
    cite!(["601.2b"]; assert_eq!(cats.len(), 2));
    cite!(["702.10"]; assert!(cats.iter().all(|c| t.g.has(*c, "Haste"))));
    cite!(["702.34a"]; assert!(exiled(&t, "Firecat Blitz")));
    t.to_no_combat(0, Part::End);
    t.pass_all();
    cite!(["603.7"]; assert!(cats.iter().all(|c| !t.g.battlefield.contains(c))));
    t.expect().rules(["601.2b"]).zone(0, Zone::Graveyard, &["Mountain", "Mountain"]).check();
}

// Rules: 702.34a, 601.2b, 701.20a
// Given: Flash of Insight ("Look at the top X cards of your library. Put one of them into your
// hand and the rest on the bottom of your library in any order. Flashback—{1}{U}, Exile X blue
// cards from your graveyard.") with Counterspell and Wind Drake in player 0's graveyard.
// When: they cast it for its flashback cost with X = 2, exiling Counterspell and Flash of
// Insight itself; then exiling Counterspell and Wind Drake.
// Expect: exiling itself is refused (its reminder text); with the two others, they look at two
// cards, put one into their hand, and Flash of Insight is exiled with the two.
#[test]
fn r702_34a_flash_of_insight_flashback_exiles_x_other_blue_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Flash of Insight", "Counterspell", "Wind Drake"]).build();
    let [card, counterspell, drake] = ["Flash of Insight", "Counterspell", "Wind Drake"].map(|n| t.find_in(0, Zone::Graveyard, n));
    t.mana(0, "{1}{U}");
    cite!(["601.2b"]; refused("Flash of Insight is not what that cost asks for or cannot pay it (701.13a, 118.3)"): flashback(&mut t.clone(), card, 2, "CU", vec![counterspell, card], None, vec![]));
    flashback(&mut t, card, 2, "CU", vec![counterspell, drake], None, vec![]).unwrap();
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(0, Asked::Objects { among, .. }) => { assert_eq!(among.len(), 2); t.answer(0, Answer::Objects(vec![among[0]])).unwrap(); }
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.answer(0, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    cite!(["701.20a"]; assert_eq!(t.g.players[0].hand.len(), 1));
    cite!(["702.34a"]; assert!(["Flash of Insight", "Counterspell", "Wind Drake"].iter().all(|n| exiled(&t, n))));
    t.expect().rules(["601.2b"]).zone(0, Zone::Graveyard, &[]).check();
}

// Rules: 605.1a, 605.3a, 601.2b
// Given: player 0 controls Springjack Pasture ("{T}, Sacrifice X Goats: Add X mana of any one
// color. You gain X life.") with two Mountain Goats and Grizzly Bears.
// When: they activate it with X = 2 sacrificing a Goat and the Bears; then both Goats, choosing
// red.
// Expect: the Bears are refused; with both Goats, two red mana and 2 life at once, without the
// stack (its ruling).
#[test]
fn r605_3a_springjack_pasture_sacrifices_x_goats() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Springjack Pasture", "Mountain Goat", "Mountain Goat", "Grizzly Bears"]).build();
    let pasture = t.find_in_battlefield("Springjack Pasture");
    let goats: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Mountain Goat").collect();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let activate = |x: u32, paying: Vec<ObjId>| Move::WithX(x, Box::new(Move::Activate { source: pasture, ability: 2, targets: vec![], paying: vec![paying] }));
    cite!(["601.2b"]; refused("Grizzly Bears is not what that cost asks for or cannot pay it (701.21a, 118.3)"): t.g.clone().act(0, activate(2, vec![goats[0], bears])));
    t.g.act(0, activate(2, goats)).unwrap();
    order_graveyard(&mut t);
    if let Some((0, _)) = t.g.asked().filter(|(_, a)| !matches!(a, Asked::Priority)) {
        t.g.act(0, Move::Choose(Answer::Mana(vec![ManaSymbol::Color(Color::Red); 2]))).unwrap();
    }
    order_graveyard(&mut t);
    cite!(["605.3a"]; assert!(t.g.stack.is_empty()));
    cite!(["605.1a"]; assert_eq!((t.g.players[0].pool.colors[3], t.g.players[0].life), (2, 22)));
    t.expect().rules(["601.2b"]).zone(0, Zone::Graveyard, &["Mountain Goat", "Mountain Goat"]).check();
}
