//! "Return a nonland card of an opponent's choice from your graveyard to your hand" (Tasigur,
//! the Golden Fang): its controller chooses an opponent as it resolves, and that opponent
//! chooses the card (608.2d). "Return a creature card at random from your graveyard to your
//! hand" (Haunted Fengraf), "Exile an instant or sorcery card with mana value 3 or less from
//! your graveyard at random" (Storm of Memories): no one chooses, as of a discard at random
//! (701.9b).
use crate::support::*;
use game::state::{Answer, Choice, Decision};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Tasigur, the Golden Fang", "Haunted Fengraf", "Storm of Memories", "Make a Wish", "Moldgraf Monstrosity", "Murder", "Hill Giant", "Lightning Bolt", "Giant Growth", "Grizzly Bears", "Fact or Fiction"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, p: usize, zone: Zone) -> Vec<String> {
    let cards = match zone { Zone::Hand => &t.g.players[p].hand, Zone::Graveyard => &t.g.players[p].graveyard, _ => unreachable!() };
    let mut names: Vec<String> = cards.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

/// Tasigur on player 0's battlefield, Lightning Bolt and a Forest on top of their library and
/// Giant Growth and a Mountain in their graveyard; its ability activated and passed to.
fn tasigur(players: usize) -> T {
    let mut t = Board::new(players).at(Part::PrecombatMain).battlefield(0, &["Tasigur, the Golden Fang"])
        .library(0, &["Lightning Bolt", "Forest"]).graveyard(0, &["Giant Growth", "Mountain"]).build();
    t.mana(0, "{2}{G}{G}").activate(0, "Tasigur, the Golden Fang", 1, vec![], mana_pool("{2}{G}{G}")).unwrap();
    for _ in 0..players {
        let Some((p, Asked::Priority)) = t.g.asked() else { break };
        t.g.act(p, Move::Pass).unwrap();
    }
    // the two milled cards are put into the graveyard in an order of player 0's (404.3)
    if let Some(Decision::Choose { player: 0, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() {
        t.answer(0, Answer::Objects(cards)).unwrap();
    }
    t
}

// Rules: 608.2d
// Given: three players; Tasigur's ability resolving.
// When: player 0 mills two and chooses player 2.
// Expect: player 0 chooses between their opponents alone; player 2 then chooses among the
// nonland cards of player 0's graveyard, the milled Bolt among them, and the one chosen is
// returned.
#[test]
fn r608_2d_tasigur_an_opponent_chooses_the_card() {
    let mut t = tasigur(3);
    cite!(["608.2d"]; assert!(matches!(&t.g.decision, Some(Decision::Choose { player: 0, choice: Choice::Player { among } }) if among == &[1, 2]), "{:?}", t.g.decision));
    cite!(["608.2d"]; refused("choose one of the players offered (608.2d)"): t.g.clone().act(0, Move::Choose(Answer::Player(0))));
    t.answer(0, Answer::Player(2)).unwrap();
    let (bolt, growth) = (t.find_in(0, Zone::Graveyard, "Lightning Bolt"), t.find_in(0, Zone::Graveyard, "Giant Growth"));
    let Some(Decision::Choose { player: 2, choice: Choice::Objects { among, count: 1, .. } }) = &t.g.decision else { panic!("{:?}", t.g.decision) };
    let mut among = among.clone();
    among.sort();
    let mut nonland = vec![bolt, growth];
    nonland.sort();
    cite!(["608.2d"]; assert_eq!(among, nonland));
    t.answer(2, Answer::Objects(vec![bolt])).unwrap();
    t.resolve();
    cite!(["608.2d"]; assert_eq!(names(&t, 0, Zone::Hand), ["Lightning Bolt"]));
    t.expect().rules(["608.2d"]).zone(0, Zone::Graveyard, &["Forest", "Giant Growth", "Mountain"]).check();
}

// Rules: 608.2d
// Given: two players; Tasigur's ability resolving.
// When: it mills two.
// Expect: player 1, the only opponent, chooses the card at once.
#[test]
fn r608_2d_tasigur_the_only_opponent_chooses() {
    let mut t = tasigur(2);
    cite!(["608.2d"]; assert!(matches!(&t.g.decision, Some(Decision::Choose { player: 1, choice: Choice::Objects { count: 1, .. } })), "{:?}", t.g.decision));
    t.choose(1, &["Giant Growth"]).unwrap();
    t.resolve();
    t.expect().rules(["608.2d"]).zone(0, Zone::Hand, &["Giant Growth"]).check();
}

// Rules: 701.9b, 608.2d
// Given: Haunted Fengraf; player 0's graveyard holds Grizzly Bears, a Forest and Lightning
// Bolt.
// When: its last ability is activated and resolves.
// Expect: no one is asked; the Bears, the only creature card, are returned.
#[test]
fn r701_9b_haunted_fengraf_returns_a_creature_card_at_random() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Haunted Fengraf"])
        .graveyard(0, &["Grizzly Bears", "Forest", "Lightning Bolt"]).build();
    t.mana(0, "{3}").activate(0, "Haunted Fengraf", 1, vec![], mana_pool("{3}")).unwrap();
    t.resolve();
    cite!(["701.9b"]; assert_eq!(names(&t, 0, Zone::Hand), ["Grizzly Bears"]));
    t.expect().rules(["701.9b"]).zone(0, Zone::Graveyard, &["Forest", "Haunted Fengraf", "Lightning Bolt"]).check();
}

// Rules: 701.9b
// Given: Haunted Fengraf; player 0's graveyard holds two Grizzly Bears and a Forest.
// When: its last ability resolves.
// Expect: no one is asked; one of the Bears is returned.
#[test]
fn r701_9b_haunted_fengraf_picks_one_of_several() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Haunted Fengraf"])
        .graveyard(0, &["Grizzly Bears", "Grizzly Bears", "Forest"]).build();
    t.mana(0, "{3}").activate(0, "Haunted Fengraf", 1, vec![], mana_pool("{3}")).unwrap();
    t.resolve();
    cite!(["701.9b"]; assert_eq!(names(&t, 0, Zone::Hand), ["Grizzly Bears"]));
    t.expect().rules(["701.9b"]).zone(0, Zone::Graveyard, &["Forest", "Grizzly Bears", "Haunted Fengraf"]).check();
}

// Rules: 701.9b, 608.2g, 614.1a
// Given: player 0's graveyard holds Lightning Bolt, Grizzly Bears and Fact or Fiction (mana
// value 4).
// When: player 0 casts Storm of Memories, the first spell of the turn.
// Expect: the Bolt, the only card that fits, is exiled; player 0 casts it at player 1 without
// paying for it; it is exiled again as it resolves.
#[test]
fn r701_9b_storm_of_memories_exiles_and_casts_the_one_that_fits() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Storm of Memories"])
        .graveyard(0, &["Lightning Bolt", "Grizzly Bears", "Fact or Fiction"]).build();
    t.mana(0, "{2}{R}{R}{R}").cast(0, "Storm of Memories", vec![], mana_pool("{2}{R}{R}{R}")).unwrap();
    let bolt = loop {
        match t.g.asked() {
            Some((0, Asked::Cast { cards })) => break cards[0],
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    };
    cite!(["701.9b"]; assert_eq!(t.g.obj(bolt).chars.name, "Lightning Bolt"));
    t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["614.1a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt")));
    t.expect().rules(["701.9b", "614.1a"]).zone(0, Zone::Graveyard, &["Fact or Fiction", "Grizzly Bears", "Storm of Memories"]).check();
}

// Rules: 701.9b
// Given: player 0's graveyard holds Grizzly Bears, Hill Giant and a Forest.
// When: player 0 casts Make a Wish ("Return two cards at random from your graveyard to your
// hand.").
// Expect: no one is asked; two of the three are returned, and one stays with Make a Wish.
#[test]
fn r701_9b_make_a_wish_returns_two_at_random() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Make a Wish"])
        .graveyard(0, &["Grizzly Bears", "Hill Giant", "Forest"]).build();
    t.mana(0, "{3}{G}").cast(0, "Make a Wish", vec![], mana_pool("{3}{G}")).unwrap();
    t.resolve();
    cite!(["701.9b"]; assert_eq!(t.g.players[0].hand.len(), 2));
    cite!(["701.9b"]; assert_eq!(t.g.players[0].graveyard.len(), 2));
    cite!(["701.9b"]; assert!(names(&t, 0, Zone::Graveyard).contains(&"Make a Wish".to_string())));
}

// Rules: 701.9b, 603.10a
// Given: player 0 controls Moldgraf Monstrosity ("When this creature dies, exile it, then return
// two creature cards at random from your graveyard to the battlefield."); their graveyard holds
// Grizzly Bears, Hill Giant and a Forest.
// When: player 0 destroys it with Murder.
// Expect: the Monstrosity is exiled first, so it is not among those returned; both creature
// cards return to the battlefield.
#[test]
fn r701_9b_moldgraf_monstrosity_returns_two_creature_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Moldgraf Monstrosity"]).hand(0, &["Murder"])
        .graveyard(0, &["Grizzly Bears", "Hill Giant", "Forest"]).build();
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec!["Moldgraf Monstrosity".into()], mana_pool("{1}{B}{B}")).unwrap();
    t.resolve();
    let mut on: Vec<String> = t.g.battlefield.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    on.sort();
    cite!(["701.9b"]; assert_eq!(on, ["Grizzly Bears", "Hill Giant"]));
    cite!(["603.10a"]; assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Moldgraf Monstrosity")));
    t.expect().rules(["701.9b"]).zone(0, Zone::Graveyard, &["Forest", "Murder"]).check();
}
