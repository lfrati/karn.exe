//! "Put into a graveyard from your library / from anywhere" (68b21aa) with Oracle cards, on
//! the cases the tests of r603_6c_put_into_graveyard_from_library left:
//! - Kozilek, Butcher of Truth discarded with another card: the whole graveyard is shuffled
//!   back (113.6k).
//! - Ulamog, the Infinite Gyre countered: put there from the stack, it shuffles too.
//! - Kozilek milled with Rest in Peace, and Emrakul, the Aeons Torn milled with an opponent's
//!   Leyline of the Void: exiled instead, they never reach the graveyard and nothing shuffles.
//! - Gaea's Blessing milled with other cards: all of them are put there before it shuffles (its
//!   ruling); discarded, it stays.
//! - Narcomoeba milled by an opponent's spell still triggers: the card was put into its owner's
//!   graveyard from their library.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Kozilek, Butcher of Truth", "Ulamog, the Infinite Gyre", "Emrakul, the Aeons Torn", "Gaea's Blessing", "Narcomoeba", "Mind Rot",
        "Counterspell", "Thought Scour", "Rest in Peace", "Leyline of the Void", "Grizzly Bears", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn named(t: &T, zone: &[ObjId], name: &str) -> usize { zone.iter().filter(|o| t.g.obj(**o).chars.name == name).count() }

/// Pass priority until the stack is empty: "you may" is answered `may`; cards to discard or
/// order are taken as offered; targets are the next of `targets`.
fn drive(t: &mut T, may: bool, targets: Vec<Target>) {
    let mut targets = targets.into_iter();
    for _ in 0..60 {
        match t.settle() {
            Boundary::Priority(_) if t.g.stack.is_empty() => return,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            Boundary::Question(p, asked) => {
                let mv = match asked {
                    Asked::May => Move::Choose(if may { Answer::Yes } else { Answer::No }),
                    Asked::Discard { among, count } => Move::Discard(among[..count].to_vec()),
                    Asked::Objects { among, count, .. } => Move::Choose(Answer::Objects(among[..count].to_vec())),
                    Asked::OrderCards { cards, .. } => Move::Choose(Answer::Objects(cards)),
                    Asked::Order(abilities) => Move::Order((0..abilities.len()).collect()),
                    Asked::Targets { .. } => Move::ChooseTargets(vec![vec![targets.next().expect("a target")]]),
                    other => panic!("{other:?}"),
                };
                t.g.act(p, mv).unwrap();
            }
            other => panic!("{other:?}"),
        }
    }
    panic!("never settled");
}

// Rules: 603.6c, 113.6k, 701.9a
// Given: player 0 holds Kozilek, Butcher of Truth ("When Kozilek is put into a graveyard from
// anywhere, its owner shuffles their graveyard into their library.") and Forest, with Grizzly
// Bears in their graveyard; player 1 holds Mind Rot ("Target player discards two cards.").
// When: player 1 makes player 0 discard both.
// Expect: Kozilek's trigger shuffles the whole graveyard, the Forest and the Bears too, into
// player 0's library.
#[test]
fn r113_6k_kozilek_discarded_shuffles_the_graveyard_back() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).hand(0, &["Kozilek, Butcher of Truth", "Forest"]).graveyard(0, &["Grizzly Bears"])
        .hand(1, &["Mind Rot"]).build();
    let library = t.g.players[0].library.len();
    t.mana(1, "{2}{B}").cast(1, "Mind Rot", vec![Tgt::Player(0)], mana_pool("{2}{B}")).unwrap();
    drive(&mut t, true, vec![]);
    cite!(["603.6c", "113.6k"]; assert!(t.g.players[0].graveyard.is_empty() && t.g.players[0].hand.is_empty()));
    cite!(["603.6c", "113.6k"]; assert_eq!(t.g.players[0].library.len(), library + 3));
}

// Rules: 603.6c, 701.6a
// Given: player 0 holds Ulamog, the Infinite Gyre ("When you cast this spell, destroy target
// permanent. ... When Ulamog is put into a graveyard from anywhere, its owner shuffles their
// graveyard into their library."); player 1 controls Forest and holds Counterspell.
// When: player 0 casts Ulamog, its cast trigger aimed at the Forest; player 1 counters Ulamog.
// Expect: Ulamog, put into the graveyard from the stack, is shuffled into player 0's library.
#[test]
fn r603_6c_ulamog_countered_shuffles_itself_back() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Ulamog, the Infinite Gyre"]).battlefield(1, &["Forest"])
        .hand(1, &["Counterspell"]).build();
    let forest = t.find_in_battlefield("Forest");
    let library = t.g.players[0].library.len();
    t.mana(0, "{11}").cast(0, "Ulamog, the Infinite Gyre", vec![], mana_pool("{11}")).unwrap();
    if let Some((0, Asked::Targets { .. })) = t.g.asked() { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(forest)]])).unwrap(); }
    let ulamog = t.g.stack.iter().copied().find(|o| t.g.obj(*o).chars.name == "Ulamog, the Infinite Gyre").expect("Ulamog on the stack");
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{U}{U}").cast(1, "Counterspell", vec![Tgt::Object(ulamog)], mana_pool("{U}{U}")).unwrap();
    drive(&mut t, true, vec![]);
    cite!(["603.6c"]; assert_eq!(named(&t, &t.g.players[0].library, "Ulamog, the Infinite Gyre"), 1));
    cite!(["603.6c"]; assert!(t.g.players[0].graveyard.is_empty()));
    cite!(["603.6c"]; assert_eq!(t.g.players[0].library.len(), library + 1));
}

// Rules: 614.1a, 603.6c
// Given: player 0 controls Rest in Peace ("If a card or token would be put into a graveyard
// from anywhere, exile it instead."), with Kozilek on top of their library; on another board,
// player 1 controls Leyline of the Void ("If a card would be put into an opponent's graveyard
// from anywhere, exile it instead.") and Emrakul, the Aeons Torn is on top of player 0's
// library. Player 0 holds Thought Scour ("Target player mills two cards. Draw a card.").
// When: player 0 mills themselves.
// Expect: the Eldrazi is exiled and never reaches a graveyard: no shuffle, the library two
// cards shorter (and one drawn).
#[test]
fn r614_1a_an_eldrazi_milled_into_exile_does_not_shuffle() {
    for (eldrazi, ours, theirs) in [("Kozilek, Butcher of Truth", "Rest in Peace", "Forest"), ("Emrakul, the Aeons Torn", "Forest", "Leyline of the Void")] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &[ours]).battlefield(1, &[theirs]).library(0, &[eldrazi])
            .hand(0, &["Thought Scour"]).build();
        let library = t.g.players[0].library.len();
        t.mana(0, "{U}").cast(0, "Thought Scour", vec![Tgt::Player(0)], mana_pool("{U}")).unwrap();
        drive(&mut t, true, vec![]);
        cite!(["614.1a"]; case: eldrazi; assert_eq!(named(&t, &t.g.exile, eldrazi), 1));
        cite!(["603.6c"]; case: eldrazi; assert_eq!(t.g.players[0].library.len(), library - 3));
    }
}

// Rules: 603.2c, 113.6k
// Given: Gaea's Blessing ("When this card is put into your graveyard from your library,
// shuffle your graveyard into your library.") is second from the top of player 0's library,
// under Grizzly Bears; player 0 holds Thought Scour and has Forest in their graveyard.
// When: player 0 mills themselves two cards.
// Expect: the Bears are put there too before the shuffle (its ruling); the trigger resolves
// after Thought Scour, so the Forest, the Bears, Gaea's Blessing and Thought Scour are all
// shuffled in, and the graveyard is empty.
#[test]
fn r113_6k_gaeas_blessing_milled_shuffles_the_cards_milled_with_it() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).library(0, &["Grizzly Bears", "Gaea's Blessing"]).graveyard(0, &["Forest"])
        .hand(0, &["Thought Scour"]).build();
    let library = t.g.players[0].library.len();
    t.mana(0, "{U}").cast(0, "Thought Scour", vec![Tgt::Player(0)], mana_pool("{U}")).unwrap();
    drive(&mut t, true, vec![]);
    // the trigger resolves after Thought Scour, which is in the graveyard by then
    cite!(["113.6k"]; assert!(t.g.players[0].graveyard.is_empty()));
    cite!(["113.6k"]; assert_eq!(t.g.players[0].library.len(), library - 2 + 4 - 1));
}

// Rules: 603.2, 113.6k
// Given: player 0 holds Gaea's Blessing and Forest, with Grizzly Bears in their graveyard;
// player 1 holds Mind Rot.
// When: player 1 makes player 0 discard both.
// Expect: no trigger: put there from the hand, Gaea's Blessing, the Forest and the Bears stay.
#[test]
fn r603_2_gaeas_blessing_discarded_does_not_shuffle() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).hand(0, &["Gaea's Blessing", "Forest"]).graveyard(0, &["Grizzly Bears"])
        .hand(1, &["Mind Rot"]).build();
    t.mana(1, "{2}{B}").cast(1, "Mind Rot", vec![Tgt::Player(0)], mana_pool("{2}{B}")).unwrap();
    drive(&mut t, true, vec![]);
    cite!(["603.2"]; assert_eq!(t.g.players[0].graveyard.len(), 3));
}

// Rules: 603.2, 113.6k, 110.2
// Given: Narcomoeba ("When this card is put into your graveyard from your library, you may put
// it onto the battlefield.") is on top of player 0's library; player 1 holds Thought Scour.
// When: player 1 mills player 0.
// Expect: Narcomoeba triggers for player 0, its owner, and enters under player 0's control.
#[test]
fn r603_2_narcomoeba_milled_by_an_opponent_enters_under_its_owners_control() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).library(0, &["Narcomoeba"]).hand(1, &["Thought Scour"]).build();
    t.mana(1, "{U}").cast(1, "Thought Scour", vec![Tgt::Player(0)], mana_pool("{U}")).unwrap();
    drive(&mut t, true, vec![]);
    let narcomoeba = t.find_in_battlefield("Narcomoeba");
    cite!(["603.2", "110.2"]; assert_eq!(t.g.controller(narcomoeba), 0));
}
