//! Review of "cast target card from a graveyard, and that spell exiled instead" (c3b6909) past
//! r608_2g_cast_target_card_from_a_graveyard: Halo Forager's X fixes the mana value it may
//! target; Wrexial's spell, countered, is exiled rather than put into its owner's graveyard
//! (614.1a); Toshiro Umezawa casts only an instant from its controller's graveyard, paying its
//! cost, and only when an opponent's creature dies. Every card is read from its Oracle text.
use crate::support::*;
use game::binding::Value;
use game::state::{Answer, Decision};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Halo Forager", "Wrexial, the Risen Deep", "Toshiro Umezawa", "Lightning Bolt", "Divination", "Counterspell", "Shock", "Grizzly Bears", "Memnite", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes and answers until player 0 is asked for targets or offered a cast; `x` answers a
/// value asked.
fn until_targets_or_offer(t: &mut T, x: u32) {
    for _ in 0..40 {
        match t.g.decision.clone() {
            Some(Decision::Targets { .. }) => return,
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); continue; }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); continue; }
            _ => {}
        }
        match t.g.asked() {
            Some((0, Asked::Cast { .. })) => return,
            Some((p, Asked::May)) => { t.g.act(p, Move::Choose(Answer::Yes)).unwrap(); }
            Some((0, Asked::Number { .. })) => { t.g.act(0, Move::Choose(Answer::Value(Value::Number(x)))).unwrap(); }
            Some((0, Asked::Pay { .. })) => {
                let units = "C".repeat(x as usize);
                t.g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool(&units)), tapped: vec![] })).unwrap();
            }
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((p, other)) => panic!("x {x}: {p} {other:?}"),
            None => panic!("nothing asked"),
        }
    }
    panic!("never asked for targets");
}

// Rules: 107.3, 608.2g, 614.1a
// Given: player 1 has Lightning Bolt (mana value 1) and Divination (3) in their graveyard;
// player 0 holds Halo Forager ("When this creature enters, you may pay {X}. When you do, you may
// cast target instant or sorcery card with mana value X from a graveyard without paying its
// mana cost. If that spell would be put into a graveyard, exile it instead.").
// When: it enters and player 0 pays X = 1.
// Expect: Divination is refused as the target, the Bolt is not; player 0 casts the Bolt at
// player 1 without paying for it; it is exiled.
#[test]
fn r107_3_halo_forager_targets_the_mana_value_paid() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(1, &["Lightning Bolt", "Divination"]).hand(0, &["Halo Forager"]).build();
    let (bolt, divination) = (t.find_in(1, Zone::Graveyard, "Lightning Bolt"), t.find_in(1, Zone::Graveyard, "Divination"));
    t.mana(0, "{1}{U}{B}").cast(0, "Halo Forager", vec![], mana_pool("{1}{U}{B}")).unwrap();
    t.mana(0, "{1}");
    until_targets_or_offer(&mut t, 1);
    cite!(["107.3", "115.1"]; refused("an illegal target, Divination: its mana value is 3, and the target says mana value 1 (115.1)"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(divination)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bolt)]])).unwrap();
    until_targets_or_offer(&mut t, 1);
    t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
    t.pass_all();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["614.1a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt")));
    t.expect().rules(["614.1a"]).zone(1, Zone::Graveyard, &["Divination"]).check();
}

// Rules: 608.2g, 614.1a, 701.6a
// Given: player 0 controls Wrexial, the Risen Deep (5/8, islandwalk: "Whenever Wrexial deals
// combat damage to a player, you may cast target instant or sorcery card from that player's
// graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it
// instead."); player 1 controls an Island, has Lightning Bolt in their graveyard and holds
// Counterspell.
// When: Wrexial deals combat damage, player 0 casts the Bolt at player 1, and player 1 counters
// it.
// Expect: player 1 is at 15; the countered Bolt is exiled, and player 1's graveyard holds only
// the Counterspell.
#[test]
fn r614_1a_wrexials_spell_countered_is_exiled() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Wrexial, the Risen Deep"]).battlefield(1, &["Island"])
        .graveyard(1, &["Lightning Bolt"]).hand(1, &["Counterspell"]).build();
    let (wrexial, bolt) = (t.find_in_battlefield("Wrexial, the Risen Deep"), t.find_in(1, Zone::Graveyard, "Lightning Bolt"));
    for _ in 0..20 {
        match t.g.decision.clone() {
            Some(Decision::Attackers { player: 0 }) => { t.g.act(0, Move::Attack(vec![(wrexial, Target::Player(1))])).unwrap(); break; }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    until_targets_or_offer(&mut t, 0);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bolt)]])).unwrap();
    until_targets_or_offer(&mut t, 0);
    t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
    let spell = t.g.stack[t.g.stack.len() - 1];
    t.g.act(0, Move::Pass).unwrap();
    assert_eq!(t.g.obj(spell).chars.name, "Lightning Bolt");
    let counterspell = t.find_in(1, Zone::Hand, "Counterspell");
    t.mana(1, "{U}{U}");
    t.g.act(1, Move::Paying(mana_pool("UU"), Box::new(Move::Cast { card: counterspell, targets: vec![vec![Target::Object(spell)]] }))).unwrap();
    t.pass_all();
    cite!(["701.6a"]; assert_eq!(t.g.players[1].life, 15));
    cite!(["614.1a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt")));
    t.expect().rules(["614.1a"]).zone(1, Zone::Graveyard, &["Counterspell"]).check();
}

// Rules: 603.2, 608.2g, 614.1a
// Given: player 0 controls Toshiro Umezawa ("Whenever a creature an opponent controls dies, you
// may cast target instant card from your graveyard. If that spell would be put into a
// graveyard, exile it instead.") and Memnite, with Lightning Bolt and Divination in their
// graveyard; player 1 controls Grizzly Bears; player 0 holds two Shocks.
// When: player 0 Shocks their own Memnite; then the Bears; the Bolt is cast at player 1,
// paying {R}.
// Expect: Memnite's death triggers nothing; the Bears' does; Divination, a sorcery, is refused
// as the target; the Bolt, paid for, deals 3 and is exiled; the Shocks are in the graveyard.
#[test]
fn r608_2g_toshiro_casts_an_instant_when_an_opponents_creature_dies() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Toshiro Umezawa", "Memnite"]).battlefield(1, &["Grizzly Bears"])
        .graveyard(0, &["Lightning Bolt", "Divination"]).hand(0, &["Shock", "Shock"]).build();
    let (bolt, divination) = (t.find_in(0, Zone::Graveyard, "Lightning Bolt"), t.find_in(0, Zone::Graveyard, "Divination"));
    let (memnite, bears) = (t.find_in_battlefield("Memnite"), t.find_in_battlefield("Grizzly Bears"));
    let shocks = t.g.players[0].hand.clone();
    let shock = |t: &mut T, card: ObjId, at: ObjId| { t.mana(0, "{R}"); t.g.act(0, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(at)]] }))).unwrap(); };
    shock(&mut t, shocks[0], memnite);
    t.pass_all();
    cite!(["603.2"]; assert!(t.g.stack.is_empty() && t.g.decision.is_none(), "{:?}", t.g.decision));
    shock(&mut t, shocks[1], bears);
    until_targets_or_offer(&mut t, 0);
    cite!(["115.1"]; refused("an illegal target, Divination: it isn't an instant (115.1)"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(divination)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bolt)]])).unwrap();
    until_targets_or_offer(&mut t, 0);
    cite!(["601.2h"]; refused("your mana pool cannot pay that cost (118.3a): {R}"): t.g.clone().act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    t.mana(0, "{R}");
    t.g.act(0, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }))).unwrap();
    t.pass_all();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["614.1a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt")));
    t.expect().rules(["614.1a"]).zone(0, Zone::Graveyard, &["Divination", "Memnite", "Shock", "Shock"]).check();
}
