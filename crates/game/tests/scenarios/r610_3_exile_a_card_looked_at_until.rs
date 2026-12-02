//! "Look at target opponent's hand. You may exile a nonland card from it until this creature
//! leaves the battlefield": the one who looked chooses whether and which, one choice (608.2d);
//! when the creature leaves, the card returns to its owner's hand (610.3, 610.3c).
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{ObjId, Zone};
use ir::Part;

fn bat() -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Deep-Cavern Bat", "Lightning Bolt"])
        .hand(1, &["Grizzly Bears", "Forest", "Shock"]).build()
}

/// Cast the Bat, target player 1 with its trigger, and return what the controller is offered.
fn cast(t: &mut T) -> Vec<ObjId> {
    t.mana(0, "{1}{B}").cast(0, "Deep-Cavern Bat", vec![], mana_pool("{1}{B}")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, game::Move::ChooseTargets(vec![vec![game::Target::Player(1)]])).unwrap(); }
        other => panic!("expected the Bat's trigger to ask for its target: {other:?}"),
    }
    match t.settle() {
        Boundary::Question(0, Asked::OptionalObjects { among, count: 1, .. }) => among,
        other => panic!("expected the controller to choose a card or none: {other:?}"),
    }
}

#[test]
fn r610_3c_deep_cavern_bat_exiles_a_nonland_card_until_it_leaves() {
    let mut t = bat();
    let (bears, shock) = (t.find_in(1, Zone::Hand, "Grizzly Bears"), t.find_in(1, Zone::Hand, "Shock"));
    let mut among = cast(&mut t);
    among.sort();
    let mut fit = vec![bears, shock];
    fit.sort();
    // the Forest is a land
    cite!(["608.2d"]; assert_eq!(among, fit));
    t.answer(0, Answer::OptionalObjects(Some(vec![bears]))).unwrap().resolve();
    t.expect().rules(["610.3"]).contains(1, Zone::Exile, "Grizzly Bears").check();
    let bat = t.find_in_battlefield("Deep-Cavern Bat");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(bat)], mana_pool("{R}")).unwrap();
    t.resolve();
    t.expect().rules(["610.3c"]).contains(1, Zone::Hand, "Grizzly Bears").check();
}

#[test]
fn r608_2d_deep_cavern_bat_may_exile_nothing() {
    let mut t = bat();
    cast(&mut t);
    t.answer(0, Answer::OptionalObjects(None)).unwrap().resolve();
    cite!(["608.2d"]; assert_eq!(t.g.players[1].hand.len(), 3));
    assert!(t.g.exile.is_empty());
}
