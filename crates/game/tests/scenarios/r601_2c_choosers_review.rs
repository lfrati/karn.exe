//! Review of targets of another player's choice and the card revealed at random (7ea800a) past
//! r601_2c_targets_of_an_opponents_choice, r701_20_reveal_at_random and
//! r601_2c_volcanic_offering_and_the_abyss_review: Arena's two targets and the fight; Cursed
//! Scroll's random pick from a hand of two, each outcome; Dementia Sliver's discard of the
//! card picked, each outcome, and only during its controller's turn; and the refusal with more
//! than one opponent. Every card is read from its Oracle text.
use crate::support::*;
use game::binding::Value;
use game::legal::Asked;
use game::simulation::Simulation;
use game::start::RandomOutcome;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Arena", "Cursed Scroll", "Dementia Sliver", "Cuombajj Witches", "Hill Giant", "Grizzly Bears", "Craw Wurm", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 601.2c, 701.14a
// Given: player 0 controls Arena ("{3}, {T}: Tap target creature you control and target
// creature of an opponent's choice they control. Those creatures fight each other.") and Hill
// Giant (3/3); player 1 controls Grizzly Bears (2/2) and Craw Wurm (6/4).
// When: player 0 activates it targeting the Giant; player 1 is asked for the other target.
// Expect: player 1 chooses only among their own creatures, not the Giant; they choose the Bears:
// both are tapped, the Bears die and the Giant has 2 damage; the Wurm is untouched.
#[test]
fn r601_2c_arena_has_the_opponent_choose_the_creature_their_side_fights_with() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Arena", "Hill Giant"]).battlefield(1, &["Grizzly Bears", "Craw Wurm"]).build();
    let [arena, giant, bears, wurm] = ["Arena", "Hill Giant", "Grizzly Bears", "Craw Wurm"].map(|n| t.find_in_battlefield(n));
    t.mana(0, "{3}");
    t.g.act(0, Move::Paying(mana_pool("CCC"), Box::new(Move::Activate { source: arena, ability: 0, targets: vec![vec![Target::Object(giant)], vec![]], paying: vec![] }))).unwrap();
    let Some((1, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("player 1 chooses: {:?}", t.g.asked()) };
    cite!(["601.2c"]; assert_eq!(slots[0].among, vec![Target::Object(bears), Target::Object(wurm)]));
    cite!(["601.2c"]; refused("not targets that could be chosen"): t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(giant)]])));
    t.g.act(1, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.pass_all();
    cite!(["701.14a"]; assert_eq!((t.g.obj(giant).tapped, t.g.obj(giant).damage), (true, 2)));
    cite!(["701.14a"]; assert_eq!((t.g.obj(wurm).tapped, t.g.obj(wurm).damage), (false, 0)));
    t.expect().rules(["701.14a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

fn name(n: &str) -> Move { Move::Choose(Answer::Value(Value::CardName(n.into()))) }

/// Answers the pending request (player `p` naming `named`) with the hand of player `whose` in
/// this random order; the game after.
fn reveal(t: T, p: usize, named: &str, whose: usize, order: [&str; 2]) -> Game {
    let order = order.map(|n| t.find_in(whose, Zone::Hand, n)).to_vec();
    let mut sim = Simulation::new(t.g);
    let request = sim.request().unwrap().unwrap().clone();
    assert_eq!(request.player, p);
    let unused = sim.respond_with_random(request.id, p, name(named), vec![RandomOutcome::RandomOrder { player: Some(whose), order }], false).unwrap();
    assert!(unused.is_empty());
    sim.game().unwrap().clone()
}

// Rules: 201.4, 701.20b
// Given: player 0 controls Cursed Scroll ("{3}, {T}: Choose a card name, then reveal a card at
// random from your hand. If that card has the chosen name, this artifact deals 2 damage to any
// target.") and holds Lightning Bolt and Hill Giant.
// When: they activate it at player 1 and name Lightning Bolt; the Bolt is picked, or the Giant.
// Expect: 2 damage when the Bolt is picked, none when the Giant is; both cards stay in hand.
#[test]
fn r701_20_cursed_scroll_from_a_hand_of_two_each_outcome() {
    for (order, life) in [(["Lightning Bolt", "Hill Giant"], 18), (["Hill Giant", "Lightning Bolt"], 20)] {
        let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Cursed Scroll"]).hand(0, &["Lightning Bolt", "Hill Giant"]).build();
        t.mana(0, "{3}").activate(0, "Cursed Scroll", 0, vec![player(1)], mana_pool("CCC")).unwrap();
        t.g.act(0, Move::Pass).unwrap();
        t.g.act(1, Move::Pass).unwrap();
        let g = reveal(t, 0, "Lightning Bolt", 0, order);
        cite!(["201.4"]; case: order[0]; assert_eq!(g.players[1].life, life));
        cite!(["701.20b"]; case: order[0]; assert_eq!(g.players[0].hand.len(), 2));
    }
}

/// Player 0 controls Dementia Sliver; player 1 holds Lightning Bolt and Hill Giant.
fn sliver(active: usize) -> T {
    Board::new(2).at(Part::PrecombatMain).active(active).battlefield(0, &["Dementia Sliver"]).hand(1, &["Lightning Bolt", "Hill Giant"]).build()
}
fn activate_sliver(t: &mut T) -> Result<(), String> {
    let sliver = t.find_in_battlefield("Dementia Sliver");
    t.g.act(0, Move::Activate { source: sliver, ability: 1, targets: vec![vec![Target::Player(1)]], paying: vec![] }).map(|_| ())
}

// Rules: 201.4, 701.9a, 701.20b, 602.5b
// Given: player 0 controls Dementia Sliver ("All Slivers have '{T}: Choose a card name. Target
// opponent reveals a card at random from their hand. If that card has the chosen name, that
// player discards it. Activate only during your turn.'"); player 1 holds Lightning Bolt and Hill
// Giant.
// When: player 0 activates it at player 1 and names Lightning Bolt; the Bolt is picked, or the
// Giant; on another board, during player 1's turn.
// Expect: the Bolt is discarded when it is picked; when the Giant is, both stay in hand; during
// player 1's turn, with priority, the activation is refused.
#[test]
fn r701_20_dementia_sliver_discards_the_card_picked_only_if_named() {
    for (order, hand) in [(["Lightning Bolt", "Hill Giant"], 1), (["Hill Giant", "Lightning Bolt"], 2)] {
        let mut t = sliver(0);
        activate_sliver(&mut t).unwrap();
        t.g.act(0, Move::Pass).unwrap();
        t.g.act(1, Move::Pass).unwrap();
        let g = reveal(t, 0, "Lightning Bolt", 1, order);
        cite!(["201.4", "701.20b"]; case: order[0]; assert_eq!(g.players[1].hand.len(), hand));
        cite!(["701.9a"]; case: order[0]; assert_eq!(g.players[1].graveyard.len(), 2 - hand));
    }
    // player 0 has priority during player 1's turn once player 1 casts the Bolt
    let mut t = sliver(1);
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![player(0)], mana_pool("R")).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    assert_eq!(t.g.priority, 0);
    cite!(["602.5b"]; refused("the activation condition does not hold (602.5)"): activate_sliver(&mut t));
}

// Rules: 601.2c
// Given: a three-player game; player 0 controls Cuombajj Witches ("{T}: This creature deals 1
// damage to any target and 1 damage to any target of an opponent's choice.").
// When: player 0 activates it.
// Expect: refused: with two opponents, which one chooses is not settled (the lane's refusal).
#[test]
fn r601_2c_more_than_one_opponent_is_refused() {
    let mut t = Board::new(3).at(Part::PrecombatMain).battlefield(0, &["Cuombajj Witches"]).build();
    let witches = t.find_in_battlefield("Cuombajj Witches");
    cite!(["601.2c"]; refused("targets of an opponent's choice: more than one opponent"): t.g.act(0, Move::Activate { source: witches, ability: 0, targets: vec![vec![Target::Player(1)], vec![]], paying: vec![] }));
    assert_eq!(t.g.players[1].life, 20);
}
