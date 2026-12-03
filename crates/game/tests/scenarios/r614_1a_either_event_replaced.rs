//! One replacement of either of two events (614.1a): Anafenza, the Foremost's "If a nontoken
//! creature an opponent owns would die or a creature card not on the battlefield would be put
//! into an opponent's graveyard, exile that card instead." Every card is read from its Oracle
//! text.
use crate::support::{Board, T, cite, mana_pool, on, player};
use game::Zone;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Anafenza, the Foremost", "Lightning Bolt", "Mind Rot", "Raise the Alarm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, zone: &[game::ObjId]) -> Vec<String> {
    let mut names: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

fn bolt(t: &mut T, p: usize, name: &str) {
    t.mana(0, "{R}");
    t.cast(0, "Lightning Bolt", vec![on(p, Zone::Battlefield, name)], mana_pool("{R}")).unwrap();
    t.resolve();
}

#[test]
fn r614_1a_a_nontoken_creature_an_opponent_owns_dies_and_is_exiled() {
    let mut t = Board::new(2).battlefield(0, &["Anafenza, the Foremost"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Lightning Bolt"]).build();
    bolt(&mut t, 1, "Grizzly Bears");
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a"]; assert!(t.g.players[1].graveyard.is_empty()));
}

#[test]
fn r614_1a_a_creature_its_controller_owns_dies_as_usual() {
    let mut t = Board::new(2).battlefield(0, &["Anafenza, the Foremost", "Grizzly Bears"]).hand(0, &["Lightning Bolt"]).build();
    bolt(&mut t, 0, "Grizzly Bears");
    cite!(["614.1a"]; assert!(t.g.exile.is_empty()));
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Grizzly Bears", "Lightning Bolt"]));
}

/// Raise the Alarm, cast by the opponent: two 1/1 Soldier tokens, one of which is bolted.
#[test]
fn r614_1a_a_token_dies_as_usual() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Lightning Bolt"]).hand(1, &["Raise the Alarm"]).build();
    t.g.act(0, game::Move::Pass).unwrap();
    t.mana(1, "{1}{W}");
    t.cast(1, "Raise the Alarm", vec![], mana_pool("{1}{W}")).unwrap();
    t.resolve();
    let soldier = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).controller == 1).expect("a Soldier");
    t.mana(0, "{R}");
    let card = t.find_in(0, Zone::Hand, "Lightning Bolt");
    t.g.act(0, game::Move::Paying(mana_pool("{R}"), Box::new(game::Move::Cast { card, targets: vec![vec![game::Target::Object(soldier)]] }))).unwrap();
    t.resolve();
    cite!(["614.1a", "111.7"]; assert!(t.g.exile.is_empty()));
    cite!(["704.5d"]; assert!(!t.g.battlefield.contains(&soldier)));
}

/// Mind Rot: "Target player discards two cards."
#[test]
fn r614_1a_a_discarded_creature_card_is_exiled_and_another_card_is_not() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Anafenza, the Foremost"]).hand(0, &["Mind Rot"]).hand(1, &["Grizzly Bears", "Forest"]).build();
    t.mana(0, "{2}{B}");
    t.cast(0, "Mind Rot", vec![player(1)], mana_pool("{2}{B}")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.exile), ["Grizzly Bears"]));
    cite!(["614.1a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Forest"]));
}
