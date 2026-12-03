//! "If a card is put into exile this way": whether the instruction before put any card there,
//! whatever its verb (608.2c). Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Corpse Appraiser", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts Corpse Appraiser ("When this creature enters, exile up to one target
/// creature card from a graveyard. If a card is put into exile this way, look at the top three
/// cards of your library, then put one of those cards into your hand and the rest into your
/// graveyard.") with a Grizzly Bears in player 1's graveyard.
fn appraiser(target: bool) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Corpse Appraiser"]).graveyard(1, &["Grizzly Bears"]).build();
    let bears = t.find_in(1, Zone::Graveyard, "Grizzly Bears");
    t.mana(0, "{U}{B}{R}").cast(0, "Corpse Appraiser", vec![], mana_pool("{U}{B}{R}")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![if target { vec![Target::Object(bears)] } else { vec![] }])).unwrap(); }
        other => panic!("expected player 0 to choose the trigger's target: {other:?}"),
    }
    t
}

// Rules: 608.2c
// Given: as above, the Bears targeted.
// When: the trigger resolves.
// Expect: the Bears is exiled, so player 0 looks at three cards, puts one into their hand and
// two into their graveyard.
#[test]
fn r608_2c_corpse_appraiser_looks_after_exiling_a_card() {
    let mut t = appraiser(true);
    let hand = t.g.players[0].hand.len();
    match t.settle() {
        Boundary::Question(0, Asked::Objects { among, count: 1, .. }) => {
            cite!(["608.2c"]; assert_eq!(among.len(), 3));
            t.answer(0, Answer::Objects(vec![among[0]])).unwrap();
        }
        other => panic!("expected player 0 to choose a card: {other:?}"),
    }
    // the two put into the graveyard, in an order of their owner's choosing (404.3)
    match t.settle() {
        Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.g.act(0, Move::Choose(Answer::Objects(cards))).unwrap(); }
        other => panic!("expected player 0 to order the graveyard: {other:?}"),
    }
    t.resolve();
    t.expect().rules(["608.2c"]).contains(1, Zone::Exile, "Grizzly Bears").check();
    cite!(["608.2c"]; assert_eq!(t.g.players[0].hand.len(), hand + 1));
    cite!(["608.2c"]; assert_eq!(t.g.players[0].graveyard.len(), 2));
}

// Rules: 608.2c
// Given: as above, no card targeted.
// When: the trigger resolves.
// Expect: no card is put into exile, so nothing else happens.
#[test]
fn r608_2c_corpse_appraiser_with_no_target_looks_at_nothing() {
    let mut t = appraiser(false);
    let hand = t.g.players[0].hand.len();
    t.resolve();
    cite!(["608.2c"]; assert_eq!(t.g.players[0].hand.len(), hand));
    cite!(["608.2c"]; assert!(t.g.players[0].graveyard.is_empty()));
    t.expect().rules(["608.2c"]).contains(1, Zone::Graveyard, "Grizzly Bears").check();
}
