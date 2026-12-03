//! "You may play that card", "You may play the exiled card": a card an effect names is played
//! as the effect is applied. A spell is cast, ignoring timing (608.2g); a land is played,
//! whatever the phase or the stack, but only in its player's own turn and while they may play
//! a land (305.2a-b, 305.3). A card exiled face down is turned face up just before it is
//! played (406.3a). Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{Move, ObjId, Target, Zone};

fn offered(t: &mut T, player: usize) -> Vec<ObjId> {
    match t.g.asked() { Some((p, Asked::Cast { cards })) if p == player => cards, other => panic!("not an offer to play: {other:?}") }
}
fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Djinn of Wishes", "Fight Rigging", "Mosswort Bridge", "Craw Wurm", "Hill Giant", "Lightning Bolt", "Forest", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Djinn of Wishes, with three wish counters, over `top`: "{2}{U}{U}, Remove a wish counter
/// from this creature: Reveal the top card of your library. You may play that card without
/// paying its mana cost. If you don't, exile it." Activated by player 0 in `active`'s
/// precombat main phase; on to the offer, if there is one.
fn djinn(top: &str, active: usize, land_played: bool) -> T {
    let mut t = Board::new(2).fill(5).active(active).battlefield(0, &["Djinn of Wishes"]).library(0, &[top]).hand(0, &["Island"])
        .counters("Djinn of Wishes", "wish", 3).build();
    if land_played {
        let island = t.find_in(0, Zone::Hand, "Island");
        t.g.act(0, Move::PlayLand(island)).unwrap();
    }
    if active != 0 { t.g.act(active, Move::Pass).unwrap(); }
    t.mana(0, "{2}{U}{U}");
    t.activate(0, "Djinn of Wishes", 2, vec![], mana_pool("CCUU")).unwrap();
    let _ = t.settle();
    t
}

#[test]
fn r305_2a_a_land_is_played_as_the_effect_is_applied() {
    let mut t = djinn("Forest", 0, false);
    let forest = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(names(&t, &forest), ["Forest"]));
    cite!(["305.2a"]; ok: t.g.act(0, Move::PlayLand(forest[0])));
    t.resolve();
    cite!(["305.2a"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Forest")));
    // it was played: not exiled, and it is the land played this turn
    cite!(["608.2c"]; assert!(t.g.exile.is_empty()));
    cite!(["305.2a"]; assert!(t.g.players[0].land_played));
    let island = t.find_in(0, Zone::Hand, "Island");
    cite!(["305.2b"]; refused("you have played a land this turn (305.2)"): t.g.act(0, Move::PlayLand(island)));
}

#[test]
fn r305_2b_after_a_land_played_this_turn_the_land_is_not_offered() {
    let mut t = djinn("Forest", 0, true);
    cite!(["305.2b"]; assert!(!matches!(t.g.asked(), Some((_, Asked::Cast { .. })))));
    // not played: exiled
    cite!(["608.2c"]; assert_eq!(names(&t, &t.g.exile), ["Forest"]));
}

#[test]
fn r305_3_a_land_is_not_played_in_another_players_turn() {
    let mut t = djinn("Forest", 1, false);
    cite!(["305.3"]; assert!(!matches!(t.g.asked(), Some((_, Asked::Cast { .. })))));
    cite!(["608.2c"]; assert_eq!(names(&t, &t.g.exile), ["Forest"]));
}

#[test]
fn r608_2g_a_spell_is_cast_without_paying_its_mana_cost_in_another_players_turn() {
    let mut t = djinn("Lightning Bolt", 1, false);
    let bolt = offered(&mut t, 0);
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt[0], targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    cite!(["608.2c"]; assert!(t.g.exile.is_empty()));
}

#[test]
fn r608_2c_a_card_not_played_is_exiled() {
    let mut t = djinn("Lightning Bolt", 0, false);
    let _ = offered(&mut t, 0);
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    cite!(["608.2c"]; assert_eq!(names(&t, &t.g.exile), ["Lightning Bolt"]));
}

/// Fight Rigging cast by player 0, its hideaway 5 exiling `hidden` face down from the top
/// five, with Craw Wurm (6/4) on the battlefield; on to the beginning of combat, its trigger
/// putting a +1/+1 counter on the Wurm: "Then if you control a creature with power 7 or
/// greater, you may play the exiled card without paying its mana cost."
fn rigging(hidden: &str, land_played: bool) -> (T, ObjId) {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Craw Wurm"]).hand(0, &["Fight Rigging", "Island"])
        .library(0, &[hidden, "Memnite", "Ornithopter", "Shock", "Plains"]).build();
    if land_played {
        let island = t.find_in(0, Zone::Hand, "Island");
        t.g.act(0, Move::PlayLand(island)).unwrap();
    }
    t.mana(0, "{2}{G}");
    t.cast(0, "Fight Rigging", vec![], mana_pool("CCG")).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to hide") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == hidden).unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    t.resolve();
    let exiled = *t.g.exile.first().expect("the hidden card");
    cite!(["406.3"]; assert!(t.g.hidden(exiled).is_some()));
    // on to the beginning of combat: the trigger targets the Wurm
    t.pass_all();
    let wurm = t.find_in(0, Zone::Battlefield, "Craw Wurm");
    for _ in 0..10 {
        match t.g.asked() {
            Some((0, Asked::Targets { .. })) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(wurm)]])).unwrap(); break }
            Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
            other => panic!("unexpected {other:?}"),
        };
    }
    let _ = t.settle();
    (t, exiled)
}

#[test]
fn r406_3a_the_land_exiled_face_down_is_turned_face_up_and_played_in_combat() {
    let (mut t, exiled) = rigging("Forest", false);
    let cards = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(cards, [exiled]));
    cite!(["406.3a", "305.2a"]; ok: t.g.act(0, Move::PlayLand(exiled)));
    let _ = t.settle();
    let forest = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == "Forest");
    cite!(["406.3a", "305.2a"]; assert!(forest.is_some()));
    cite!(["305.2a"]; assert!(t.g.players[0].land_played));
}

#[test]
fn r305_2b_the_hidden_land_is_not_offered_after_a_land_played() {
    let (mut t, exiled) = rigging("Forest", true);
    cite!(["305.2b"]; assert!(!matches!(t.g.asked(), Some((_, Asked::Cast { .. })))));
    // it stays exiled face down
    cite!(["406.3"]; assert!(t.g.exile.contains(&exiled) && t.g.hidden(exiled).is_some()));
}

#[test]
fn r406_3a_the_spell_exiled_face_down_is_turned_face_up_and_cast_in_combat() {
    let (mut t, exiled) = rigging("Grizzly Bears", false);
    let cards = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(cards, [exiled]));
    cite!(["406.3a", "608.2g"]; ok: t.g.act(0, Move::Cast { card: exiled, targets: vec![] }));
    t.resolve();
    cite!(["406.3a", "608.2g"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
}

#[test]
fn r406_3_declined_the_card_stays_exiled_face_down() {
    let (mut t, exiled) = rigging("Grizzly Bears", false);
    let _ = offered(&mut t, 0);
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    let _ = t.settle();
    cite!(["406.3"]; assert!(t.g.exile.contains(&exiled) && t.g.hidden(exiled).is_some()));
}

/// Mosswort Bridge played by player 0 from their hand, its hideaway 4 exiling Lightning Bolt
/// face down, with these creatures; on to their next turn, when it is untapped: "{G}, {T}: You
/// may play the exiled card without paying its mana cost if creatures you control have total
/// power 10 or greater."
fn bridge(creatures: &[&str]) -> (T, ObjId) {
    let mut t = Board::new(2).fill(8).battlefield(0, creatures).hand(0, &["Mosswort Bridge"])
        .library(0, &["Lightning Bolt", "Memnite", "Ornithopter", "Plains"]).build();
    let bridge = t.find_in(0, Zone::Hand, "Mosswort Bridge");
    t.g.act(0, Move::PlayLand(bridge)).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. }) = t.settle() else { panic!("which card to hide") };
    let pick = among.iter().copied().find(|o| t.g.obj(*o).chars.name == "Lightning Bolt").unwrap();
    t.answer(0, Answer::Objects(vec![pick])).unwrap();
    t.resolve();
    let exiled = *t.g.exile.first().expect("the hidden card");
    t.to_no_combat(1, ir::Part::PrecombatMain);
    t.to_no_combat(0, ir::Part::PrecombatMain);
    t.mana(0, "{G}");
    t.activate(0, "Mosswort Bridge", 3, vec![], mana_pool("G")).unwrap();
    let _ = t.settle();
    (t, exiled)
}

#[test]
fn r608_2c_the_exiled_card_is_offered_only_if_the_condition_holds() {
    // 6 + 2 + 3: total power 11
    let (mut t, exiled) = bridge(&["Craw Wurm", "Grizzly Bears", "Hill Giant"]);
    let cards = offered(&mut t, 0);
    cite!(["608.2c"]; assert_eq!(cards, [exiled]));
    cite!(["406.3a", "608.2g"]; ok: t.g.act(0, Move::Cast { card: exiled, targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    // 6 + 2: total power 8, and the card stays exiled face down
    let (t, exiled) = bridge(&["Craw Wurm", "Grizzly Bears"]);
    cite!(["608.2c"]; assert!(!matches!(t.g.decision, Some(game::state::Decision::Choose { .. }))));
    cite!(["406.3"]; assert!(t.g.exile.contains(&exiled) && t.g.hidden(exiled).is_some()));
}
