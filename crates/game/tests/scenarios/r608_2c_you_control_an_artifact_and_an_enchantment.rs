//! "If you control an artifact and an enchantment": each noun phrase is asked of what the player
//! controls, and one permanent can answer both (608.2c; Kami of Terrible Secrets, Naomi and
//! When We Were Young rulings: "The artifact and the enchantment may be the same permanent";
//! Urza's Tower ruling: "The ability checks for land types"). Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Kami of Terrible Secrets", "Urza's Tower", "Urza's Mine", "Urza's Power Plant", "Of One Mind", "Banishing Slash",
        "Raka Sanctuary", "Ornithopter", "Glorious Anthem", "Hammer of Purphoros", "Elite Vanguard", "Grizzly Bears", "Savannah Lions", "Wind Drake", "Craw Wurm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Kami of Terrible Secrets ({3}{B}) controlling these; its life and hand after.
fn kami(controls: &[&str]) -> (i32, usize) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, controls).hand(0, &["Kami of Terrible Secrets"]).build();
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{3}{B}").cast(0, "Kami of Terrible Secrets", vec![], mana_pool("{3}{B}")).unwrap();
    t.resolve();
    (t.g.players[0].life, t.g.players[0].hand.len() + 1 - hand)
}

// Rules: 608.2c, 603.4
// Given: player 0 controls an artifact and an enchantment, only an artifact, or one artifact
// enchantment.
// When: Kami of Terrible Secrets enters.
// Expect: with both, they draw a card and gain 1 life; with the artifact alone, nothing; the
// artifact enchantment is both.
#[test]
fn r608_2c_kami_of_terrible_secrets_asks_for_an_artifact_and_an_enchantment() {
    cite!(["608.2c", "603.4"]; case: "both"; assert_eq!(kami(&["Ornithopter", "Glorious Anthem"]), (21, 1)));
    cite!(["608.2c", "603.4"]; case: "an artifact alone"; assert_eq!(kami(&["Ornithopter"]), (20, 0)));
    cite!(["608.2c", "603.4"]; case: "an artifact enchantment"; assert_eq!(kami(&["Hammer of Purphoros"]), (21, 1)));
}

/// Player 0 taps Urza's Tower controlling these other lands; the colorless mana it made.
fn tower(lands: &[&str]) -> u32 {
    let mut all = vec!["Urza's Tower"];
    all.extend_from_slice(lands);
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &all).build();
    let tower = t.find_in_battlefield("Urza's Tower");
    t.g.act(0, Move::Activate { source: tower, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    t.g.players[0].pool.colorless
}

// Rules: 608.2c, 106.4
// Given: player 0 controls Urza's Tower ("{T}: Add {C}. If you control an Urza's Mine and an
// Urza's Power-Plant, add {C}{C}{C} instead."), with both others, or with the Mine alone.
// When: they tap it for mana.
// Expect: three with both; one with the Mine alone.
#[test]
fn r608_2c_urzas_tower_with_mine_and_power_plant_adds_three() {
    cite!(["608.2c", "106.4"]; case: "both"; assert_eq!(tower(&["Urza's Mine", "Urza's Power Plant"]), 3));
    cite!(["608.2c", "106.4"]; case: "the Mine alone"; assert_eq!(tower(&["Urza's Mine"]), 1));
}

// Rules: 601.2f, 608.2c
// Given: player 0 has Of One Mind ({2}{U}, "costs {2} less to cast if you control a Human creature
// and a non-Human creature") and {U} in their pool.
// When: they cast it controlling Elite Vanguard (a Human) and Grizzly Bears, or Elite Vanguard
// alone.
// Expect: it costs {U} with both, and they can't pay for it with the Human alone.
#[test]
fn r601_2f_of_one_mind_costs_less_with_a_human_and_a_non_human() {
    for (creatures, cheaper) in [(&["Elite Vanguard", "Grizzly Bears"][..], true), (&["Elite Vanguard"][..], false)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, creatures).hand(0, &["Of One Mind"]).build();
        let cast = t.mana(0, "{U}").cast(0, "Of One Mind", vec![], mana_pool("{U}")).map(|_| ());
        cite!(["601.2f", "608.2c"]; case: format!("{creatures:?}"); assert_eq!(cast.is_ok(), cheaper, "{cast:?}"));
        if cheaper {
            let hand = t.g.players[0].hand.len();
            t.resolve();
            cite!(["121.1"]; assert_eq!(t.g.players[0].hand.len(), hand + 2));
        }
    }
}

// Rules: 608.2c
// Given: player 0 controls Hammer of Purphoros, an artifact enchantment, and casts Banishing
// Slash with no target ("Destroy up to one target artifact, enchantment, or tapped creature.
// Then if you control an artifact and an enchantment, create a 2/2 white Samurai creature token
// with vigilance.").
// Expect: they create the Samurai (Banishing Slash ruling).
#[test]
fn r608_2c_banishing_slash_with_an_artifact_enchantment_creates_a_samurai() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hammer of Purphoros"]).hand(0, &["Banishing Slash"]).build();
    let slash = t.find_in(0, Zone::Hand, "Banishing Slash");
    // up to one target: none chosen
    t.mana(0, "{W}{W}").g.act(0, Move::Paying(mana_pool("{W}{W}"), Box::new(Move::Cast { card: slash, targets: vec![vec![]] }))).unwrap();
    t.resolve();
    t.expect().rules(["608.2c", "111.1"]).contains(0, game::Zone::Battlefield, "Samurai Token").check();
}

/// Player 0 controls Raka Sanctuary and these; at their next upkeep its ability targets player
/// 1's Craw Wurm (6/4). The damage marked on the Wurm.
fn raka(controls: &[&str]) -> i32 {
    let mut all = vec!["Raka Sanctuary"];
    all.extend_from_slice(controls);
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &all).battlefield(1, &["Craw Wurm"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    let turn = t.g.turn;
    for _ in 0..300 {
        if t.g.turn != turn && t.g.active == 0 && t.g.part == Part::Upkeep && matches!(t.g.decision, Some(Decision::Targets { .. })) { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(wurm)]])).unwrap();
    t.resolve();
    t.g.obj(wurm).damage
}

// Rules: 608.2c, 603.4
// Given: player 0 controls Raka Sanctuary ("At the beginning of your upkeep, if you control a
// white or blue permanent, this enchantment deals 1 damage to target creature. If you control a
// white permanent and a blue permanent, this enchantment deals 3 damage instead.") with Savannah
// Lions (white) and Wind Drake (blue), or the Lions alone.
// When: its ability resolves targeting Craw Wurm.
// Expect: 3 damage with both colors, 1 with white alone ("It can deal 1 or 3 damage, but never 4").
#[test]
fn r608_2c_raka_sanctuary_deals_3_with_a_white_and_a_blue_permanent() {
    cite!(["608.2c"]; case: "white and blue"; assert_eq!(raka(&["Savannah Lions", "Wind Drake"]), 3));
    cite!(["608.2c"]; case: "white alone"; assert_eq!(raka(&["Savannah Lions"]), 1));
}
