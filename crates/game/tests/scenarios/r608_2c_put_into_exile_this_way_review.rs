//! Review of "if a card is put into exile this way" (cb685c9) past r608_2c_put_into_exile_this_way:
//! a card exiled by another effect before Corpse Appraiser's trigger resolves was not put into
//! exile this way, and the trigger, its only target gone, does nothing (608.2b); with one card
//! in the library, that card is the one put into the hand. Every card is read from its Oracle
//! text.
use crate::support::*;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Corpse Appraiser", "Scavenging Ooze", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Corpse Appraiser ("When this creature enters, exile up to one target creature
/// card from a graveyard. If a card is put into exile this way, look at the top three cards of
/// your library, then put one of those cards into your hand and the rest into your graveyard.")
/// targeting the Grizzly Bears in player 1's graveyard.
fn appraiser(library: usize) -> (T, ObjId) {
    let mut t = Board::new(2).fill(library).at(Part::PrecombatMain).hand(0, &["Corpse Appraiser"]).graveyard(1, &["Grizzly Bears"])
        .battlefield(1, &["Scavenging Ooze"]).build();
    let bears = t.find_in(1, Zone::Graveyard, "Grizzly Bears");
    t.mana(0, "{U}{B}{R}").cast(0, "Corpse Appraiser", vec![], mana_pool("{U}{B}{R}")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap(); }
        other => panic!("expected player 0 to choose the trigger's target: {other:?}"),
    }
    (t, bears)
}

// Rules: 608.2b, 608.2c
// Given: as above; player 1 controls Scavenging Ooze ("{G}: Exile target card from a graveyard.
// If it was a creature card, put a +1/+1 counter on this creature and you gain 1 life.").
// When: in response to the trigger, player 1 exiles the Bears with the Ooze.
// Expect: the Bears is in exile, but not this way: the trigger does nothing, and player 0's
// hand, graveyard and library are as they were.
#[test]
fn r608_2b_a_card_exiled_by_another_effect_is_not_exiled_this_way() {
    let (mut t, bears) = appraiser(5);
    t.g.act(0, Move::Pass).unwrap();
    let ooze = t.find_in_battlefield("Scavenging Ooze");
    t.mana(1, "{G}");
    t.g.act(1, paid("G", Move::Activate { source: ooze, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] })).unwrap();
    t.resolve();
    cite!(["608.2b"]; assert!(t.g.stack.is_empty()));
    t.expect().rules(["608.2b", "608.2c"]).contains(1, Zone::Exile, "Grizzly Bears").zone(0, Zone::Hand, &[]).zone(0, Zone::Graveyard, &[]).life(1, 21).check();
    cite!(["608.2c"]; assert_eq!(t.g.players[0].library.len(), 5));
}

// Rules: 608.2c
// Given: as above, with one card in player 0's library.
// When: the trigger resolves.
// Expect: the Bears is exiled; player 0 looks at that one card and puts it into their hand;
// nothing goes to their graveyard.
#[test]
fn r608_2c_corpse_appraiser_with_one_card_in_the_library() {
    let (mut t, _) = appraiser(1);
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(0, Asked::Objects { among, .. }) => { assert_eq!(among.len(), 1); t.answer(0, Answer::Objects(among)).unwrap(); }
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.g.act(0, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    t.expect().rules(["608.2c"]).contains(1, Zone::Exile, "Grizzly Bears").zone(0, Zone::Graveyard, &[]).check();
    cite!(["608.2c"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[0].library.len()), (1, 0)));
}
