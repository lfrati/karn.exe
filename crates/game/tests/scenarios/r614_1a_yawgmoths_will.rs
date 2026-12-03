//! Yawgmoth's Will ("Until end of turn, you may play lands and cast spells from your
//! graveyard. If a card would be put into your graveyard from anywhere this turn, exile that
//! card instead."): a permission lasting until the turn ends (611.2a), playing each card by
//! every other rule of playing it (305.2, 601.3), and a replacement of where a card of its
//! controller's would go (614.1a) — not where another player's card would.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Yawgmoth's Will", "Gaea's Will", "Magus of the Will", "Lightning Bolt", "Shock", "Mountain", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Yawgmoth's Will in their precombat main phase, with these cards in their
/// graveyard; each player controls Grizzly Bears, and player 1 holds Shock.
fn will(graveyard: &[&str]) -> T {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Yawgmoth's Will"]).graveyard(0, graveyard)
        .battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).hand(1, &["Shock"]).build();
    t.mana(0, "{2}{B}").cast(0, "Yawgmoth's Will", vec![], mana_pool("CCB")).unwrap();
    t.resolve();
    t
}

fn bolt_from_graveyard(t: &mut T, p: usize, target: Target) -> Result<(), String> {
    let bolt = t.find_in(p, Zone::Graveyard, "Lightning Bolt");
    t.mana(p, "{R}");
    t.g.act(p, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: bolt, targets: vec![vec![target]] }))).map(|_| ())
}

// Rules: 611.2a, 305.2, 614.1a
// Given: Lightning Bolt and Mountain in player 0's graveyard.
// When: player 0 casts Yawgmoth's Will, plays the Mountain from the graveyard, and casts the
// Bolt from it at player 1.
// Expect: both may be played; the Bolt deals 3 and is exiled as it would be put into the
// graveyard, and so is Yawgmoth's Will itself; the land play is the one of the turn.
#[test]
fn r611_2a_yawgmoths_will_plays_from_the_graveyard_and_exiles_what_would_go_there() {
    let mut t = will(&["Lightning Bolt", "Mountain"]);
    cite!(["614.1a"]; assert!(t.g.players[0].graveyard.iter().all(|c| t.g.obj(*c).chars.name != "Yawgmoth's Will"), "Yawgmoth's Will is exiled as it would be put into the graveyard"));
    let mountain = t.find_in(0, Zone::Graveyard, "Mountain");
    cite!(["611.2a", "305.2"]; ok: t.g.act(0, Move::PlayLand(mountain)));
    cite!(["611.2a"]; ok: bolt_from_graveyard(&mut t, 0, Target::Player(1)));
    t.resolve();
    t.expect().rules(["611.2a", "614.1a"]).life(1, 17)
        .zone(0, Zone::Battlefield, &["Grizzly Bears", "Mountain"]).zone(0, Zone::Graveyard, &[])
        .zone(0, Zone::Exile, &["Yawgmoth's Will", "Lightning Bolt"]).check();
}

// Rules: 614.1a
// Given: Yawgmoth's Will resolved; each player controls Grizzly Bears.
// When: player 0 casts Shock on their own Bears, then Lightning Bolt on player 1's.
// Expect: player 0's Bears and both spells are exiled; player 1's Bears go to player 1's
// graveyard: the replacement is of player 0's graveyard only.
#[test]
fn r614_1a_yawgmoths_will_exiles_only_its_controllers_cards() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Yawgmoth's Will", "Shock", "Lightning Bolt"])
        .battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).build();
    t.mana(0, "{2}{B}").cast(0, "Yawgmoth's Will", vec![], mana_pool("CCB")).unwrap();
    t.resolve();
    let (mine, theirs) = (t.find_in(0, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Grizzly Bears"));
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Object(mine)], mana_pool("R")).unwrap();
    t.resolve();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(theirs)], mana_pool("R")).unwrap();
    t.resolve();
    t.expect().rules(["614.1a"]).zone(0, Zone::Graveyard, &[]).zone(0, Zone::Exile, &["Yawgmoth's Will", "Shock", "Lightning Bolt", "Grizzly Bears"])
        .zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 611.2a, 514.2
// Given: Lightning Bolt in player 0's graveyard; Yawgmoth's Will resolved in player 0's turn.
// When: the turn ends; in player 1's turn player 1's Shock targets player 0's Bears, and in
// response player 0 tries to cast the Bolt from the graveyard.
// Expect: the cast is refused: the permission ended with the turn; the Bears go to player 0's
// graveyard: the replacement too lasted only that turn.
#[test]
fn r611_2a_yawgmoths_will_ends_with_the_turn() {
    let mut t = will(&["Lightning Bolt"]);
    t.to_no_combat(1, Part::PrecombatMain);
    let mine = t.find_in(0, Zone::Battlefield, "Grizzly Bears");
    t.mana(1, "{R}").cast(1, "Shock", vec![Tgt::Object(mine)], mana_pool("R")).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    cite!(["611.2a", "514.2"]; refused("no rule or effect lets you"): bolt_from_graveyard(&mut t, 0, Target::Player(1)));
    t.g.players[0].pool = Default::default();
    t.resolve();
    t.expect().rules(["611.2a"]).zone(0, Zone::Graveyard, &["Lightning Bolt", "Grizzly Bears"]).check();
}
