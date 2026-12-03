//! "You may cast the exiled card without paying its mana cost if it's an instant spell with
//! mana value 2 or less": a condition of the card cast, said after the cast, describes the
//! spell it may be cast as (601.3e): a card that would be no such spell is not offered, and
//! what follows "If you don't" happens. Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{Move, ObjId, Target};

fn offered(t: &mut T, player: usize) -> Option<Vec<ObjId>> {
    match t.g.asked() { Some((p, Asked::Cast { cards })) if p == player => Some(cards), _ => None }
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Discover the Impossible", "Lightning Bolt", "Counterspell", "Fact or Fiction", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Discover the Impossible cast by player 0 over these five cards, exiling `chosen` face
/// down: "You may cast the exiled card without paying its mana cost if it's an instant spell
/// with mana value 2 or less. If you don't, put that card into your hand."
fn discover(chosen: &str) -> (T, ObjId) {
    let mut t = Board::new(2).fill(5).hand(0, &["Discover the Impossible"])
        .library(0, &["Lightning Bolt", "Counterspell", "Fact or Fiction", "Grizzly Bears", "Memnite"]).build();
    t.mana(0, "{2}{U}");
    t.cast(0, "Discover the Impossible", vec![], mana_pool("CCU")).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to exile") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == chosen).unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    let _ = t.settle();
    let exiled = t.g.exile.first().copied().or_else(|| t.g.players[0].hand.first().copied()).expect("the chosen card");
    (t, exiled)
}

#[test]
fn r601_3e_an_instant_of_mana_value_2_exiled_face_down_is_cast() {
    let (mut t, bolt) = discover("Lightning Bolt");
    cite!(["601.3e"]; assert_eq!(offered(&mut t, 0), Some(vec![bolt])));
    cite!(["406.3a", "608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["608.2c"]; assert!(t.g.players[0].hand.is_empty()));
}

#[test]
fn r601_3e_an_instant_of_mana_value_4_goes_to_the_hand() {
    let (mut t, _) = discover("Fact or Fiction");
    cite!(["601.3e"]; assert_eq!(offered(&mut t, 0), None));
    let hand: Vec<String> = t.g.players[0].hand.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    cite!(["608.2c"]; assert_eq!(hand, ["Fact or Fiction"]));
}

#[test]
fn r601_3e_a_creature_goes_to_the_hand() {
    let (mut t, _) = discover("Grizzly Bears");
    cite!(["601.3e"]; assert_eq!(offered(&mut t, 0), None));
    let hand: Vec<String> = t.g.players[0].hand.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    cite!(["608.2c"]; assert_eq!(hand, ["Grizzly Bears"]));
}
