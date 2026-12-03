//! Review of Approach of the Second Sun (98da842) past r104_2a_approach_of_the_second_sun: the
//! second must be cast from the hand (a countered first one cast again from the graveyard with
//! Yawgmoth's Will does not win, and goes into the library), an opponent's Approach is not one
//! "you've cast", and with fewer than six other cards in the library it goes to the bottom (its
//! rulings). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Approach of the Second Sun", "Cancel", "Yawgmoth's Will"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn approach(t: &mut T, p: usize, card: ObjId) {
    t.g.players[p].pool = mana_pool("CCCCCCW");
    t.g.act(p, paid("CCCCCCW", Move::Cast { card, targets: vec![] })).unwrap();
}

// Rules: 104.2a, 601.2a, 401.4
// Given: player 0 holds Approach of the Second Sun and Yawgmoth's Will ("Until end of turn, you
// may play lands and cast spells from your graveyard. If a card would be put into your
// graveyard from anywhere this turn, exile it instead."); player 1 holds Cancel.
// When: player 0 casts Approach and player 1 counters it; player 0 casts Yawgmoth's Will, then
// the Approach from their graveyard.
// Expect: the second was cast from the graveyard, not the hand: no one wins; it goes seventh
// from the top of the library and player 0 gains 7 life.
#[test]
fn r104_2a_a_second_approach_from_the_graveyard_does_not_win() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun", "Yawgmoth's Will"]).hand(1, &["Cancel"]).build();
    let first = t.find_in(0, Zone::Hand, "Approach of the Second Sun");
    approach(&mut t, 0, first);
    t.g.act(0, Move::Pass).unwrap();
    let spell = *t.g.stack.last().unwrap();
    let cancel = t.find_in(1, Zone::Hand, "Cancel");
    t.g.players[1].pool = mana_pool("CUU");
    t.g.act(1, paid("CUU", Move::Cast { card: cancel, targets: vec![vec![Target::Object(spell)]] })).unwrap();
    t.resolve();
    let will = t.find_in(0, Zone::Hand, "Yawgmoth's Will");
    t.g.players[0].pool = mana_pool("CCB");
    t.g.act(0, paid("CCB", Move::Cast { card: will, targets: vec![] })).unwrap();
    t.resolve();
    let again = t.find_in(0, Zone::Graveyard, "Approach of the Second Sun");
    approach(&mut t, 0, again);
    t.resolve();
    cite!(["104.2a"]; assert!(!t.g.players[0].lost && !t.g.players[1].lost));
    let library = &t.g.players[0].library;
    cite!(["104.2a", "401.4"]; assert_eq!(t.g.obj(library[library.len() - 7]).chars.name, "Approach of the Second Sun"));
    t.expect().rules(["104.2a"]).life(0, 27).check();
}

// Rules: 104.2a, 601.2a
// Given: on player 1's turn, player 1 casts Approach of the Second Sun; player 0 holds another.
// When: on player 0's turn, they cast theirs.
// Expect: player 1's Approach is not one player 0 cast: no one wins, and each gains 7 life.
#[test]
fn r104_2a_an_opponents_approach_does_not_count() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun"]).hand(1, &["Approach of the Second Sun"]).build();
    let theirs = t.find_in(1, Zone::Hand, "Approach of the Second Sun");
    approach(&mut t, 1, theirs);
    t.resolve();
    t.to_no_combat(0, Part::PrecombatMain);
    let mine = t.find_in(0, Zone::Hand, "Approach of the Second Sun");
    approach(&mut t, 0, mine);
    t.resolve();
    cite!(["104.2a", "601.2a"]; assert!(!t.g.players[0].lost && !t.g.players[1].lost));
    t.expect().rules(["104.2a"]).life(0, 27).life(1, 27).check();
}

// Rules: 401.4
// Given: player 0 holds Approach of the Second Sun, with three cards in their library.
// When: they cast it.
// Expect: it goes to the bottom of the library, under the three (its ruling).
#[test]
fn r401_4_approach_with_fewer_than_six_cards_goes_to_the_bottom() {
    let mut t = Board::new(2).fill(3).at(Part::PrecombatMain).hand(0, &["Approach of the Second Sun"]).build();
    let card = t.find_in(0, Zone::Hand, "Approach of the Second Sun");
    approach(&mut t, 0, card);
    t.resolve();
    let library = &t.g.players[0].library;
    cite!(["401.4"]; assert_eq!(library.len(), 4));
    cite!(["401.4"]; assert_eq!(t.g.obj(library[0]).chars.name, "Approach of the Second Sun"));
}
