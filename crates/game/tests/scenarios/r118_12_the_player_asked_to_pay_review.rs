//! Review of "the player an unless payment asks" (1071847): the player asked is the one the text
//! names as it is followed (118.12), whoever cast or activated it: the controller of a stolen
//! creature, of a creature the activator doesn't control, of the caster's own spell; and Perplex's
//! "discards their hand" with no cards in it (its ruling). Every card is read from its Oracle text.
use crate::support::*;
use game::state::Choice;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Crystal Shard", "Vectis Dominator", "Frightful Delusion", "Perplex", "Jet's Brainwashing", "Lightning Bolt", "Shock", "Hill Giant", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolves the stack; whoever an unless payment asks answers `pays` (with `pool` for mana) and
/// is returned. Any other choice is answered with the first offered objects.
fn resolve_asking(t: &mut T, pays: bool, pool: &str) -> Option<usize> {
    let mut asked = None;
    for _ in 0..50 {
        if t.g.stack.is_empty() && t.g.decision.is_none() { break; }
        match t.g.decision.clone() {
            Some(Decision::Choose { player, choice: Choice::Pay { .. } }) => {
                asked = Some(player);
                if pays { t.g.players[player].pool = mana_pool(pool); }
                let answer = if pays { Answer::Pay { plan: vec![], with: (!pool.is_empty()).then(|| mana_pool(pool)), tapped: vec![] } } else { Answer::No };
                t.g.act(player, Move::Choose(answer)).unwrap();
            }
            Some(Decision::Choose { player, choice: Choice::May { .. } }) => {
                asked = Some(player);
                t.g.act(player, Move::Choose(if pays { Answer::Yes } else { Answer::No })).unwrap();
            }
            Some(Decision::Choose { player, choice }) => panic!("player {player} asked {choice:?}"),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    asked
}

// Rules: 118.12, 108.4
// Given: player 1 owns Hill Giant, which player 0 controls this turn through Jet's Brainwashing,
// kicked; player 1 controls Crystal Shard ("{3}, {T} or {U}, {T}: Return target creature to its
// owner's hand unless its controller pays {1}.").
// When: player 1 activates the Shard at the Giant; player 0 declines, and on another board pays.
// Expect: player 0, its controller, is asked, not the activator; declined, the Giant goes to
// player 1's hand; paid, it stays player 0's.
#[test]
fn r118_12_crystal_shard_asks_the_controller_of_a_stolen_creature() {
    for pays in [false, true] {
        let mut t = Board::new(2).battlefield(1, &["Hill Giant", "Crystal Shard"]).hand(0, &["Jet's Brainwashing"]).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let (giant, shard) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Crystal Shard"));
        let brainwashing = t.find_in(0, Zone::Hand, "Jet's Brainwashing");
        t.mana(0, "{3}{R}");
        t.g.act(0, paid("CCCR", Move::WithKicks(1, Box::new(Move::Cast { card: brainwashing, targets: vec![vec![Target::Object(giant)]] })))).unwrap();
        t.resolve();
        assert_eq!(t.g.controller(giant), 0, "stolen");
        t.g.act(0, Move::Pass).unwrap();
        t.mana(1, "{U}");
        // "{3}, {T} or {U}, {T}": one ability, its second cost chosen
        t.g.act(1, Move::WithCostChoice(vec![1], Box::new(paid("U", Move::Activate { source: shard, ability: 0, targets: vec![vec![Target::Object(giant)]], paying: vec![] })))).unwrap();
        let asked = resolve_asking(&mut t, pays, "C");
        cite!(["118.12"]; case: pays; assert_eq!(asked, Some(0)));
        if pays {
            cite!(["118.12"]; case: pays; assert_eq!((t.g.obj(giant).zone, t.g.controller(giant)), (Zone::Battlefield, 0)));
        } else {
            t.expect().rules(["118.12", "108.4"]).contains(1, Zone::Hand, "Hill Giant").check();
            assert!(t.g.players[0].hand.iter().all(|o| t.g.obj(*o).chars.name != "Hill Giant"), "not player 0's hand");
        }
    }
}

// Rules: 118.12, 119.4
// Given: player 0 controls Vectis Dominator ("{T}: Tap target creature unless its controller pays 2
// life."); player 1 controls Grizzly Bears.
// When: player 0 activates it at the Bears; player 1 pays, and on another board declines.
// Expect: player 1 is asked; paid, player 1 at 18 and the Bears untapped; declined, the Bears
// tapped and player 1 at 20; player 0 at 20 either way.
#[test]
fn r118_12_vectis_dominator_asks_the_targets_controller_for_the_life() {
    for pays in [false, true] {
        let mut t = Board::new(2).battlefield(0, &["Vectis Dominator"]).battlefield(1, &["Grizzly Bears"]).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let (dominator, bears) = (t.find_in_battlefield("Vectis Dominator"), t.find_in_battlefield("Grizzly Bears"));
        t.g.act(0, Move::Activate { source: dominator, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }).unwrap();
        let asked = resolve_asking(&mut t, pays, "");
        cite!(["118.12"]; case: pays; assert_eq!(asked, Some(1)));
        cite!(["118.12", "119.4"]; case: pays; assert_eq!((t.g.players[0].life, t.g.players[1].life, t.g.obj(bears).tapped), (20, if pays { 18 } else { 20 }, !pays)));
    }
}

// Rules: 118.12, 701.9a
// Given: player 1 holds Shock, Frightful Delusion ("Counter target spell unless its controller
// pays {1}. That player discards a card.") and Hill Giant; player 0 holds Grizzly Bears.
// When: on player 1's turn, player 1 Shocks player 0, then casts Frightful Delusion at their own
// Shock, and declines to pay.
// Expect: player 1, the Shock's controller, is asked and discards the Giant; the Shock is
// countered: player 0 at 20 and still holding the Bears.
#[test]
fn r118_12_frightful_delusion_at_its_casters_own_spell_asks_and_discards_its_caster() {
    let mut t = Board::new(2).hand(1, &["Shock", "Frightful Delusion", "Hill Giant"]).hand(0, &["Grizzly Bears"]).active(1).fill(10).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let (shock, delusion) = (t.find_in(1, Zone::Hand, "Shock"), t.find_in(1, Zone::Hand, "Frightful Delusion"));
    t.mana(1, "{R}");
    t.g.act(1, paid("R", Move::Cast { card: shock, targets: vec![vec![Target::Player(0)]] })).unwrap();
    let on_stack = t.g.stack[0];
    t.mana(1, "{2}{U}");
    t.g.act(1, paid("CCU", Move::Cast { card: delusion, targets: vec![vec![Target::Object(on_stack)]] })).unwrap();
    let mut asked = None;
    for _ in 0..50 {
        if t.g.stack.is_empty() && t.g.decision.is_none() { break; }
        match t.g.decision.clone() {
            Some(Decision::Choose { player, choice: Choice::Pay { .. } }) => { asked = Some(player); t.g.act(player, Move::Choose(Answer::No)).unwrap(); }
            Some(Decision::Choose { player, .. }) => { let held = t.g.players[player].hand.clone(); t.g.act(player, Move::Choose(Answer::Objects(held[..1].to_vec()))).unwrap(); }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    cite!(["118.12"]; assert_eq!(asked, Some(1)));
    t.expect().rules(["118.12", "701.9a"]).contains(1, Zone::Graveyard, "Hill Giant").contains(1, Zone::Graveyard, "Shock").contains(0, Zone::Hand, "Grizzly Bears").life(0, 20).check();
}

// Rules: 118.12, 701.9a
// Given: player 0 holds only Lightning Bolt; player 1 holds Perplex ("Counter target spell unless
// its controller discards their hand.").
// When: player 0 Bolts player 1, who answers with Perplex; player 0, now with no cards in hand,
// chooses to discard their hand; on another board, declines.
// Expect: an empty hand can be discarded (its ruling): the Bolt resolves, player 1 at 17;
// declined, it is countered, player 1 at 20.
#[test]
fn r118_12_perplex_lets_an_empty_hand_be_discarded() {
    for pays in [true, false] {
        let mut t = Board::new(2).hand(0, &["Lightning Bolt"]).hand(1, &["Perplex"]).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
        let bolt = t.g.stack[0];
        t.g.act(0, Move::Pass).unwrap();
        let perplex = t.find_in(1, Zone::Hand, "Perplex");
        t.mana(1, "{1}{U}{B}");
        t.g.act(1, paid("CUB", Move::Cast { card: perplex, targets: vec![vec![Target::Object(bolt)]] })).unwrap();
        assert!(t.g.players[0].hand.is_empty());
        let asked = resolve_asking(&mut t, pays, "");
        cite!(["118.12"]; case: pays; assert_eq!(asked, Some(0)));
        cite!(["118.12", "701.9a"]; case: pays; assert_eq!(t.g.players[1].life, if pays { 17 } else { 20 }));
    }
}
