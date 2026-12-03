//! Review of copy exceptions that give characteristics (815e219) past the r707_9b check, with
//! real cards, on the side that must not change: what the exception sets is copiable, so a Clone
//! of the token is the same 4/4 black Zombie (707.9b), while the haste God-Pharaoh's Gift gives
//! isn't (707.2); and the 4/4 is a copiable value that other effects still change (613.4). Every
//! card is read from its Oracle text.
use crate::support::*;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["The Scarab God", "God-Pharaoh's Gift", "Clone", "Glorious Anthem", "Serra Angel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn subtypes(t: &T, o: ObjId) -> Vec<String> { t.g.seen(o, None).subtypes.iter().map(|s| s.name().to_string()).collect() }
/// Name, power/toughness, colors and creature types of `o`.
fn looks(t: &T, o: ObjId) -> (String, Option<i32>, Option<i32>, Vec<Color>, Vec<String>) {
    (t.g.obj(o).chars.name.clone(), t.g.power(o), t.g.toughness(o), t.g.seen(o, None).colors, subtypes(t, o))
}
fn zombie_angel(p: i32) -> (String, Option<i32>, Option<i32>, Vec<Color>, Vec<String>) {
    ("Serra Angel".into(), Some(p), Some(p), vec![Color::Black], vec!["Zombie".into()])
}
/// Answers yes to a may, and `pick` to a choice of objects, until the stack is empty.
fn settle(t: &mut T, pick: ObjId) {
    for _ in 0..20 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, .. } | Asked::Select { among, .. }) => { assert!(among.contains(&pick), "{among:?}"); t.answer(p, Answer::Objects(vec![pick])).unwrap(); }
            Boundary::Question(p, Asked::OptionalObjects { among, .. }) => { assert!(among.contains(&pick), "{among:?}"); t.answer(p, Answer::OptionalObjects(Some(vec![pick]))).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
/// Player 0 casts Clone, copying `of`: the Clone.
fn clone_of(t: &mut T, of: ObjId) -> ObjId {
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("CCCU")).unwrap();
    settle(t, of);
    *t.g.battlefield.iter().find(|o| t.g.obj(**o).card.is_some() && t.g.obj(**o).chars.name == "Serra Angel").expect("the Clone, a Serra Angel")
}

// Rules: 707.9b, 707.2, 613.4c
// Given: player 0 controls The Scarab God ("{2}{U}{B}: Exile target creature card from a graveyard.
// Create a token that's a copy of it, except it's a 4/4 black Zombie.") and Glorious Anthem
// ("Creatures you control get +1/+1."), and holds Clone; Serra Angel (white 4/4 Angel, flying,
// vigilance) in player 1's graveyard.
// When: player 0 activates the God at the Angel, then casts Clone copying the token.
// Expect: the token is a 5/5 black Zombie named Serra Angel with flying; the Clone copies the
// exception too: a 5/5 black Zombie Serra Angel with flying, not a white 5/5 Angel.
#[test]
fn r707_9b_a_clone_of_the_scarab_gods_token_is_a_black_zombie() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["The Scarab God", "Glorious Anthem"]).graveyard(1, &["Serra Angel"])
        .hand(0, &["Clone"]).build();
    let angel = t.find_in(1, Zone::Graveyard, "Serra Angel");
    t.mana(0, "{2}{U}{B}").activate(0, "The Scarab God", 1, vec![Tgt::Object(angel)], mana_pool("CCUB")).unwrap();
    settle(&mut t, angel);
    let token = *t.g.battlefield.iter().find(|o| t.g.obj(**o).token()).expect("the token");
    cite!(["707.9b", "613.4c"]; assert_eq!(looks(&t, token), zombie_angel(5)));
    cite!(["707.2"]; assert!(t.g.has(token, "Flying") && t.g.has(token, "Vigilance")));
    cite!(["707.9b"]; assert_eq!(t.g.controller(token), 0));
    let clone = clone_of(&mut t, token);
    cite!(["707.9b", "613.4c"]; assert_eq!(looks(&t, clone), zombie_angel(5)));
    cite!(["707.2"]; assert!(t.g.has(clone, "Flying")));
}

// Rules: 707.9b, 707.2, 302.6
// Given: player 0 controls God-Pharaoh's Gift ("At the beginning of combat on your turn, you may
// exile a creature card from your graveyard. If you do, create a token that's a copy of that card,
// except it's a 4/4 black Zombie. It gains haste until end of turn."), Serra Angel in their
// graveyard, and holds Clone.
// When: player 0's combat begins; they take the Angel. After combat they cast Clone copying the
// token.
// Expect: the token is a 4/4 black Zombie Serra Angel with haste; the Clone is a 4/4 black Zombie
// Serra Angel without haste: the haste was the Gift's effect, not a copiable value.
#[test]
fn r707_2_god_pharaohs_gift_haste_is_not_copied() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["God-Pharaoh's Gift"]).graveyard(0, &["Serra Angel"]).hand(0, &["Clone"]).build();
    let angel = t.find_in(0, Zone::Graveyard, "Serra Angel");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    settle(&mut t, angel);
    let token = *t.g.battlefield.iter().find(|o| t.g.obj(**o).token()).expect("the token");
    cite!(["707.9b"]; assert_eq!(looks(&t, token), zombie_angel(4)));
    cite!(["707.2"]; assert!(t.g.has(token, "Haste")));
    for _ in 0..30 {
        if t.g.part == Part::PostcombatMain { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    let clone = clone_of(&mut t, token);
    cite!(["707.9b"]; assert_eq!(looks(&t, clone), zombie_angel(4)));
    cite!(["707.2"]; assert!(!t.g.has(clone, "Haste") && t.g.has(token, "Haste")));
}
