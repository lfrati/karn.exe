//! "Reveal any number of white cards in your hand", "target player reveals three cards from
//! their hand and you choose one of them", "put any number of creature cards from your hand
//! onto the battlefield": cards of a hand, chosen as the instruction is followed by the player
//! whose hand it is (608.2d), unseen by the others until revealed (402.3, 701.20a). "Revealed
//! this way" counts them; "one of them" chooses among them where they are.
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{Event, Move, ObjId, Zone};
use ir::Part;

fn cast(t: &mut T, name: &str, targets: Vec<Tgt>, mana: &str) -> Boundary {
    t.mana(0, mana).cast(0, name, targets, mana_pool(mana)).unwrap();
    t.settle()
}

/// What `player` is asked to choose a subset of.
fn subset(boundary: Boundary, player: usize) -> (Vec<ObjId>, usize) {
    match boundary {
        Boundary::Question(p, Asked::Select { among, min: 0, max }) if p == player => (among, max),
        other => panic!("expected player {player} to choose any number: {other:?}"),
    }
}

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }

#[test]
fn r701_20a_any_number_of_white_cards_revealed_this_way_are_counted() {
    for reveal in [2, 1, 0] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Scent of Jasmine", "Savannah Lions", "Serra Angel", "Grizzly Bears"]).build();
        let (lions, angel) = (t.find_in(0, Zone::Hand, "Savannah Lions"), t.find_in(0, Zone::Hand, "Serra Angel"));
        let (among, max) = subset(cast(&mut t, "Scent of Jasmine", vec![], "{W}"), 0);
        // the white cards of the hand, not the green one
        cite!(["608.2d", "105.2"]; case: reveal; assert_eq!((sorted(among), max), (sorted(vec![lions, angel]), 2)));
        let chosen = [lions, angel][..reveal].to_vec();
        t.answer(0, Answer::Objects(chosen.clone())).unwrap().resolve();
        cite!(["701.20a"]; case: reveal; assert_eq!(t.g.log.iter().filter(|e| matches!(e, Event::Revealed { .. })).count().min(1), usize::from(reveal > 0)));
        t.expect().rules(["608.2c", "701.20b"]).life(0, 20 + 2 * reveal as i32).zone(0, Zone::Hand, &["Savannah Lions", "Serra Angel", "Grizzly Bears"]).check();
    }
}

#[test]
fn r608_2d_with_no_card_that_fits_the_hand_is_still_asked_about() {
    // the hand is hidden: whether a white card is in it is not told by skipping the choice
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Scent of Jasmine", "Grizzly Bears"]).build();
    let (among, max) = subset(cast(&mut t, "Scent of Jasmine", vec![], "{W}"), 0);
    cite!(["402.3", "608.2d"]; assert_eq!((among, max), (vec![], 0)));
    t.answer(0, Answer::Objects(vec![])).unwrap().resolve();
    t.expect().rules(["608.2c"]).life(0, 20).check();
}

#[test]
fn r605_3b_a_mana_ability_reveals_as_it_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Metalworker"]).hand(0, &["Ornithopter", "Sol Ring", "Grizzly Bears"]).build();
    let source = t.find_in_battlefield("Metalworker");
    let (thopter, ring) = (t.find_in(0, Zone::Hand, "Ornithopter"), t.find_in(0, Zone::Hand, "Sol Ring"));
    t.g.act(0, Move::Activate { source, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    cite!(["605.3b"]; assert!(t.g.stack.is_empty()));
    let (among, _) = subset(t.settle(), 0);
    cite!(["608.2d"]; assert_eq!(sorted(among), sorted(vec![thopter, ring])));
    t.g.act(0, Move::Choose(Answer::Objects(vec![thopter, ring]))).unwrap();
    // two cards revealed: {C}{C} for each
    cite!(["605.3b", "106.4"]; assert_eq!(t.g.players[0].pool.total(), 4));
    cite!(["605.3b"]; assert!(t.g.stack.is_empty() && t.g.resolving().is_none()));
}

fn blackmail(hand: &[&str]) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Blackmail"]).hand(1, hand).build()
}

#[test]
fn r701_9b_the_player_reveals_three_and_you_choose_the_one_they_discard() {
    let mut t = blackmail(&["Lightning Bolt", "Grizzly Bears", "Serra Angel", "Hill Giant"]);
    let hand: Vec<ObjId> = t.g.players[1].hand.clone();
    let boundary = cast(&mut t, "Blackmail", vec![Tgt::Player(1)], "{B}");
    // the target player chooses which three of their hand to reveal
    let Boundary::Question(1, Asked::Objects { among, count: 3, .. }) = boundary else { panic!("expected player 1 to choose three: {boundary:?}") };
    cite!(["608.2d"]; assert_eq!(sorted(among), sorted(hand)));
    let (bolt, bears, angel) = (t.find_in(1, Zone::Hand, "Lightning Bolt"), t.find_in(1, Zone::Hand, "Grizzly Bears"), t.find_in(1, Zone::Hand, "Serra Angel"));
    t.answer(1, Answer::Objects(vec![bolt, bears, angel])).unwrap();
    let boundary = t.settle();
    cite!(["701.20a"]; assert!(t.g.log.iter().any(|e| matches!(e, Event::Revealed { player: 1, .. }))));
    // you choose among the three revealed, not the one kept back
    let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = boundary else { panic!("expected player 0 to choose one: {boundary:?}") };
    cite!(["608.2c"]; assert_eq!(sorted(among), sorted(vec![bolt, bears, angel])));
    t.answer(0, Answer::Objects(vec![angel])).unwrap().resolve();
    t.expect().rules(["701.9a", "701.9b"]).zone(1, Zone::Graveyard, &["Serra Angel"]).zone(1, Zone::Hand, &["Lightning Bolt", "Grizzly Bears", "Hill Giant"]).check();
}

#[test]
fn r701_9b_with_fewer_than_three_cards_all_of_them_are_revealed() {
    // Blackmail ruling: "If the player has less than 3 cards, all of them are revealed."
    let mut t = blackmail(&["Lightning Bolt", "Serra Angel"]);
    let boundary = cast(&mut t, "Blackmail", vec![Tgt::Player(1)], "{B}");
    let (bolt, angel) = (t.find_in(1, Zone::Hand, "Lightning Bolt"), t.find_in(1, Zone::Hand, "Serra Angel"));
    let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = boundary else { panic!("expected player 0 to choose one: {boundary:?}") };
    cite!(["608.2c"]; assert_eq!(sorted(among), sorted(vec![bolt, angel])));
    t.answer(0, Answer::Objects(vec![bolt])).unwrap().resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Lightning Bolt"]).zone(1, Zone::Hand, &["Serra Angel"]).check();

    // with an empty hand, nothing is revealed or discarded
    let mut t = blackmail(&[]);
    let boundary = cast(&mut t, "Blackmail", vec![Tgt::Player(1)], "{B}");
    cite!(["609.3"]; assert!(matches!(boundary, Boundary::Priority(_)), "{boundary:?}"));
    t.expect().rules(["609.3"]).zone(1, Zone::Graveyard, &[]).check();
}

#[test]
fn r701_9b_x_cards_are_as_many_as_the_faeries_you_control_as_it_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Thieving Sprite"]).battlefield(0, &["Faerie Miscreant"])
        .hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel"]).build();
    let card = t.find_in(0, Zone::Hand, "Thieving Sprite");
    t.mana(0, "{2}{B}");
    t.g.act(0, Move::Paying(mana_pool("{2}{B}"), Box::new(Move::Cast { card, targets: vec![] }))).unwrap();
    // its enters trigger targets player 1
    let boundary = t.settle();
    let Boundary::Question(0, Asked::Targets { .. }) = boundary else { panic!("expected the trigger's target: {boundary:?}") };
    t.g.act(0, Move::ChooseTargets(vec![vec![game::Target::Player(1)]])).unwrap();
    let boundary = t.settle();
    // two Faeries: the sprite and the miscreant
    let Boundary::Question(1, Asked::Objects { count: 2, .. }) = boundary else { panic!("expected player 1 to choose two: {boundary:?}") };
    let (bolt, bears) = (t.find_in(1, Zone::Hand, "Lightning Bolt"), t.find_in(1, Zone::Hand, "Grizzly Bears"));
    t.answer(1, Answer::Objects(vec![bolt, bears])).unwrap();
    let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = t.settle() else { panic!("expected player 0 to choose one") };
    cite!(["608.2c", "608.2h"]; assert_eq!(sorted(among), sorted(vec![bolt, bears])));
    t.answer(0, Answer::Objects(vec![bears])).unwrap().resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

#[test]
fn r608_2d_any_number_of_creature_cards_from_your_hand_are_put_onto_the_battlefield() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Forest"; 8]).hand(0, &["Ghalta, Stampede Tyrant", "Grizzly Bears", "Serra Angel", "Mountain"]).build();
    let (bears, angel) = (t.find_in(0, Zone::Hand, "Grizzly Bears"), t.find_in(0, Zone::Hand, "Serra Angel"));
    let card = t.find_in(0, Zone::Hand, "Ghalta, Stampede Tyrant");
    t.mana(0, "{5}{G}{G}{G}");
    t.g.act(0, Move::Paying(mana_pool("{5}{G}{G}{G}"), Box::new(Move::Cast { card, targets: vec![] }))).unwrap();
    let (among, _) = subset(t.settle(), 0);
    cite!(["608.2d"]; assert_eq!(sorted(among), sorted(vec![bears, angel])));
    t.answer(0, Answer::Objects(vec![angel])).unwrap().resolve();
    t.expect().rules(["608.2d", "110.2"]).zone(0, Zone::Hand, &["Grizzly Bears", "Mountain"]).check();
    cite!(["110.2"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Serra Angel")));
}

#[test]
fn r701_9b_mires_toll_reveals_as_many_as_the_swamps_its_caster_controls() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Mire's Toll"]).battlefield(0, &["Swamp", "Swamp"])
        .hand(1, &["Lightning Bolt", "Grizzly Bears", "Serra Angel"]).build();
    let hand: Vec<ObjId> = t.g.players[1].hand.clone();
    let boundary = cast(&mut t, "Mire's Toll", vec![Tgt::Player(1)], "{B}");
    let Boundary::Question(1, Asked::Objects { among, count: 2, .. }) = boundary else { panic!("expected player 1 to choose two: {boundary:?}") };
    cite!(["608.2d"]; assert_eq!(sorted(among), sorted(hand)));
    let (bolt, angel) = (t.find_in(1, Zone::Hand, "Lightning Bolt"), t.find_in(1, Zone::Hand, "Serra Angel"));
    t.answer(1, Answer::Objects(vec![bolt, angel])).unwrap();
    let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = t.settle() else { panic!("expected player 0 to choose one") };
    cite!(["608.2c"]; assert_eq!(sorted(among), sorted(vec![bolt, angel])));
    t.answer(0, Answer::Objects(vec![bolt])).unwrap().resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Lightning Bolt"]).zone(1, Zone::Hand, &["Grizzly Bears", "Serra Angel"]).check();
}

#[test]
fn r605_3b_sacellum_godspeaker_adds_g_for_each_creature_card_with_power_5_or_greater_revealed() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sacellum Godspeaker"])
        .hand(0, &["Serra Angel", "Hill Giant", "Ghalta, Stampede Tyrant", "Forest"]).build();
    let source = t.find_in_battlefield("Sacellum Godspeaker");
    let ghalta = t.find_in(0, Zone::Hand, "Ghalta, Stampede Tyrant");
    t.g.act(0, Move::Activate { source, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    let (among, _) = subset(t.settle(), 0);
    // Serra Angel is 4/4 and Hill Giant 3/3: only Ghalta (12/12) fits
    cite!(["608.2d"]; assert_eq!(among, vec![ghalta]));
    t.g.act(0, Move::Choose(Answer::Objects(vec![ghalta]))).unwrap();
    cite!(["605.3b", "106.4"]; assert_eq!(t.g.players[0].pool.total(), 1));
}

#[test]
fn r608_2d_last_march_of_the_ents_draws_first_then_puts_creature_cards_from_the_hand() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hill Giant"]).hand(0, &["Last March of the Ents", "Serra Angel"]).build();
    let angel = t.find_in(0, Zone::Hand, "Serra Angel");
    let (among, _) = subset(cast(&mut t, "Last March of the Ents", vec![], "{6}{G}{G}"), 0);
    // three cards drawn (Hill Giant's toughness), all of them lands of the filled library
    cite!(["608.2c"]; assert_eq!(t.g.players[0].hand.len(), 4));
    cite!(["608.2d"]; assert_eq!(among, vec![angel]));
    t.answer(0, Answer::Objects(vec![angel])).unwrap().resolve();
    cite!(["110.2"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Serra Angel")));
}
