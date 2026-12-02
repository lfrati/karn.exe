//! "If it's a Dwarf, you may attach an Equipment you control to it": as the effect is followed
//! its controller chooses whether to and which Equipment, one choice (608.2d). Attaching moves it onto
//! that creature, from wherever it was attached (701.3a, 701.3b, 301.5c).
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::ObjId;
use ir::Part;

fn board(battlefield: &[&str], hand: &[&str]) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, battlefield).hand(0, hand).build()
}

/// "You may attach an Equipment": whether and which are asked as one choice.
fn offered(boundary: Boundary) -> Vec<ObjId> {
    match boundary {
        Boundary::Question(0, Asked::OptionalObjects { among, count: 1, .. }) => among,
        other => panic!("expected the controller to choose an Equipment or none: {other:?}"),
    }
}

fn attached(t: &T, equipment: ObjId) -> Option<ObjId> {
    match t.g.obj(equipment).attached_to { Some(game::Target::Object(o)) => Some(o), _ => None }
}

#[test]
fn r701_3a_vow_to_erebor_attaches_a_chosen_equipment_to_a_dwarf() {
    let mut t = board(&["Dwarven Trader", "Bonesplitter", "Bonesplitter"], &["Vow to Erebor"]);
    let dwarf = t.find_in_battlefield("Dwarven Trader");
    let splitters: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Bonesplitter").collect();
    t.mana(0, "{1}{W}").cast(0, "Vow to Erebor", vec![Tgt::Object(dwarf)], mana_pool("{1}{W}")).unwrap();
    let among = offered(t.settle());
    cite!(["608.2d"]; assert_eq!(among.len(), 2));
    t.answer(0, Answer::OptionalObjects(Some(vec![splitters[1]]))).unwrap().resolve();
    cite!(["701.3a", "301.5c"]; assert_eq!(attached(&t, splitters[1]), Some(dwarf)));
    assert_eq!(attached(&t, splitters[0]), None);
    // 1/1, +2/+2 until end of turn and +2/+0 from Bonesplitter
    cite!(["613.4c"]; assert_eq!(t.g.power(dwarf), Some(5)));
}

#[test]
fn r608_2d_vow_to_erebor_may_attach_none_and_asks_nothing_of_a_non_dwarf() {
    let mut t = board(&["Dwarven Trader", "Bonesplitter"], &["Vow to Erebor"]);
    let (dwarf, splitter) = (t.find_in_battlefield("Dwarven Trader"), t.find_in_battlefield("Bonesplitter"));
    t.mana(0, "{1}{W}").cast(0, "Vow to Erebor", vec![Tgt::Object(dwarf)], mana_pool("{1}{W}")).unwrap();
    offered(t.settle());
    t.answer(0, Answer::OptionalObjects(None)).unwrap().resolve();
    cite!(["608.2d"]; assert_eq!(attached(&t, splitter), None));

    let mut t = board(&["Grizzly Bears", "Bonesplitter"], &["Vow to Erebor"]);
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{1}{W}").cast(0, "Vow to Erebor", vec![Tgt::Object(bears)], mana_pool("{1}{W}")).unwrap();
    // not a Dwarf: it gets +2/+2 and nothing is attached
    t.resolve();
    cite!(["608.2c"]; assert_eq!(t.g.power(bears), Some(4)));
    assert_eq!(attached(&t, t.find_in_battlefield("Bonesplitter")), None);
}

#[test]
fn r701_3b_resolute_strike_moves_an_equipment_from_another_creature_to_a_warrior() {
    let mut t = board(&["Oreskos Swiftclaw", "Grizzly Bears", "Bonesplitter"], &["Resolute Strike"]);
    let (cat, bears, splitter) = (t.find_in_battlefield("Oreskos Swiftclaw"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Bonesplitter"));
    assert!(t.g.attach(splitter, game::Target::Object(bears)));
    let mut bear = t.clone();
    // the Cat Warrior: the Equipment moves from the Bears to it
    t.mana(0, "{W}").cast(0, "Resolute Strike", vec![Tgt::Object(cat)], mana_pool("{W}")).unwrap();
    cite!(["608.2d"]; assert_eq!(offered(t.settle()), vec![splitter]));
    t.answer(0, Answer::OptionalObjects(Some(vec![splitter]))).unwrap().resolve();
    cite!(["701.3a", "701.3b"]; assert_eq!(attached(&t, splitter), Some(cat)));
    // 3/1, +2/+2 and +2/+0
    assert_eq!(t.g.power(cat), Some(7));
    // a Bear is not a Warrior: nothing is asked or attached
    bear.mana(0, "{W}").cast(0, "Resolute Strike", vec![Tgt::Object(bears)], mana_pool("{W}")).unwrap();
    bear.resolve();
    cite!(["608.2c"]; assert_eq!(attached(&bear, splitter), Some(bears)));
}

#[test]
fn r701_3a_armed_and_armored_attaches_any_number_to_the_dwarf_chosen() {
    let mut t = board(&["Dwarven Trader", "Grizzly Bears", "Bonesplitter", "Bonesplitter"], &["Armed and Armored"]);
    let dwarf = t.find_in_battlefield("Dwarven Trader");
    let splitters: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Bonesplitter").collect();
    t.mana(0, "{1}{W}").cast(0, "Armed and Armored", vec![], mana_pool("{1}{W}")).unwrap();
    // the one Dwarf is chosen, then any number of Equipment to attach to it
    match t.settle() {
        Boundary::Question(0, Asked::Select { among, min: 0, .. }) => {
            cite!(["608.2d"]; assert_eq!(among.len(), 2));
            t.answer(0, Answer::Objects(splitters.clone())).unwrap().resolve();
        }
        other => panic!("expected any number of Equipment to be chosen: {other:?}"),
    }
    cite!(["701.3a"]; assert!(splitters.iter().all(|s| attached(&t, *s) == Some(dwarf))));
    assert_eq!(t.g.power(dwarf), Some(5));
}

#[test]
fn r701_3a_nahiri_attaches_an_equipment_to_the_token_she_created() {
    let mut t = board(&["Nahiri, Heir of the Ancients", "Bonesplitter"], &[]);
    let splitter = t.find_in_battlefield("Bonesplitter");
    t.activate(0, "Nahiri, Heir of the Ancients", 0, vec![], mana_pool("")).unwrap();
    cite!(["608.2d"]; assert_eq!(offered(t.settle()), vec![splitter]));
    t.answer(0, Answer::OptionalObjects(Some(vec![splitter]))).unwrap().resolve();
    let kor = t.find_in_battlefield("Kor Warrior Token");
    cite!(["701.3a", "111.1"]; assert_eq!(attached(&t, splitter), Some(kor)));
    assert_eq!(t.g.power(kor), Some(3));
}

#[test]
fn r701_3a_yuffie_attaches_an_equipment_she_took_control_of_to_herself() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Yuffie, Materia Hunter"]).battlefield(1, &["Bonesplitter"]).build();
    let splitter = t.find_in_battlefield("Bonesplitter");
    t.mana(0, "{2}{R}").cast(0, "Yuffie, Materia Hunter", vec![], mana_pool("{2}{R}")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, game::Move::ChooseTargets(vec![vec![game::Target::Object(splitter)]])).unwrap(); }
        other => panic!("expected Yuffie's trigger to ask for its target: {other:?}"),
    }
    // she gains control of it, then may attach an Equipment she controls: now that one
    cite!(["608.2d"]; assert_eq!(offered(t.settle()), vec![splitter]));
    t.answer(0, Answer::OptionalObjects(Some(vec![splitter]))).unwrap().resolve();
    let yuffie = t.find_in_battlefield("Yuffie, Materia Hunter");
    cite!(["701.3a"]; assert_eq!(attached(&t, splitter), Some(yuffie)));
    assert_eq!(t.g.controller(splitter), 0);
}
