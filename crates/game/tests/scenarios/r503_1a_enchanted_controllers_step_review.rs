//! Review of "the step of enchanted creature's controller" (8a01133) past the r503_1a and
//! r303_4 checks, with ten cards it runs that no test named. Each Aura is player 0's, cast on
//! player 1's permanent, so the upkeep that counts is player 1's and player 0's is not
//! (503.1a), whatever the Aura enchants: Stab Wound, Festering Wound (a counter in its
//! controller's upkeep, damage in the other's), Mind Whip ("you tap that creature"), Slow
//! Motion (back to its owner's hand), Essence Flare, Numbing Dose, Super Intelligence, Apathy,
//! Curse Artifact (an artifact's controller) and Power Taint (an enchantment's). Every card is
//! read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Stab Wound", "Festering Wound", "Mind Whip", "Slow Motion", "Essence Flare", "Numbing Dose", "Super Intelligence", "Apathy",
        "Curse Artifact", "Power Taint", "Craw Wurm", "Ornithopter", "Glorious Anthem"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes priority, with no attackers or blockers, until player `p`'s `part` of a later turn
/// with an empty stack, or until a player is asked something other than priority.
fn until(t: &mut T, p: usize, part: Part) -> Option<(usize, Asked)> {
    let turn = t.g.turn;
    for _ in 0..1000 {
        if t.g.turn != turn && t.g.active == p && t.g.part == part && t.g.stack.is_empty() { return None; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => match t.g.asked() {
                Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
                other => return other,
            },
        }
    }
    panic!("did not reach player {p}'s {part:?}");
}

/// Passes priority until the game is at `part` (of any turn, possibly this one) with an empty
/// stack, or until a player is asked something other than priority.
fn to(t: &mut T, part: Part) -> Option<(usize, Asked)> {
    for _ in 0..1000 {
        if t.g.part == part && t.g.stack.is_empty() { return None; }
        match t.g.asked() {
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            other => return other,
        }
    }
    panic!("did not reach {part:?}");
}

/// Player 0 casts `aura` on player 1's `creature`.
fn enchant(aura: &str, mana: &str, creature: &str) -> (T, ObjId) {
    enchant_on(Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &[creature]), aura, mana, creature)
}

/// Player 0 casts `aura` on player 1's `permanent`, on `board`.
fn enchant_on(board: Board, aura: &str, mana: &str, permanent: &str) -> (T, ObjId) {
    let mut t = board.hand(0, &[aura]).build();
    let target = t.find_in(1, Zone::Battlefield, permanent);
    t.mana(0, mana).cast(0, aura, vec![Tgt::Object(target)], mana_pool(mana)).unwrap();
    t.resolve();
    cite!(["303.4a"]; assert_eq!(t.g.obj(t.find_in(0, Zone::Battlefield, aura)).attached_to, Some(Target::Object(target))));
    (t, target)
}

// Rules: 503.1a, 303.4
// Given: player 0's Stab Wound ("Enchanted creature gets -2/-2. At the beginning of the upkeep
// of enchanted creature's controller, that player loses 2 life.") on player 1's Craw Wurm.
// When: player 1's upkeep comes, then player 0's.
// Expect: the Wurm is 4/2; player 1 loses 2 in their upkeep, and nothing in player 0's.
#[test]
fn r503_1a_stab_wound_in_the_enchanted_creatures_controllers_upkeep() {
    let (mut t, wurm) = enchant("Stab Wound", "{2}{B}", "Craw Wurm");
    cite!(["613.4c"]; assert_eq!((t.g.power(wurm), t.g.toughness(wurm)), (Some(4), Some(2))));
    assert!(until(&mut t, 1, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 18)));
    assert!(until(&mut t, 0, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 18)));
}

// Rules: 503.1a, 122.1
// Given: player 0's Festering Wound ("At the beginning of your upkeep, you may put an infection
// counter on this Aura. At the beginning of the upkeep of enchanted creature's controller, this
// Aura deals X damage to that player, where X is the number of infection counters on this
// Aura.") on player 1's Craw Wurm.
// When: player 1's upkeep; player 0's, where they put a counter; player 1's again.
// Expect: 0 damage first; player 0 is asked in their own upkeep; then player 1 takes 1, and
// player 0 none.
#[test]
fn r503_1a_festering_wound_counter_in_yours_damage_in_theirs() {
    let (mut t, _) = enchant("Festering Wound", "{1}{B}", "Craw Wurm");
    let wound = t.find_in_battlefield("Festering Wound");
    assert!(until(&mut t, 1, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!(t.g.players[1].life, 20));
    let asked = until(&mut t, 0, Part::Draw);
    cite!(["503.1a"]; assert!(matches!(asked, Some((0, Asked::May))), "{asked:?}"));
    cite!(["503.1a"]; assert_eq!(t.g.part, Part::Upkeep));
    t.answer(0, Answer::Yes).unwrap();
    assert!(until(&mut t, 1, Part::Draw).is_none());
    cite!(["122.1"]; assert_eq!(t.g.counters(wound).get("infection"), Some(&1)));
    cite!(["503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 19)));
}

// Rules: 118.12, 701.26a
// Given: player 0's Mind Whip ("At the beginning of the upkeep of enchanted creature's
// controller, that player may pay {3}. If they don't, this Aura deals 2 damage to that player
// and you tap that creature.") on player 1's Craw Wurm.
// When: in player 1's upkeep they decline.
// Expect: player 1 takes 2 and the Wurm, untapped in the untap step, is tapped by player 0.
#[test]
fn r118_12_mind_whip_hurts_and_taps_unless_paid() {
    let (mut t, wurm) = enchant("Mind Whip", "{2}{B}{B}", "Craw Wurm");
    let asked = until(&mut t, 1, Part::Draw);
    cite!(["118.12"]; assert!(matches!(asked, Some((1, Asked::Pay { .. }))), "{asked:?}"));
    t.answer(1, Answer::No).unwrap();
    assert!(to(&mut t, Part::Draw).is_none());
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 18));
    cite!(["701.26a"]; assert!(t.g.obj(wurm).tapped));
}

// Rules: 118.12, 701.21a, 603.6c
// Given: player 0's Slow Motion ("At the beginning of the upkeep of enchanted creature's
// controller, that player sacrifices that creature unless they pay {2}. When this Aura is put
// into a graveyard from the battlefield, return it to its owner's hand.") on player 1's Craw
// Wurm.
// When: in player 1's upkeep they decline.
// Expect: the Wurm goes to player 1's graveyard and Slow Motion returns to player 0's hand.
#[test]
fn r603_6c_slow_motion_sacrifices_and_returns_to_hand() {
    let (mut t, _) = enchant("Slow Motion", "{2}{U}", "Craw Wurm");
    let asked = until(&mut t, 1, Part::Draw);
    cite!(["118.12"]; assert!(matches!(asked, Some((1, Asked::Pay { .. }))), "{asked:?}"));
    t.answer(1, Answer::No).unwrap();
    assert!(to(&mut t, Part::Draw).is_none());
    t.expect().rules(["701.21a", "603.6c"]).zone(1, Zone::Graveyard, &["Craw Wurm"]).contains(0, Zone::Hand, "Slow Motion").zone(0, Zone::Graveyard, &[]).check();
}


// Rules: 503.1a, 122.1
// Given: player 0's Essence Flare ("Enchanted creature gets +2/+0. At the beginning of the
// upkeep of enchanted creature's controller, put a -0/-1 counter on that creature.") on player
// 1's Craw Wurm (6/4).
// When: player 1's upkeep; then player 0's.
// Expect: 8/4; then 8/3 with one counter; still one after player 0's upkeep.
#[test]
fn r503_1a_essence_flare_a_counter_in_that_players_upkeep() {
    let (mut t, wurm) = enchant("Essence Flare", "{U}", "Craw Wurm");
    let shrink = |t: &T| t.g.counters(wurm).get("-0/-1").copied().unwrap_or(0);
    cite!(["613.4c"]; assert_eq!((t.g.power(wurm), t.g.toughness(wurm)), (Some(8), Some(4))));
    assert!(until(&mut t, 1, Part::Draw).is_none());
    cite!(["503.1a", "122.1"]; assert_eq!((shrink(&t), t.g.toughness(wurm)), (1, Some(3))));
    assert!(until(&mut t, 0, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!(shrink(&t), 1));
}

// Rules: 502.3, 503.1a
// Given: player 1 controls Ornithopter, tapped; player 0 holds Numbing Dose ("Enchant artifact
// or creature. Enchanted permanent doesn't untap during its controller's untap step. At the
// beginning of the upkeep of enchanted permanent's controller, that player loses 1 life.").
// When: player 0 enchants the Ornithopter; player 1's turn comes, then player 0's.
// Expect: it stays tapped; player 1 loses 1, player 0 nothing.
#[test]
fn r502_3_numbing_dose_on_a_tapped_artifact() {
    let (mut t, thopter) = enchant_on(Board::new(2).fill(10).at(Part::PrecombatMain).tapped(1, &["Ornithopter"]), "Numbing Dose", "{3}{U}{U}", "Ornithopter");
    assert!(until(&mut t, 1, Part::Draw).is_none());
    cite!(["502.3"]; assert!(t.g.obj(thopter).tapped));
    assert!(until(&mut t, 0, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 19)));
}

// Rules: 503.1a, 121.1
// Given: player 0's Super Intelligence ("At the beginning of the upkeep of enchanted creature's
// controller, that player draws a card.") on player 1's Craw Wurm; both hands empty.
// When: player 1's turn goes to its main phase; then player 0's.
// Expect: player 1 holds two (upkeep and draw step); player 0 one.
#[test]
fn r503_1a_super_intelligence_draws_for_that_player() {
    let (mut t, _) = enchant("Super Intelligence", "{U}", "Craw Wurm");
    assert!(until(&mut t, 1, Part::PrecombatMain).is_none());
    cite!(["503.1a", "121.1"]; assert_eq!(t.g.players[1].hand.len(), 2));
    assert!(until(&mut t, 0, Part::PrecombatMain).is_none());
    cite!(["503.1a"]; assert_eq!(t.g.players[0].hand.len(), 1));
}

// Rules: 502.3, 701.9a
// Given: player 1 controls Craw Wurm, tapped, and holds Grizzly Bears; player 0 holds Apathy
// ("Enchanted creature doesn't untap during its controller's untap step. At the beginning of
// the upkeep of enchanted creature's controller, that player may discard a card at random. If
// the player does, untap that creature.").
// When: player 0 enchants the Wurm; in player 1's upkeep they discard.
// Expect: still tapped after the untap step; the Bears are discarded and the Wurm untaps.
#[test]
fn r502_3_apathy_untaps_for_a_random_discard() {
    let (mut t, wurm) = enchant_on(Board::new(2).fill(10).at(Part::PrecombatMain).tapped(1, &["Craw Wurm"]).hand(1, &["Grizzly Bears"]), "Apathy", "{U}", "Craw Wurm");
    let asked = until(&mut t, 1, Part::Draw);
    cite!(["502.3"]; assert!(t.g.obj(wurm).tapped));
    cite!(["503.1a"]; assert!(matches!(asked, Some((1, Asked::May))), "{asked:?}"));
    t.answer(1, Answer::Yes).unwrap();
    assert!(to(&mut t, Part::Draw).is_none());
    cite!(["701.9a"]; assert!(!t.g.obj(wurm).tapped));
    t.expect().rules(["701.9a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 503.1a, 118.12
// Given: player 0's Curse Artifact ("Enchant artifact. At the beginning of the upkeep of
// enchanted artifact's controller, this Aura deals 2 damage to that player unless they
// sacrifice that artifact.") on player 1's Ornithopter.
// When: in player 1's upkeep they keep it; in their next, they sacrifice it.
// Expect: player 1 takes 2 the first time; the second, the Ornithopter and the Curse are in
// the graveyards and player 1 is still at 18.
#[test]
fn r118_12_curse_artifact_damage_unless_sacrificed() {
    let (mut t, _) = enchant("Curse Artifact", "{2}{B}{B}", "Ornithopter");
    let asked = until(&mut t, 1, Part::Draw);
    cite!(["118.12"]; assert!(matches!(asked, Some((1, Asked::May | Asked::Pay { .. }))), "{asked:?}"));
    t.answer(1, Answer::No).unwrap();
    assert!(to(&mut t, Part::Draw).is_none());
    cite!(["118.12"]; assert_eq!(t.g.players[1].life, 18));
    let asked = until(&mut t, 1, Part::Draw);
    match asked {
        Some((1, Asked::May)) => { t.answer(1, Answer::Yes).unwrap(); }
        Some((1, Asked::Pay { .. })) => { t.answer(1, Answer::Pay { plan: vec![], with: None, tapped: vec![] }).unwrap(); }
        other => panic!("{other:?}"),
    }
    assert!(to(&mut t, Part::Draw).is_none());
    t.expect().rules(["118.12", "701.21a", "303.4c"]).life(1, 18).zone(1, Zone::Graveyard, &["Ornithopter"]).zone(0, Zone::Graveyard, &["Curse Artifact"]).check();
}

// Rules: 503.1a, 118.12, 303.4a
// Given: player 1 controls Glorious Anthem; player 0's Power Taint ("Enchant enchantment. At the
// beginning of the upkeep of enchanted enchantment's controller, that player loses 2 life
// unless they pay {2}.") on it.
// When: in player 1's upkeep they decline to pay; then player 0's upkeep.
// Expect: player 1 loses 2; player 0 is asked nothing and loses nothing.
#[test]
fn r503_1a_power_taint_the_enchanted_enchantments_controller_pays() {
    let (mut t, _) = enchant("Power Taint", "{1}{U}", "Glorious Anthem");
    let asked = until(&mut t, 1, Part::Draw);
    cite!(["118.12"]; assert!(matches!(asked, Some((1, Asked::Pay { .. }))), "{asked:?}"));
    t.answer(1, Answer::No).unwrap();
    assert!(until(&mut t, 0, Part::Draw).is_none());
    cite!(["503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 18)));
}
