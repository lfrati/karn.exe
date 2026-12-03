//! Review of Squad (c294b0d) past r702_157_squad: a copy of a squad spell copies the payments
//! made for it (707.10; "the copy is also treated as though you paid the squad cost"), so its
//! token makes as many copies again; a Clone of a squad creature, and one returned to the
//! battlefield without being cast, had no squad cost paid and make none. Every card is read from
//! its Oracle text.
use crate::support::*;
use game::binding::{Kind, Value};
use game::state::Answer;
use ir::Subtype;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Galadhrim Brigade", "Reflections of Littjara", "Clone", "Zombify"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn brigades(t: &T) -> (usize, usize) {
    let all: Vec<_> = t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Galadhrim Brigade").collect();
    (all.len(), all.iter().filter(|o| t.g.obj(***o).token()).count())
}

/// Player 0 casts Galadhrim Brigade ({2}{G}, "Squad {1}{G}") paying its squad cost `times` times.
fn cast_brigade(t: &mut T, times: u32) {
    let mana = format!("{{{}}}{}", 2 + times, "{G}".repeat(1 + times as usize));
    t.mana(0, &mana);
    let card = t.find_in(0, Zone::Hand, "Galadhrim Brigade");
    t.g.act(0, Move::Paying(mana_pool(&mana), Box::new(Move::WithSquad(times, Box::new(Move::Cast { card, targets: vec![] }))))).unwrap();
}

/// Resolves everything, answering a creature type with Elf and anything else with the first.
fn settle(t: &mut T, pick: Option<ObjId>) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::Value { kind: Kind::CreatureType, .. }) => {
                t.answer(p, Answer::Value(Value::CreatureType(Subtype::from_name("Elf").unwrap()))).unwrap();
            }
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, .. } | Asked::OptionalObjects { among, .. } | Asked::Select { among, .. }) => {
                let chosen = pick.filter(|o| among.contains(o)).unwrap_or(among[0]);
                t.answer(p, Answer::Objects(vec![chosen])).unwrap();
            }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => return,
        }
    }
}

// Rules: 702.157a, 707.10, 707.10f
// Given: player 0 controls Reflections of Littjara ("As this enchantment enters, choose a
// creature type." / "Whenever you cast a spell of the chosen type, copy that spell."), Elf
// chosen, and holds Galadhrim Brigade (an Elf).
// When: they cast the Brigade paying its squad cost twice.
// Expect: the copy becomes a token Brigade whose squad ability makes two more; the Brigade
// makes two: six in all, five of them tokens.
#[test]
fn r707_10_a_copy_of_a_squad_spell_copies_its_payments() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Reflections of Littjara", "Galadhrim Brigade"]).build();
    t.mana(0, "{4}{U}").cast(0, "Reflections of Littjara", vec![], mana_pool("{4}{U}")).unwrap();
    settle(&mut t, None);
    cast_brigade(&mut t, 2);
    settle(&mut t, None);
    cite!(["702.157a", "707.10"]; assert_eq!(brigades(&t), (6, 5)));
}

// Rules: 702.157a, 707.2
// Given: player 0 controls Galadhrim Brigade, cast with its squad cost paid once, and its token;
// they hold Clone ("You may have this creature enter as a copy of any creature on the
// battlefield.").
// When: they cast Clone copying the Brigade.
// Expect: Clone is a Brigade, but its squad cost was not paid: nothing triggers and no token is
// made.
#[test]
fn r702_157a_a_clone_of_a_squad_creature_makes_no_tokens() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Galadhrim Brigade", "Clone"]).build();
    cast_brigade(&mut t, 1);
    settle(&mut t, None);
    assert_eq!(brigades(&t), (2, 1));
    let original = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Galadhrim Brigade" && !t.g.obj(**o).token()).unwrap();
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("{3}{U}")).unwrap();
    settle(&mut t, Some(original));
    cite!(["702.157a", "707.2"]; assert_eq!(brigades(&t), (3, 1)));
}

// Rules: 702.157a, 603.4
// Given: Galadhrim Brigade is in player 0's graveyard; they hold Zombify ("Return target
// creature card from your graveyard to the battlefield.").
// When: they cast Zombify targeting it.
// Expect: the Brigade enters but was not cast: no squad cost was paid, and no token is made.
#[test]
fn r702_157a_a_squad_creature_not_cast_makes_no_tokens() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Galadhrim Brigade"]).hand(0, &["Zombify"]).build();
    let brigade = t.find_in(0, Zone::Graveyard, "Galadhrim Brigade");
    t.mana(0, "{3}{B}").cast(0, "Zombify", vec![Tgt::Object(brigade)], mana_pool("{3}{B}")).unwrap();
    settle(&mut t, None);
    cite!(["702.157a", "603.4"]; assert_eq!(brigades(&t), (1, 0)));
    cite!(["603.4"]; assert!(t.g.stack.is_empty()));
}
