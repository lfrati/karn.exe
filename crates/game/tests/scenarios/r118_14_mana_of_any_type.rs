//! "You may cast that card for as long as it remains exiled, and mana of any type can be spent
//! to cast that spell." (Hostage Taker): a permission to cast an exiled card, with which mana
//! is spent as though it were colorless mana or mana of any color (118.14, 609.4b). Only on a
//! spell cast that way; the cost itself is unchanged.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Hostage Taker", "Reno and Rude", "Cruelclaw's Heist", "Grizzly Bears", "Murder", "Savvy Trader"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn cast_card(t: &mut T, p: usize, card: ObjId, pool: &str) -> Result<(), String> {
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets: vec![] }))).map(|_| ())
}

/// Player 0 casts Hostage Taker, exiling player 1's Grizzly Bears: (Taker, the exiled Bears).
fn taken(extra: &[&str]) -> (T, ObjId, ObjId) {
    let mut hand = vec!["Hostage Taker"];
    hand.extend_from_slice(extra);
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &hand).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{U}{B}").cast(0, "Hostage Taker", vec![], mana_pool("CCUB")).unwrap();
    t.settle();
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.resolve();
    let taker = t.find_in_battlefield("Hostage Taker");
    let exiled = *t.g.exile.last().unwrap();
    assert_eq!(t.g.obj(exiled).chars.name, "Grizzly Bears");
    (t, taker, exiled)
}

// Rules: 118.14, 609.4b, 610.3
// Given: player 0's Hostage Taker exiled player 1's Grizzly Bears ({1}{G}).
// When: player 0 casts the Bears from exile, paying with {U}{B}.
// Expect: mana of any type pays it; the Bears enter under player 0's control.
#[test]
fn r118_14_hostage_taker_casts_the_exiled_card_with_mana_of_any_type() {
    let (mut t, _, bears) = taken(&[]);
    t.mana(0, "{U}{B}");
    cite!(["118.14", "609.4b"]; ok: cast_card(&mut t, 0, bears, "UB"));
    t.resolve();
    let now = t.find_in_battlefield("Grizzly Bears");
    cite!(["118.14"]; assert_eq!((t.g.controller(now), t.g.obj(now).owner), (0, 1)));
}

// Rules: 118.14, 611.2b
// Given: player 0's Hostage Taker exiled player 1's Grizzly Bears.
// When: the turn ends; in player 0's next precombat main phase, player 0 casts the Bears with
// {W}{W}.
// Expect: "for as long as it remains exiled": the permission outlasts the turn; the Bears are
// cast.
#[test]
fn r611_2b_hostage_taker_for_as_long_as_it_remains_exiled() {
    let (mut t, _, bears) = taken(&[]);
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{W}{W}");
    cite!(["611.2b"]; ok: cast_card(&mut t, 0, bears, "WW"));
    t.resolve();
    cite!(["611.2b"]; assert_eq!(t.g.controller(t.find_in_battlefield("Grizzly Bears")), 0));
}

// Rules: 118.14, 609.4b
// Given: player 0 holds Grizzly Bears of their own and has cast Hostage Taker.
// When: player 0 casts the Bears from their hand with {U}{B}.
// Expect: refused: mana of any type is spent only on the spell cast with the permission.
#[test]
fn r118_14_only_the_spell_cast_that_way() {
    let (mut t, _, _) = taken(&["Grizzly Bears"]);
    t.mana(0, "{U}{B}");
    let own = t.find_in(0, Zone::Hand, "Grizzly Bears");
    cite!(["118.14"]; refused("the supplied mana does not pay that cost"): cast_card(&mut t, 0, own, "UB"));
}

// Rules: 610.3, 400.7
// Given: player 0's Hostage Taker exiled player 1's Grizzly Bears.
// When: player 0 casts Murder on the Taker before casting the Bears.
// Expect: the Bears return to the battlefield under player 1's control; the permission doesn't
// follow the new object (400.7).
#[test]
fn r610_3_hostage_taker_leaves_and_the_card_returns() {
    let (mut t, taker, bears) = taken(&["Murder"]);
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(taker)], mana_pool("CBB")).unwrap();
    t.resolve();
    let back = t.find_in_battlefield("Grizzly Bears");
    cite!(["610.3"]; assert_eq!(t.g.controller(back), 1));
    cite!(["400.7"]; assert!(t.g.obj(bears).zone != Zone::Exile && t.g.permission_grants(back).is_empty()));
}

// Rules: 611.2b, 305.1
// Given: player 0 holds Savvy Trader; a Forest is in player 0's graveyard.
// When: the Trader enters, exiling the Forest; in player 0's next turn, player 0 plays the
// Forest from exile.
// Expect: "You may play that card for as long as it remains exiled": a land too, in a later
// turn; the Forest is on the battlefield.
#[test]
fn r611_2b_savvy_trader_plays_the_land_a_turn_later() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Savvy Trader"]).graveyard(0, &["Forest"]).build();
    let forest = t.find_in(0, Zone::Graveyard, "Forest");
    t.mana(0, "{3}{G}").cast(0, "Savvy Trader", vec![], mana_pool("CCCG")).unwrap();
    t.settle();
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(forest)]])).unwrap();
    t.resolve();
    let exiled = *t.g.exile.last().unwrap();
    assert_eq!(t.g.obj(exiled).chars.name, "Forest");
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["611.2b", "305.1"]; ok: t.g.act(0, Move::PlayLand(exiled)));
    t.expect().rules(["611.2b"]).zone(0, Zone::Battlefield, &["Savvy Trader", "Forest"]).check();
}
