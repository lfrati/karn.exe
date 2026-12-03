//! "If this land would enter, sacrifice a Plains instead. If you do, put this land onto the
//! battlefield. If you don't, put it into its owner's graveyard." (Kjeldoran Outpost), "If this
//! artifact would enter, you may discard a land card instead. …" (Mox Diamond): a replacement
//! of the permanent's own entry (614.1c), its choice made before it enters (614.12a). Without
//! what it asks for, it is put into its owner's graveyard instead.
use crate::support::*;
use game::legal::Asked;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Kjeldoran Outpost", "Balduvian Trading Post", "Lotus Vale", "Mox Diamond", "Plains", "Mountain", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn play(t: &mut T, name: &str) {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.act(0, Move::PlayLand(card)).unwrap();
}

fn select(t: &mut T) -> (Vec<ObjId>, usize, usize) {
    match t.asked() {
        Some((0, Asked::Select { among, min, max })) => (among, min, max),
        other => panic!("expected the choice of what to give up for it to enter: {other:?}"),
    }
}

// Rules: 614.1c, 614.12a, 305.1
// Given: player 0's Plains on the battlefield; Kjeldoran Outpost in hand.
// When: player 0 plays the Outpost and sacrifices the Plains.
// Expect: the Plains must be chosen; it is sacrificed and the Outpost enters.
#[test]
fn r614_1c_kjeldoran_outpost_enters_when_a_plains_is_sacrificed() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Plains"]).hand(0, &["Kjeldoran Outpost"]).build();
    let plains = t.find_in_battlefield("Plains");
    play(&mut t, "Kjeldoran Outpost");
    let (among, min, max) = select(&mut t);
    cite!(["614.12a"]; assert_eq!((among, min, max), (vec![plains], 1, 1)));
    t.answer(0, Answer::Objects(vec![plains])).unwrap();
    t.expect().rules(["614.1c", "305.1"]).zone(0, Zone::Battlefield, &["Kjeldoran Outpost"]).zone(0, Zone::Graveyard, &["Plains"]).check();
}

// Rules: 614.1c, 305.2
// Given: no Plains; Kjeldoran Outpost in hand.
// When: player 0 plays it.
// Expect: nothing can be sacrificed: it is put into its owner's graveyard, nothing asked, and
// the land play is used.
#[test]
fn r614_1c_without_a_plains_it_is_put_into_the_graveyard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Mountain"]).hand(0, &["Kjeldoran Outpost", "Plains"]).build();
    play(&mut t, "Kjeldoran Outpost");
    let plains = t.find_in(0, Zone::Hand, "Plains");
    t.expect().rules(["614.1c"]).zone(0, Zone::Battlefield, &["Mountain"]).zone(0, Zone::Graveyard, &["Kjeldoran Outpost"]).check();
    cite!(["305.2"]; refused("you have played a land this turn (305.2)"): t.g.act(0, Move::PlayLand(plains)));
}

// Rules: 614.12a
// Given: player 0's tapped Mountain and untapped Mountain; Balduvian Trading Post in hand.
// When: player 0 plays the Trading Post.
// Expect: only the untapped Mountain may be sacrificed.
#[test]
fn r614_12a_balduvian_trading_post_offers_only_an_untapped_mountain() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).tapped(0, &["Mountain"]).battlefield(0, &["Mountain"]).hand(0, &["Balduvian Trading Post"]).build();
    let untapped = t.g.battlefield.iter().copied().find(|o| !t.g.obj(*o).tapped).unwrap();
    play(&mut t, "Balduvian Trading Post");
    let (among, _, _) = select(&mut t);
    cite!(["614.12a"]; assert_eq!(among, vec![untapped]));
    t.answer(0, Answer::Objects(vec![untapped])).unwrap();
    t.expect().rules(["614.1c"]).zone(0, Zone::Battlefield, &["Mountain", "Balduvian Trading Post"]).zone(0, Zone::Graveyard, &["Mountain"]).check();
}

// Rules: 614.1c
// Given: player 0's one untapped land; Lotus Vale in hand.
// When: player 0 plays Lotus Vale.
// Expect: two untapped lands can't be sacrificed: it is put into the graveyard and the land stays.
#[test]
fn r614_1c_lotus_vale_needs_two_untapped_lands() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Forest"]).hand(0, &["Lotus Vale"]).build();
    play(&mut t, "Lotus Vale");
    t.expect().rules(["614.1c"]).zone(0, Zone::Battlefield, &["Forest"]).zone(0, Zone::Graveyard, &["Lotus Vale"]).check();
}

// Rules: 614.1c, 608.3a, 701.9a
// Given: Mox Diamond and a Forest in player 0's hand.
// When: player 0 casts Mox Diamond; as it resolves, they discard the Forest.
// Expect: the Forest may be discarded or not; discarded, the Mox enters. Declined, the Mox is
// put into the graveyard and the Forest stays in hand.
#[test]
fn r614_1c_mox_diamond_enters_if_a_land_card_is_discarded() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Mox Diamond", "Forest"]).build();
    let forest = t.find_in(0, Zone::Hand, "Forest");
    t.cast(0, "Mox Diamond", vec![], mana_pool("")).unwrap();
    t.pass_all();
    let (among, min, max) = select(&mut t);
    cite!(["614.12a"]; assert_eq!((among, min, max), (vec![forest], 0, 1)));
    let mut declined = t.clone();
    t.answer(0, Answer::Objects(vec![forest])).unwrap();
    t.expect().rules(["614.1c", "701.9a"]).zone(0, Zone::Battlefield, &["Mox Diamond"]).zone(0, Zone::Graveyard, &["Forest"]).zone(0, Zone::Hand, &[]).check();
    declined.answer(0, Answer::Objects(vec![])).unwrap();
    declined.expect().rules(["614.1c"]).zone(0, Zone::Battlefield, &[]).zone(0, Zone::Graveyard, &["Mox Diamond"]).zone(0, Zone::Hand, &["Forest"]).check();
}
