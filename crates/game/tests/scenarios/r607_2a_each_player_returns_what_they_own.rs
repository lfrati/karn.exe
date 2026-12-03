//! "When this enchantment leaves the battlefield, each player returns to the battlefield all
//! cards they own exiled with it." (Parallax Wave, Parallax Tide): the cards its linked ability
//! exiled (607.2a), every one put onto the battlefield by its owner, under its owner's control
//! (110.2a), all at once.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Parallax Wave", "Parallax Tide", "Disenchant", "Grizzly Bears", "Hill Giant", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Parallax Wave cast and resolved by player 0, who controls Hill Giant and holds Disenchant;
/// player 1 controls Grizzly Bears.
fn wave() -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Parallax Wave", "Disenchant"])
        .battlefield(0, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).build();
    t.mana(0, "{2}{W}{W}").cast(0, "Parallax Wave", vec![], mana_pool("{2}{W}{W}")).unwrap();
    t.resolve();
    t
}

fn disenchant(t: &mut T) {
    let wave = t.find_in(0, Zone::Battlefield, "Parallax Wave");
    t.mana(0, "{1}{W}").cast(0, "Disenchant", vec![Tgt::Object(wave)], mana_pool("{1}{W}")).unwrap();
}

fn controller_of(t: &T, name: &str) -> Option<usize> {
    t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == name).map(|o| t.g.obj(*o).controller)
}

// Rules: 607.2a, 110.2a, 610.3
// Given: Parallax Wave with five fade counters.
// When: player 0 exiles player 1's Grizzly Bears and their own Hill Giant with it, then
// destroys it.
// Expect: each creature returns under its owner's control; the Wave is in the graveyard.
#[test]
fn r607_2a_parallax_wave_returns_each_card_to_its_owner() {
    let mut t = wave();
    let wave = t.find_in(0, Zone::Battlefield, "Parallax Wave");
    cite!(["702.32a"]; assert_eq!(t.g.counters(wave).get("fade"), Some(&5)));
    t.activate(0, "Parallax Wave", 1, vec!["Grizzly Bears".into()], mana_pool("")).unwrap();
    t.resolve();
    t.activate(0, "Parallax Wave", 1, vec!["Hill Giant".into()], mana_pool("")).unwrap();
    t.resolve();
    cite!(["607.2a"]; assert_eq!((controller_of(&t, "Grizzly Bears"), controller_of(&t, "Hill Giant")), (None, None)));
    cite!(["607.2a"]; assert_eq!(t.g.counters(wave).get("fade"), Some(&3)));
    disenchant(&mut t);
    t.resolve();
    cite!(["607.2a", "110.2a"]; assert_eq!((controller_of(&t, "Grizzly Bears"), controller_of(&t, "Hill Giant")), (Some(1), Some(0))));
    t.expect().rules(["607.2a"]).zone(0, Zone::Graveyard, &["Disenchant", "Parallax Wave"]).check();
}

// Rules: 607.2a, 400.7
// Given: Parallax Wave.
// When: its ability is activated at Grizzly Bears and, in response, player 0 destroys it.
// Expect: its leaves-the-battlefield ability resolves first, with nothing exiled yet; the Bears
// are then exiled and stay in exile.
#[test]
fn r607_2a_parallax_wave_gone_before_it_exiles_leaves_the_card_exiled() {
    let mut t = wave();
    t.activate(0, "Parallax Wave", 1, vec!["Grizzly Bears".into()], mana_pool("")).unwrap();
    disenchant(&mut t);
    t.resolve();
    cite!(["607.2a", "400.7"]; assert_eq!(controller_of(&t, "Grizzly Bears"), None));
    cite!(["607.2a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
}

// Rules: 607.2a, 110.2a
// Given: player 0 controls Parallax Tide, player 1 a Forest.
// When: player 0 exiles the Forest with it, then destroys the Tide.
// Expect: the Forest returns under player 1's control.
#[test]
fn r607_2a_parallax_tide_returns_the_land() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Parallax Tide", "Disenchant"]).battlefield(1, &["Forest"]).build();
    t.mana(0, "{2}{U}{U}").cast(0, "Parallax Tide", vec![], mana_pool("{2}{U}{U}")).unwrap();
    t.resolve();
    t.activate(0, "Parallax Tide", 1, vec!["Forest".into()], mana_pool("")).unwrap();
    t.resolve();
    cite!(["607.2a"]; assert_eq!(controller_of(&t, "Forest"), None));
    t.mana(0, "{1}{W}").cast(0, "Disenchant", vec!["Parallax Tide".into()], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    cite!(["607.2a", "110.2a"]; assert_eq!(controller_of(&t, "Forest"), Some(1)));
}
