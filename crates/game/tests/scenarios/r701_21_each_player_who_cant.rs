//! "Each player sacrifices a creature or planeswalker of their choice. Each player who can't
//! discards a card." (Plaguecrafter), "Each player discards a card. Each opponent who can't
//! loses 3 life." (Liliana, Waker of the Dead): the next instruction is for the players who
//! couldn't do the first (701.21a, 701.9a). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Plaguecrafter", "Momentum Breaker", "Liliana, Waker of the Dead", "Grizzly Bears", "Lightning Bolt", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve, each player choosing the first of what they're asked to choose.
fn resolve(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Priority(_) => return,
            Boundary::Question(p, Asked::Objects { among, count, .. } | Asked::Discard { among, count }) => {
                t.answer(p, Answer::Objects(among[..count.min(among.len())].to_vec())).unwrap();
            }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            other => panic!("unexpected boundary {other:?}"),
        }
    }
}

fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    v.sort();
    v
}

// Rules: 701.21a, 701.9a
// Given: player 0 controls Grizzly Bears and holds Plaguecrafter and Lightning Bolt; player 1
// controls no creature or planeswalker and holds an Island.
// When: player 0 casts Plaguecrafter and its trigger resolves.
// Expect: player 0 sacrifices a creature and discards nothing; player 1, who can't sacrifice
// one, discards the Island.
#[test]
fn r701_21a_plaguecrafter_has_the_player_who_cant_sacrifice_discard() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Plaguecrafter", "Lightning Bolt"])
        .hand(1, &["Island"]).build();
    t.mana(0, "{2}{B}").cast(0, "Plaguecrafter", vec![], mana_pool("{2}{B}")).unwrap();
    resolve(&mut t);
    cite!(["701.21a"]; assert_eq!(t.g.players[0].graveyard.len(), 1, "player 0 sacrificed one creature"));
    cite!(["701.9a"]; assert_eq!(names(&t, &t.g.players[0].hand), ["Lightning Bolt"]));
    cite!(["701.21a", "701.9a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Island"]));
}

// Rules: 701.9a, 119.3
// Given: player 0 controls Liliana, Waker of the Dead (4 loyalty) and holds Lightning Bolt;
// player 1's hand is empty.
// When: player 0 activates its +1 ("Each player discards a card. Each opponent who can't loses
// 3 life.").
// Expect: player 0 discards the Bolt and loses no life; player 1, who can't discard, loses 3.
#[test]
fn r701_9a_liliana_has_the_opponent_who_cant_discard_lose_life() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Liliana, Waker of the Dead"]).counters("Liliana, Waker of the Dead", "loyalty", 4)
        .hand(0, &["Lightning Bolt"]).build();
    t.activate(0, "Liliana, Waker of the Dead", 0, vec![], mana_pool("")).unwrap();
    resolve(&mut t);
    cite!(["701.9a"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Lightning Bolt"]));
    cite!(["119.3"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 17)));
}
