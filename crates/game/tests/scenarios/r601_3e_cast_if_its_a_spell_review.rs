//! Review of "if it's an instant spell with mana value 2 or less" (0e1a222) past the r601_3e
//! check, with real cards and their rulings, on the side that must not change: an adventurer
//! card fits as the Adventure it may be cast as, and only as that (the ruling of Discover the
//! Impossible); a sorcery of mana value 1 doesn't fit; a card that fits but is declined goes to
//! the hand; Howltooth Hollow offers its card only when each player has no cards in hand. Every
//! card is read from its Oracle text.
use crate::support::*;
use game::card::CastAs;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Discover the Impossible", "Howltooth Hollow", "Bonecrusher Giant", "Ponder", "Lightning Bolt", "Memnite", "Ornithopter", "Swamp", "Plains"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn offered(t: &mut T) -> Option<Vec<ObjId>> {
    match t.g.asked() { Some((0, Asked::Cast { cards })) => Some(cards), _ => None }
}
fn hand(t: &T, p: usize) -> Vec<String> { t.g.players[p].hand.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect() }

/// Discover the Impossible cast by player 0, exiling `chosen` face down from the top five: "You
/// may cast the exiled card without paying its mana cost if it's an instant spell with mana
/// value 2 or less. If you don't, put that card into your hand."
fn discover(chosen: &str) -> (T, ObjId) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Discover the Impossible"])
        .library(0, &[chosen, "Memnite", "Ornithopter", "Swamp", "Plains"]).build();
    t.mana(0, "{2}{U}").cast(0, "Discover the Impossible", vec![], mana_pool("CCU")).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to exile") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == chosen).unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    let _ = t.settle();
    let exiled = t.g.exile.first().copied().or_else(|| t.g.players[0].hand.first().copied()).expect("the chosen card");
    (t, exiled)
}

// Rules: 601.3e, 715.3a
// Given: Discover the Impossible exiles Bonecrusher Giant (a 4/3 creature of mana value 3, with
// the Adventure Stomp, a {1}{R} instant: "Damage can't be prevented this turn. Stomp deals 2
// damage to any target.").
// When: the card is offered.
// Expect: it is offered, as Stomp fits; cast as the creature it is refused; cast as Stomp it
// deals 2 to player 1, and the card is exiled, not put into the hand.
#[test]
fn r601_3e_an_adventurer_card_fits_as_its_adventure() {
    let (mut t, giant) = discover("Bonecrusher Giant");
    cite!(["601.3e"]; assert_eq!(offered(&mut t), Some(vec![giant])));
    cite!(["601.3e"]; refused("cast that way, it is not a spell the effect describes (601.3e, 709.3a, 712.11c, 715.3a)"): t.g.clone().act(0, Move::Cast { card: giant, targets: vec![] }));
    cite!(["715.3a", "601.3e"]; ok: t.g.act(0, Move::CastAs(CastAs::Adventure, Box::new(Move::Cast { card: giant, targets: vec![vec![Target::Player(1)]] }))));
    t.resolve();
    cite!(["715.3a"]; assert_eq!(t.g.players[1].life, 18));
    cite!(["715.4"]; assert!(hand(&t, 0).is_empty() && t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Bonecrusher Giant")));
}

// Rules: 601.3e, 608.2c
// Given: Discover the Impossible exiles Ponder (a sorcery of mana value 1).
// Expect: it is not offered, and goes to player 0's hand.
#[test]
fn r601_3e_a_sorcery_of_mana_value_1_goes_to_the_hand() {
    let (mut t, _) = discover("Ponder");
    cite!(["601.3e"]; assert_eq!(offered(&mut t), None));
    cite!(["608.2c"]; assert_eq!(hand(&t, 0), ["Ponder"]));
}

// Rules: 608.2c
// Given: Discover the Impossible exiles Lightning Bolt.
// When: player 0 declines to cast it.
// Expect: "If you don't, put that card into your hand": the Bolt is in player 0's hand.
#[test]
fn r608_2c_a_bolt_declined_goes_to_the_hand() {
    let (mut t, _) = discover("Lightning Bolt");
    cite!(["601.3e"]; assert!(offered(&mut t).is_some()));
    t.answer(0, Answer::No).unwrap();
    t.resolve();
    cite!(["608.2c"]; assert_eq!(hand(&t, 0), ["Lightning Bolt"]));
    cite!(["608.2c"]; assert_eq!(t.g.players[1].life, 20));
}

/// Player 0's Howltooth Hollow, played the turn before, hid Lightning Bolt; each player drew a
/// Swamp in their turn, which player 1 played; player 0 plays theirs if `empty`. Then player 0
/// activates "{B}, {T}: You may play the exiled card without paying its mana cost if each player
/// has no cards in hand."
fn hollow(empty: bool) -> (T, ObjId) {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).hand(0, &["Howltooth Hollow"])
        .library(0, &["Lightning Bolt", "Memnite", "Ornithopter", "Plains", "Swamp"]).library(1, &["Swamp"]).build();
    let card = t.find_in(0, Zone::Hand, "Howltooth Hollow");
    t.g.act(0, Move::PlayLand(card)).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to hide") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == "Lightning Bolt").unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    t.resolve();
    let bolt = *t.g.exile.first().expect("the hidden card");
    t.to_no_combat(1, Part::PrecombatMain);
    let swamp = t.find_in(1, Zone::Hand, "Swamp");
    t.g.act(1, Move::PlayLand(swamp)).unwrap();
    t.to_no_combat(0, Part::PrecombatMain);
    if empty {
        let swamp = t.find_in(0, Zone::Hand, "Swamp");
        t.g.act(0, Move::PlayLand(swamp)).unwrap();
    }
    t.mana(0, "{B}").activate(0, "Howltooth Hollow", 3, vec![], mana_pool("B")).unwrap();
    let _ = t.settle();
    (t, bolt)
}

// Rules: 608.2c, 608.2g
// Given: Howltooth Hollow hid Lightning Bolt; neither player has a card in hand.
// Expect: the Bolt is offered and cast for free: player 1 goes to 17.
#[test]
fn r608_2c_howltooth_hollow_when_each_player_has_no_cards_in_hand() {
    let (mut t, bolt) = hollow(true);
    cite!(["608.2c"]; assert_eq!(offered(&mut t), Some(vec![bolt])));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
}

// Rules: 608.2c, 406.3
// Given: as above, but player 0 still holds their Swamp.
// Expect: nothing is offered; the Bolt stays exiled face down.
#[test]
fn r608_2c_howltooth_hollow_offers_nothing_while_a_player_holds_a_card() {
    let (mut t, bolt) = hollow(false);
    cite!(["608.2c"]; assert_eq!(offered(&mut t), None));
    cite!(["406.3"]; assert!(t.g.exile.contains(&bolt) && t.g.hidden(bolt).is_some()));
}
