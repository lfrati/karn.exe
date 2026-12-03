//! "Morph {X}{B}{B}" (Bane of the Living), "Morph {X}{X}{R}" (Warbreak Trumpeter): X is chosen
//! immediately before the morph cost is paid (107.3d), and the permanent's other abilities
//! read that X (702.37f); so for a disguise cost (Aurelia's Vindicator, 702.168e). Turned face up by an effect, no X was chosen and it is 0. Every
//! card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastCost;
use game::face::Way;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Bane of the Living", "Warbreak Trumpeter", "Aurelia's Vindicator", "Break Open", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts this card from hand face down for {3} and it resolves: the face-down
/// permanent.
fn face_down(t: &mut T, name: &str) -> ObjId {
    let card = t.find_in(0, Zone::Hand, name);
    let row = t.g.def(card).unwrap().abilities().iter().position(|a| matches!(a,
        ir::Ability::Keywords(items) if items.iter().any(|i| matches!(i.keyword.name(), "Morph" | "Disguise")))).unwrap();
    t.mana(0, "{3}");
    t.g.act(0, paid("CCC", Move::CastFor(CastCost::Alternative(row), Box::new(Move::Cast { card, targets: vec![] })))).unwrap();
    let before = t.g.battlefield.clone();
    t.resolve();
    *t.g.battlefield.iter().find(|o| !before.contains(o)).expect("it entered")
}

/// Goblins player 0 controls other than this one (Warbreak Trumpeter is a Goblin itself).
fn goblins_besides(t: &T, this: ObjId) -> usize {
    t.g.battlefield.iter().filter(|o| **o != this && t.g.controller(**o) == 0 && t.g.seen(**o, None).subtypes.iter().any(|s| s.name() == "Goblin")).count()
}

// Rules: 107.3d, 702.37f
// Given: player 0 has Bane of the Living face down; player 1 controls Grizzly Bears (2/2) and
// Hill Giant (3/3).
// When: player 0 turns it face up for its morph cost with X = 2, paying {2}{B}{B}.
// Expect: all creatures get -2/-2: the Bears die, Hill Giant is 1/1 and Bane is 2/1.
#[test]
fn r702_37f_bane_of_the_living_gives_minus_x_of_its_morph_cost() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Bane of the Living"])
        .battlefield(1, &["Grizzly Bears", "Hill Giant"]).build();
    let bane = face_down(&mut t, "Bane of the Living");
    let (bears, giant) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Hill Giant"));
    t.mana(0, "{2}{B}{B}");
    cite!(["107.3a"]; refused("announce the value of X"): t.g.act(0, paid("CCBB", Move::TurnFaceUp(bane, Way::Morph))));
    t.g.act(0, paid("CCBB", Move::WithX(2, Box::new(Move::TurnFaceUp(bane, Way::Morph))))).unwrap();
    cite!(["702.37e"]; assert!(!t.g.face_down(bane)));
    t.resolve();
    cite!(["702.37f"]; assert!(!t.g.battlefield.contains(&bears)));
    let pt = |o| (t.g.power(o), t.g.toughness(o));
    cite!(["702.37f"]; assert_eq!(pt(giant), (Some(1), Some(1))));
    cite!(["702.37f"]; assert_eq!(pt(bane), (Some(2), Some(1))));
}

// Rules: 107.3d, 702.37f
// Given: player 0 has Warbreak Trumpeter face down.
// When: player 0 turns it face up with X = 2, paying {2}{2}{R}; on another board, player 1
// turns it face up with Break Open.
// Expect: two Goblin tokens; turned up by an effect, no X was chosen and there are none.
#[test]
fn r702_37f_warbreak_trumpeter_makes_x_goblins_only_for_its_morph_cost() {
    let board = || Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Warbreak Trumpeter"]).hand(1, &["Break Open"]).build();
    let mut t = board();
    let trumpeter = face_down(&mut t, "Warbreak Trumpeter");
    t.mana(0, "{4}{R}");
    cite!(["107.3d"]; refused("the supplied mana does not pay that cost, all of it and no more"): t.g.act(0, paid("CCCCR", Move::WithX(3, Box::new(Move::TurnFaceUp(trumpeter, Way::Morph))))));
    t.g.act(0, paid("CCCCR", Move::WithX(2, Box::new(Move::TurnFaceUp(trumpeter, Way::Morph))))).unwrap();
    t.resolve();
    cite!(["702.37f"]; assert_eq!(goblins_besides(&t, trumpeter), 2));

    let mut t = board();
    let trumpeter = face_down(&mut t, "Warbreak Trumpeter");
    t.g.act(0, Move::Pass).unwrap();
    let open = t.find_in(1, Zone::Hand, "Break Open");
    t.mana(1, "{1}{R}");
    t.g.act(1, paid("CR", Move::Cast { card: open, targets: vec![vec![Target::Object(trumpeter)]] })).unwrap();
    t.resolve();
    cite!(["702.37e"]; assert!(!t.g.face_down(trumpeter)));
    cite!(["702.37f"]; assert_eq!(goblins_besides(&t, trumpeter), 0));
}

// Rules: 107.3d, 702.168e
// Given: player 0 has Aurelia's Vindicator ("Disguise {X}{3}{W}. When this creature is turned
// face up, exile up to X other target creatures from the battlefield and/or creature cards
// from graveyards.") face down; player 1 controls Grizzly Bears and Hill Giant.
// When: player 0 turns it face up with X = 1, paying {1}{3}{W}, and its ability targets both
// creatures, then the Bears alone.
// Expect: two targets are more than X; with one, the Bears are exiled and Hill Giant stays.
#[test]
fn r702_168e_aurelias_vindicator_exiles_up_to_x_of_its_disguise_cost() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Aurelia's Vindicator"])
        .battlefield(1, &["Grizzly Bears", "Hill Giant"]).build();
    let vindicator = face_down(&mut t, "Aurelia's Vindicator");
    let (bears, giant) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Hill Giant"));
    t.mana(0, "{4}{W}");
    t.g.act(0, paid("CCCCW", Move::WithX(1, Box::new(Move::TurnFaceUp(vindicator, Way::Disguise))))).unwrap();
    cite!(["702.168d"]; assert!(!t.g.face_down(vindicator)));
    let Some((0, Asked::Targets { .. })) = t.g.asked() else { panic!("expected the targets of its trigger, got {:?}", t.g.decision) };
    let mut both = t.g.clone();
    cite!(["702.168e"]; refused("wrong number of targets: 2 chosen, it takes 0 to 1"): both.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears), Target::Object(giant)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.resolve();
    cite!(["702.168e"]; assert!(!t.g.battlefield.contains(&bears) && t.g.battlefield.contains(&giant)));
}
