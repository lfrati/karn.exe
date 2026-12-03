//! "Whenever a permanent you control enters tapped", "When this land enters untapped": a
//! trigger on the status a permanent had as it entered (110.5b, 603.2), which it keeps having
//! entered with though it untaps or taps since. Every card is read from its Oracle text.
use crate::support::{Board, T, cite};
use game::{Move, ObjId, Zone};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Amulet of Vigor", "Dwarven Mine", "Gingerbread Cabin", "Idyllic Grange", "Azorius Guildgate"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 plays the land `name` from their hand, and every trigger resolves.
fn play(t: &mut T, name: &str) -> ObjId {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.act(0, Move::PlayLand(card)).unwrap();
    t.resolve();
    t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == name).expect("the land")
}

fn dwarves(t: &T) -> usize {
    t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.subtypes.contains(&ir::Subtype::from_name("Dwarf").unwrap())).count()
}

/// Amulet of Vigor: "Whenever a permanent you control enters tapped, untap it."
#[test]
fn r603_2_a_permanent_that_enters_tapped_is_untapped() {
    let mut t = Board::new(2).battlefield(0, &["Amulet of Vigor"]).hand(0, &["Azorius Guildgate"]).build();
    let gate = play(&mut t, "Azorius Guildgate");
    cite!(["110.5b", "603.2"]; assert!(!t.g.obj(gate).tapped));
}

#[test]
fn r603_2_a_permanent_that_enters_untapped_does_not_trigger_it() {
    let mut t = Board::new(2).battlefield(0, &["Amulet of Vigor"]).hand(0, &["Forest"]).build();
    let card = t.find_in(0, Zone::Hand, "Forest");
    t.g.act(0, Move::PlayLand(card)).unwrap();
    cite!(["110.5b", "603.2"]; assert!(t.g.stack.is_empty()));
}

/// An opponent's tapped land: not a permanent its controller controls.
#[test]
fn r603_2_a_permanent_another_player_controls_does_not_trigger_it() {
    let mut t = Board::new(2).active(1).battlefield(0, &["Amulet of Vigor"]).hand(1, &["Azorius Guildgate"]).build();
    let card = t.find_in(1, Zone::Hand, "Azorius Guildgate");
    t.g.act(1, Move::PlayLand(card)).unwrap();
    cite!(["603.2"]; assert!(t.g.stack.is_empty()));
    cite!(["110.5b"]; assert!(t.g.obj(t.find_in_battlefield("Azorius Guildgate")).tapped));
}

/// Dwarven Mine: "This land enters tapped unless you control three or more other Mountains.
/// When this land enters untapped, create a 1/1 red Dwarf creature token."
#[test]
fn r603_2_a_land_that_enters_untapped_triggers() {
    let mut t = Board::new(2).battlefield(0, &["Mountain", "Mountain", "Mountain"]).hand(0, &["Dwarven Mine"]).build();
    let mine = play(&mut t, "Dwarven Mine");
    cite!(["614.1c"]; assert!(!t.g.obj(mine).tapped));
    cite!(["603.2"]; assert_eq!(dwarves(&t), 1));
}

#[test]
fn r603_2_a_land_that_enters_tapped_does_not_trigger_on_entering_untapped() {
    let mut t = Board::new(2).battlefield(0, &["Mountain", "Mountain"]).hand(0, &["Dwarven Mine"]).build();
    let mine = play(&mut t, "Dwarven Mine");
    cite!(["614.1c"]; assert!(t.g.obj(mine).tapped));
    cite!(["603.2"]; assert_eq!(dwarves(&t), 0));
}

/// With Amulet of Vigor the Mine enters tapped and is untapped: it still entered tapped.
#[test]
fn r603_2_untapped_since_it_still_entered_tapped() {
    let mut t = Board::new(2).battlefield(0, &["Amulet of Vigor"]).hand(0, &["Dwarven Mine"]).build();
    let mine = play(&mut t, "Dwarven Mine");
    cite!(["603.2"]; assert!(!t.g.obj(mine).tapped));
    cite!(["110.5b", "603.2"]; assert_eq!(dwarves(&t), 0));
}
