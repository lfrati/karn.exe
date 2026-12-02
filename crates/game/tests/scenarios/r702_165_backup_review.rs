//! Review of Backup (bf9f5e9) where the creature with backup is a copy (702.165b) or has left
//! before its ability resolves: the abilities it grants were fixed as the ability was put on
//! the stack (702.165d). Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Boon-Bringer Valkyrie", "Clone", "Grizzly Bears", "Murder"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn plus(t: &T, o: ObjId) -> u32 { t.g.counters(o).get("+1/+1").copied().unwrap_or(0) }
fn granted(t: &T, o: ObjId) -> [bool; 3] { ["Flying", "First strike", "Lifelink"].map(|k| t.g.has(o, k)) }

// Rules: 702.165b, 707.2
// Given: player 0 controls Boon-Bringer Valkyrie ("Backup 1 … / Flying, first strike, lifelink")
// and Grizzly Bears, and holds Clone ("You may have this creature enter as a copy of any creature
// on the battlefield.").
// When: player 0 casts Clone as a copy of the Valkyrie; its backup trigger targets the Bears.
// Expect: the copy has backup and the abilities printed below it: the Bears get a +1/+1 counter
// and flying, first strike and lifelink; neither the copy nor the Valkyrie gets a counter.
#[test]
fn r702_165b_a_copy_of_a_backup_creature_grants_the_copied_abilities() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Clone"]).battlefield(0, &["Boon-Bringer Valkyrie", "Grizzly Bears"]).build();
    let (valkyrie, bears) = (t.find_in_battlefield("Boon-Bringer Valkyrie"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("CCCU")).unwrap();
    for _ in 0..10 {
        match t.asked() {
            Some((0, Asked::Targets { .. })) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap(); }
            Some((0, Asked::Objects { .. } | Asked::Select { .. })) => { t.g.act(0, Move::Choose(Answer::Objects(vec![valkyrie]))).unwrap(); }
            Some((0, Asked::May { .. })) => { t.g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
            None | Some((_, Asked::Priority)) if t.g.stack.is_empty() => break,
            Some((_, Asked::Priority)) | None => { t.pass_all(); }
            Some(other) => panic!("unexpected {other:?}"),
        }
    }
    cite!(["702.165b", "707.2"]; assert_eq!(plus(&t, bears), 1));
    cite!(["702.165b", "702.165a"]; assert_eq!(granted(&t, bears), [true; 3]));
    let copy = *t.g.battlefield.iter().find(|o| **o != valkyrie && t.g.obj(**o).chars.name == "Boon-Bringer Valkyrie").expect("the copy");
    cite!(["702.165a"]; assert_eq!((plus(&t, copy), plus(&t, valkyrie)), (0, 0)));
}

// Rules: 702.165d, 113.7a
// Given: player 0 controls Grizzly Bears and holds Boon-Bringer Valkyrie; player 1 holds Murder.
// When: the Valkyrie enters and its backup trigger targets the Bears; player 1 Murders the
// Valkyrie in response.
// Expect: the abilities were fixed as the trigger was put on the stack: the Bears get the counter
// and flying, first strike and lifelink.
#[test]
fn r702_165d_the_abilities_are_granted_though_the_backup_creature_has_left() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Boon-Bringer Valkyrie"]).battlefield(0, &["Grizzly Bears"]).hand(1, &["Murder"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{3}{W}{W}").cast(0, "Boon-Bringer Valkyrie", vec![], mana_pool("CCCWW")).unwrap();
    t.pass_all();
    let Some((0, Asked::Targets { .. })) = t.asked() else { panic!("expected the backup target: {:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    let valkyrie = t.find_in_battlefield("Boon-Bringer Valkyrie");
    t.g.act(0, Move::Pass).unwrap();
    let murder = t.find_in(1, Zone::Hand, "Murder");
    t.mana(1, "{1}{B}{B}");
    t.g.act(1, paid("CBB", Move::Cast { card: murder, targets: vec![vec![Target::Object(valkyrie)]] })).unwrap();
    while !t.g.stack.is_empty() { t.pass_all(); }
    assert_eq!(t.g.obj(valkyrie).zone, Zone::Gone);
    cite!(["702.165d"]; assert_eq!(plus(&t, bears), 1));
    cite!(["702.165d", "113.7a"]; assert_eq!(granted(&t, bears), [true; 3]));
}
