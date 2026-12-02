//! "Counter target spell unless its controller pays {1}. That player discards a card": the
//! player asked to pay is named for what follows, whether or not they paid (118.12).
use crate::support;
use support::*;

/// Player 0 Bolts player 1 holding `held`; player 1 answers with `counter` ({cost}, paid with
/// `pool`) at the Bolt. Player 0 pays with `pays` when asked, or declines.
fn bolt_and_answer(counter: &str, cost: &str, pool: &str, pays: Option<&str>, held: &[&str]) -> T {
    let mut hand = vec!["Lightning Bolt"];
    hand.extend_from_slice(held);
    let mut t = Board::new(2).hand(0, &hand).hand(1, &[counter]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    let bolt = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    let card = t.find_in(1, Zone::Hand, counter);
    t.mana(1, cost);
    t.g.act(1, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(bolt)]] }))).unwrap();
    if let Some(pays) = pays { t.g.players[0].pool = mana_pool(pays); }
    for _ in 0..50 {
        if t.g.stack.is_empty() && t.g.decision.is_none() { break; }
        match t.g.decision.clone() {
            Some(Decision::Choose { player: 0, choice: game::state::Choice::Pay { .. } }) => {
                let answer = match pays { Some(pays) => Answer::Pay { plan: vec![], with: Some(mana_pool(pays)), tapped: vec![] }, None => Answer::No };
                t.g.act(0, Move::Choose(answer)).unwrap();
            }
            // what is surveilled all goes to the graveyard
            Some(Decision::Choose { player, choice: game::state::Choice::Arrange { cards, .. } }) => {
                t.g.act(player, Move::Choose(Answer::Arrange { top: vec![], away: cards })).unwrap();
            }
            Some(Decision::Choose { player, .. }) => {
                let held = t.g.players[player].hand.clone();
                t.g.act(player, Move::Choose(Answer::Objects(held[..1].to_vec()))).unwrap();
            }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    t
}

// Rules: 118.12, 701.9a
// Given: player 0 holds Grizzly Bears and Bolts player 1, who answers with Frightful Delusion
// ("Counter target spell unless its controller pays {1}. That player discards a card.").
// When: player 0 doesn't pay.
// Expect: the Bolt is countered, and player 0 discards the Bears.
#[test]
fn r118_12_frightful_delusion_makes_the_player_asked_discard() {
    let t = bolt_and_answer("Frightful Delusion", "{2}{U}", "CCU", None, &["Grizzly Bears"]);
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 20));
    t.expect().rules(["118.12", "701.9a"]).contains(0, Zone::Graveyard, "Grizzly Bears").contains(0, Zone::Graveyard, "Lightning Bolt").check();
}

// Rules: 118.12, 701.9a
// Given: as above.
// When: player 0 pays {1}.
// Expect: the Bolt resolves, and player 0 still discards the Bears.
#[test]
fn r118_12_frightful_delusion_discards_even_when_paid() {
    let t = bolt_and_answer("Frightful Delusion", "{2}{U}", "CCU", Some("C"), &["Grizzly Bears"]);
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 17));
    t.expect().rules(["701.9a"]).contains(0, Zone::Graveyard, "Grizzly Bears").check();
}

// Rules: 118.12, 701.25a
// Given: player 0 Bolts player 1, who answers with Don't Make a Sound ("Counter target spell
// unless its controller pays {2}. If they do, surveil 2.").
// When: player 0 pays {2}; and, again, declines.
// Expect: paid, the Bolt resolves and player 1 surveils 2, both to the graveyard; declined, the
// Bolt is countered and player 1 surveils nothing.
#[test]
fn r118_12_dont_make_a_sound_surveils_when_the_player_asked_pays() {
    let t = bolt_and_answer("Don't Make a Sound", "{1}{U}", "CU", Some("CC"), &[]);
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["701.25a"]; assert_eq!(t.g.players[1].graveyard.len(), 3));
    let t = bolt_and_answer("Don't Make a Sound", "{1}{U}", "CU", None, &[]);
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 20));
    cite!(["701.25a"]; assert_eq!(t.g.players[1].graveyard.len(), 1));
}
