//! Review of "you may exile a nonland card from it until this creature leaves the battlefield"
//! (419fab6) past the r610_3 checks: the Bat gone before its trigger resolves exiles nothing (its
//! ruling, 610.3b); the Bat returned to its owner's hand gives the card back to its owner, and only
//! that card. Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Deep-Cavern Bat", "Shock", "Unsummon", "Grizzly Bears", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn names(t: &T, cards: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = cards.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    v.sort();
    v
}

/// Player 0 casts Deep-Cavern Bat; its trigger targets player 1, who holds Grizzly Bears, Forest
/// and `answer`, and player 0 passes with it on the stack.
fn bat_trigger(answer: &str) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Deep-Cavern Bat"]).hand(1, &["Grizzly Bears", "Forest", answer]).build();
    t.mana(0, "{1}{B}").cast(0, "Deep-Cavern Bat", vec![], mana_pool("{1}{B}")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t
}

// Rules: 610.3b, 608.2d
// Given: player 1 holds Grizzly Bears, Forest and Shock.
// When: with the Bat's trigger on the stack, player 1 Shocks the Bat; the trigger resolves and, if
// asked, player 0 chooses the Bears.
// Expect: nothing is exiled (its ruling): player 1 holds the Bears and the Forest, the Bat is in
// the graveyard.
#[test]
fn r610_3b_the_bat_gone_before_its_trigger_resolves_exiles_nothing() {
    let mut t = bat_trigger("Shock");
    let bat = t.find_in_battlefield("Deep-Cavern Bat");
    let shock = t.find_in(1, Zone::Hand, "Shock");
    t.mana(1, "{R}");
    t.g.act(1, paid("R", Move::Cast { card: shock, targets: vec![vec![Target::Object(bat)]] })).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::OptionalObjects { among, .. }) => {
                let bears = among.iter().copied().find(|o| t.g.obj(*o).chars.name == "Grizzly Bears");
                t.answer(0, Answer::OptionalObjects(bears.map(|b| vec![b]))).unwrap();
            }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["610.3b"]; assert_eq!(names(&t, &t.g.players[1].hand), vec!["Forest", "Grizzly Bears"]));
    cite!(["610.3b"]; assert!(t.g.exile.is_empty()));
    t.expect().rules(["610.3b"]).contains(0, Zone::Graveyard, "Deep-Cavern Bat").check();
}

// Rules: 610.3, 400.7
// Given: player 1 holds Grizzly Bears, Forest and Unsummon.
// When: the trigger resolves and player 0 exiles the Bears; then player 1 returns the Bat to its
// owner's hand with Unsummon.
// Expect: the Bears return to player 1's hand, as a new object; player 0 holds the Bat and not the
// Bears; the Forest stays in player 1's hand; nothing is left in exile.
#[test]
fn r610_3_the_bat_bounced_gives_the_card_back_to_its_owner() {
    let mut t = bat_trigger("Unsummon");
    let bears = t.find_in(1, Zone::Hand, "Grizzly Bears");
    let Boundary::Question(0, Asked::OptionalObjects { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.answer(0, Answer::OptionalObjects(Some(vec![bears]))).unwrap().resolve();
    cite!(["610.3"]; assert_eq!(names(&t, &t.g.players[1].hand), vec!["Forest", "Unsummon"]));
    let bat = t.find_in_battlefield("Deep-Cavern Bat");
    t.g.act(0, Move::Pass).unwrap();
    let unsummon = t.find_in(1, Zone::Hand, "Unsummon");
    t.mana(1, "{U}");
    t.g.act(1, paid("U", Move::Cast { card: unsummon, targets: vec![vec![Target::Object(bat)]] })).unwrap();
    t.resolve();
    cite!(["610.3"]; assert_eq!(names(&t, &t.g.players[1].hand), vec!["Forest", "Grizzly Bears"]));
    cite!(["400.7"]; assert_ne!(t.find_in(1, Zone::Hand, "Grizzly Bears"), bears));
    cite!(["610.3"]; assert_eq!(names(&t, &t.g.players[0].hand), vec!["Deep-Cavern Bat"]));
    assert!(t.g.exile.is_empty());
}
