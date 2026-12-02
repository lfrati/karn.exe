//! Review of "attach an Equipment you control" (8a4add7): only the controller's Equipment is
//! offered; an Equipment that can't be attached to the creature doesn't move (701.3b); and Yuffie
//! gone before her trigger resolves gains nothing and has nothing attached (611.2b). Every card is
//! read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Vow to Erebor", "Yuffie, Materia Hunter", "Giver of Runes", "Dwarven Trader", "Bonesplitter", "Unsummon", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn attached(t: &T, equipment: ObjId) -> Option<ObjId> {
    match t.g.attached_to(equipment) { Some(Target::Object(o)) => Some(o), _ => None }
}
fn mine(t: &T, p: usize, name: &str) -> ObjId {
    *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == name && t.g.controller(**o) == p).unwrap_or_else(|| panic!("player {p}'s {name}"))
}

// Rules: 608.2d, 701.3a
// Given: player 0 controls Dwarven Trader (a Dwarf) and Bonesplitter and holds Vow to Erebor ("If
// it's a Dwarf, you may attach an Equipment you control to it."); player 1 controls Bonesplitter.
// When: player 0 casts Vow to Erebor at the Trader.
// Expect: only player 0's Bonesplitter is offered.
#[test]
fn r608_2d_only_an_equipment_you_control_is_offered() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Dwarven Trader", "Bonesplitter"]).battlefield(1, &["Bonesplitter"]).hand(0, &["Vow to Erebor"]).build();
    let (dwarf, own) = (t.find_in_battlefield("Dwarven Trader"), mine(&t, 0, "Bonesplitter"));
    t.mana(0, "{1}{W}").cast(0, "Vow to Erebor", vec![Tgt::Object(dwarf)], mana_pool("CW")).unwrap();
    let Boundary::Question(0, Asked::OptionalObjects { among, .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    cite!(["608.2d"]; assert_eq!(among, vec![own]));
}

// Rules: 701.3b, 702.16c
// Given: player 0 controls Giver of Runes, Dwarven Trader, and Grizzly Bears equipped with
// Bonesplitter (colorless), and holds Vow to Erebor.
// When: the Giver gives the Trader protection from colorless; Vow to Erebor targets the Trader and
// player 0 chooses the Bonesplitter if it is offered.
// Expect: the Trader can't be equipped by it: the Bonesplitter stays on the Bears.
#[test]
fn r701_3b_an_equipment_that_cant_be_attached_doesnt_move() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Giver of Runes", "Dwarven Trader", "Grizzly Bears", "Bonesplitter"]).hand(0, &["Vow to Erebor"]).build();
    let (giver, dwarf, bears, splitter) = (t.find_in_battlefield("Giver of Runes"), t.find_in_battlefield("Dwarven Trader"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Bonesplitter"));
    let equip = t.g.abilities(splitter).iter().position(|a| matches!(&**a, ir::Ability::Activated { .. })).expect("equip");
    t.mana(0, "{1}");
    t.g.act(0, paid("C", Move::Activate { source: splitter, ability: equip, targets: vec![vec![Target::Object(bears)]], paying: vec![] })).unwrap();
    t.resolve();
    t.g.act(0, Move::Activate { source: giver, ability: 0, targets: vec![vec![Target::Object(dwarf)]], paying: vec![] }).unwrap();
    let Boundary::Question(0, Asked::Value { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::Choose(Answer::Value(game::binding::Value::Besides(game::binding::Besides::Colorless)))).unwrap();
    t.resolve();
    t.mana(0, "{1}{W}").cast(0, "Vow to Erebor", vec![Tgt::Object(dwarf)], mana_pool("CW")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::OptionalObjects { among, .. }) => {
            if among.contains(&splitter) { t.answer(0, Answer::OptionalObjects(Some(vec![splitter]))).unwrap(); } else { t.answer(0, Answer::OptionalObjects(None)).unwrap(); }
            t.resolve();
        }
        Boundary::Priority(_) => {}
        other => panic!("{other:?}"),
    }
    cite!(["701.3b", "702.16c"]; assert_eq!(attached(&t, splitter), Some(bears)));
}

// Rules: 611.2b, 701.3b
// Given: player 0 holds Yuffie, Materia Hunter ("When Yuffie enters, gain control of target
// noncreature artifact for as long as you control Yuffie. Then you may attach an Equipment you
// control to Yuffie."); player 1 controls Bonesplitter and holds Unsummon.
// When: Yuffie's trigger targets the Bonesplitter; player 1 returns Yuffie to hand in response.
// Expect: the duration ended before the effect began, so player 1 keeps the Bonesplitter, and
// nothing is attached.
#[test]
fn r611_2b_yuffie_gone_before_her_trigger_resolves_takes_nothing() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Yuffie, Materia Hunter"]).battlefield(1, &["Bonesplitter"]).hand(1, &["Unsummon"]).build();
    let splitter = t.find_in_battlefield("Bonesplitter");
    t.mana(0, "{2}{R}").cast(0, "Yuffie, Materia Hunter", vec![], mana_pool("CCR")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(splitter)]])).unwrap();
    let yuffie = t.find_in_battlefield("Yuffie, Materia Hunter");
    t.g.act(0, Move::Pass).unwrap();
    let unsummon = t.find_in(1, Zone::Hand, "Unsummon");
    t.mana(1, "{U}");
    t.g.act(1, paid("U", Move::Cast { card: unsummon, targets: vec![vec![Target::Object(yuffie)]] })).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::OptionalObjects { .. }) => { t.answer(0, Answer::OptionalObjects(None)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["611.2b"]).contains(0, Zone::Hand, "Yuffie, Materia Hunter").check();
    cite!(["611.2b"]; assert_eq!(t.g.controller(splitter), 1));
    cite!(["701.3b"]; assert_eq!(attached(&t, splitter), None));
}
