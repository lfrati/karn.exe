//! "Cast any number of …": none of the cards, or one after another, each cast as the effect is
//! applied, the rest offered again after each (608.2g). The last cast is the first to resolve
//! (405.2). Every card is read from its Oracle text.
use crate::support::{Board, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{Move, ObjId, Target, Zone};

fn offered(t: &mut T, p: usize) -> Vec<ObjId> {
    match t.g.asked() { Some((who, Asked::Cast { cards })) if who == p => cards, other => panic!("not an offer to cast: {other:?}") }
}
fn names(t: &T, cards: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = cards.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra Ablaze", "Izzet Chemister", "Lightning Bolt", "Shock", "Counterspell", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Chandra Ablaze (loyalty 7) with these cards in player 0's graveyard, her −7 activated and
/// on to the offer: "Cast any number of red instant and/or sorcery cards from your graveyard
/// without paying their mana costs."
fn ablaze() -> T {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Chandra Ablaze"]).counters("Chandra Ablaze", "loyalty", 7)
        .graveyard(0, &["Lightning Bolt", "Shock", "Counterspell", "Grizzly Bears"]).build();
    t.activate(0, "Chandra Ablaze", 2, vec![], mana_pool("")).unwrap();
    t.pass_all();
    t
}

#[test]
fn r608_2g_each_red_instant_is_cast_one_after_another() {
    let mut t = ablaze();
    let cards = offered(&mut t, 0);
    cite!(["601.3e"]; assert_eq!(names(&t, &cards), ["Lightning Bolt", "Shock"]));
    let bolt = t.find_in(0, Zone::Graveyard, "Lightning Bolt");
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    // what is left is offered again
    let cards = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(names(&t, &cards), ["Shock"]));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: cards[0], targets: vec![vec![Target::Player(1)]] }));
    // both on the stack, the Shock on top (405.2)
    cite!(["405.2"]; assert_eq!(t.g.stack.len(), 2));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 15));
}

#[test]
fn r608_2g_after_one_cast_the_rest_may_be_declined() {
    let mut t = ablaze();
    let bolt = t.find_in(0, Zone::Graveyard, "Lightning Bolt");
    let _ = offered(&mut t, 0);
    t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["608.2g"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Shock")));
}

/// Izzet Chemister (haste): "{R}, {T}: Exile target instant or sorcery card from your
/// graveyard." then, on player 0's next turn, "{1}{R}, {T}, Sacrifice this creature: Cast any
/// number of cards exiled with this creature without paying their mana costs."
#[test]
fn r608_2g_the_cards_exiled_with_it_are_cast_after_it_is_sacrificed() {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Izzet Chemister"]).graveyard(0, &["Lightning Bolt"]).build();
    t.mana(0, "{R}");
    t.activate(0, "Izzet Chemister", 1, vec![crate::support::on(0, Zone::Graveyard, "Lightning Bolt")], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["406.6"]; assert_eq!(names(&t, &t.g.exile), ["Lightning Bolt"]));
    t.to_no_combat(1, ir::Part::PrecombatMain);
    t.to_no_combat(0, ir::Part::PrecombatMain);
    t.mana(0, "{1}{R}");
    t.activate(0, "Izzet Chemister", 2, vec![], mana_pool("CR")).unwrap();
    t.pass_all();
    let cards = offered(&mut t, 0);
    cite!(["607.2a", "608.2g"]; assert_eq!(names(&t, &cards), ["Lightning Bolt"]));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: cards[0], targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
}
