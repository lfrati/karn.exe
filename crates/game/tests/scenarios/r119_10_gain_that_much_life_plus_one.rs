//! "If you would gain life, you gain that much life plus 1 instead": the gain is replaced
//! before it happens (119.10, 614.1a). Where an addition and a doubling both apply, the
//! player gaining chooses which applies first (616.1); where the order changes nothing, nothing
//! is asked. A gain inside damage (lifelink) cannot ask yet, and is refused when it would.
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool, refused};
use game::legal::Asked;
use game::state::Answer;
use game::Move;
use ir::Part;

fn board(battlefield: &[&str], hand: &[&str]) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, battlefield).hand(0, hand).build()
}

fn revitalize(t: &mut T) {
    t.mana(0, "{1}{W}").cast(0, "Revitalize", vec![], mana_pool("{1}{W}")).unwrap();
}

#[test]
fn r119_10_angel_of_vitality_adds_one_to_a_gain() {
    let mut t = board(&["Angel of Vitality"], &["Revitalize"]);
    revitalize(&mut t);
    t.resolve();
    cite!(["119.10", "614.1a"]; assert_eq!(t.g.players[0].life, 24));
    // the opponent's gains are not "you"
    assert_eq!(t.g.players[1].life, 20);
}

#[test]
fn r616_1_two_additions_ask_nothing() {
    let mut t = board(&["Angel of Vitality", "Heron of Hope"], &["Revitalize"]);
    revitalize(&mut t);
    // each applies once, in either order 3 + 1 + 1 (614.5)
    t.resolve();
    cite!(["616.1", "614.5"]; assert_eq!(t.g.players[0].life, 25));
}

#[test]
fn r616_1_the_player_gaining_orders_an_addition_and_a_doubling() {
    let mut t = board(&["Angel of Vitality", "Boon Reflection"], &["Revitalize"]);
    let (angel, boon) = (t.find_in_battlefield("Angel of Vitality"), t.find_in_battlefield("Boon Reflection"));
    revitalize(&mut t);
    let among = match t.settle() {
        Boundary::Question(0, Asked::Replacement { among, count: 3, optional: false, .. }) => among,
        other => panic!("expected the player gaining to choose which applies first: {other:?}"),
    };
    cite!(["616.1"]; assert_eq!(among.len(), 2));
    let first = |source| among.iter().find(|id| id.source == source).expect("each is offered").clone();
    let mut doubled_first = t.clone();
    // (3 + 1) × 2
    t.answer(0, Answer::Replacement(first(angel))).unwrap().resolve();
    cite!(["616.1e", "616.1f"]; assert_eq!(t.g.players[0].life, 28));
    // 3 × 2 + 1
    doubled_first.answer(0, Answer::Replacement(first(boon))).unwrap().resolve();
    cite!(["616.1e", "616.1f"]; assert_eq!(doubled_first.g.players[0].life, 27));
}

#[test]
fn r119_10_lifelink_damage_gains_one_more() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Angel of Vitality", "Vampire Nighthawk"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Prey Upon"]).build();
    let (hawk, bears) = (t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{G}").cast(0, "Prey Upon", vec![Tgt::Object(hawk), Tgt::Object(bears)], mana_pool("{G}")).unwrap();
    t.resolve();
    // 2 damage dealt by a lifelink creature: 2 + 1
    cite!(["702.15b", "119.10"]; assert_eq!(t.g.players[0].life, 23));
}

#[test]
fn r616_1_lifelink_with_an_addition_and_a_doubling_is_refused() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Angel of Vitality", "Boon Reflection", "Vampire Nighthawk"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Prey Upon"]).build();
    let (hawk, bears) = (t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{G}").cast(0, "Prey Upon", vec![Tgt::Object(hawk), Tgt::Object(bears)], mana_pool("{G}")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    cite!(["616.1"]; refused(t.g.act(1, Move::Pass), "life gain: an addition and a multiplication"));
}
