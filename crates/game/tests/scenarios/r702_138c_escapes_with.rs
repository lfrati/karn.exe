//! "This creature escapes with two +1/+1 counters on it": if it was cast with escape, the
//! permanent it becomes enters with them (702.138c, 614.1c); cast any other way, it doesn't.
//! Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::announcement::CastRoute;
use game::legal::Asked;
use game::{Move, ObjId, Target, Zone};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Woe Strider", "Ox of Agonas", "Phoenix of Ash", "Chainweb Aracnir", "Memnite", "Serra Angel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts `name` from their graveyard with escape, exiling the four Memnites there,
/// paying `mana`.
fn escape(t: &mut T, name: &str, mana: &str) -> Result<(), String> {
    let card = t.find_in(0, Zone::Graveyard, name);
    let paid: Vec<ObjId> = t.g.players[0].graveyard.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Memnite").collect();
    t.g.act(0, Move::Paying(mana_pool(mana), Box::new(Move::CastVia(CastRoute::Escape,
        Box::new(Move::WithCosts(vec![paid], Box::new(Move::Cast { card, targets: vec![] }))))))).map(|_| ())
}
fn plus_counters(t: &T, o: ObjId) -> u32 { t.g.counters(Target::Object(o)).get("+1/+1").copied().unwrap_or(0) }

/// Woe Strider: "Escape—{3}{B}{B}, Exile four other cards from your graveyard. … This
/// creature escapes with two +1/+1 counters on it."
#[test]
fn r702_138c_an_escaped_woe_strider_enters_with_two_counters() {
    let mut t = Board::new(2).fill(5).graveyard(0, &["Woe Strider", "Memnite", "Memnite", "Memnite", "Memnite"]).build();
    t.mana(0, "{3}{B}{B}");
    cite!(["702.138a"]; ok: escape(&mut t, "Woe Strider", "CCCBB"));
    t.resolve();
    let strider = t.find_in(0, Zone::Battlefield, "Woe Strider");
    cite!(["702.138c", "614.1c"]; assert_eq!(plus_counters(&t, strider), 2));
    cite!(["702.138c"]; assert_eq!((t.g.power(strider), t.g.toughness(strider)), (Some(5), Some(4))));
}

#[test]
fn r702_138c_a_woe_strider_cast_from_a_hand_enters_without_counters() {
    let mut t = Board::new(2).fill(5).hand(0, &["Woe Strider"]).build();
    t.mana(0, "{2}{B}");
    t.cast(0, "Woe Strider", vec![], mana_pool("CCB")).unwrap();
    t.resolve();
    let strider = t.find_in(0, Zone::Battlefield, "Woe Strider");
    cite!(["702.138c"]; assert_eq!(plus_counters(&t, strider), 0));
}

/// Chainweb Aracnir, escaped, with player 1's Serra Angel (4/4 flying) on the battlefield:
/// "When this creature enters, it deals damage equal to its power to target creature with
/// flying an opponent controls. … This creature escapes with three +1/+1 counters on it." It
/// has them as it enters, so its trigger reads power 4.
#[test]
fn r702_138c_an_escaped_aracnir_has_its_counters_when_its_trigger_resolves() {
    let mut t = Board::new(2).fill(5).graveyard(0, &["Chainweb Aracnir", "Memnite", "Memnite", "Memnite", "Memnite"])
        .battlefield(1, &["Serra Angel"]).build();
    t.mana(0, "{3}{G}{G}");
    cite!(["702.138a"]; ok: escape(&mut t, "Chainweb Aracnir", "CCCGG"));
    let angel = t.find_in(1, Zone::Battlefield, "Serra Angel");
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(angel)]])).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    let aracnir = t.find_in(0, Zone::Battlefield, "Chainweb Aracnir");
    cite!(["702.138c"]; assert_eq!(plus_counters(&t, aracnir), 3));
    cite!(["702.138c", "704.5g"]; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Serra Angel")));
}
