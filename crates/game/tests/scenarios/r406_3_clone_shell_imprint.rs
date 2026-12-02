//! Clone Shell: "look at the top four cards of your library, exile one face down, then put the
//! rest on the bottom of your library in any order" exiles one of the four cards looked at, face
//! down (406.3), and the rest go to the bottom (401.4); "When this creature dies, turn the
//! exiled card face up. If it's a creature card, put it onto the battlefield under your
//! control." Read from its Oracle text.
use crate::support::{Answer, Asked, Board, Boundary, T, Tgt, cite, mana_pool};
use game::Zone;

/// Player 0 casts Clone Shell and exiles `pick` from the top four cards of their library,
/// putting the rest on the bottom in the order offered: the exiled card.
fn imprint(t: &mut T, pick: &str) -> game::ObjId {
    t.mana(0, "{5}").cast(0, "Clone Shell", vec![], mana_pool("CCCCC")).unwrap();
    let Boundary::Question(0, Asked::Objects { .. }) = t.settle() else { panic!("which card to exile: {:?}", t.asked()) };
    let before = t.g.exile.clone();
    let card = t.find_in(0, Zone::Library, pick);
    t.answer(0, Answer::Objects(vec![card])).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::OrderCards { cards, .. }) => { t.answer(0, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    // the exiled card is a new object (400.7)
    let new: Vec<_> = t.g.exile.iter().copied().filter(|o| !before.contains(o)).collect();
    assert_eq!(new.len(), 1, "one card was exiled: {new:?}");
    new[0]
}

/// What is in exile, by name and whether it is face down.
fn exile(t: &T) -> Vec<(String, bool)> {
    t.g.exile.iter().map(|o| (t.g.obj(*o).chars.name.clone(), t.g.hidden(*o).is_some())).collect()
}

/// Player 0 shocks their own Clone Shell, and its dies trigger resolves.
fn shell_dies(t: &mut T) {
    let shell = t.find_in(0, Zone::Battlefield, "Clone Shell");
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Object(shell)], mana_pool("R")).unwrap();
    // Shock, then the dies trigger it causes
    while !t.g.stack.is_empty() { t.resolve(); }
    assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Clone Shell"), "Clone Shell died");
}

fn board() -> T {
    Board::new(2)
        .hand(0, &["Clone Shell", "Shock"])
        .library(0, &["Island", "Grizzly Bears", "Plains", "Swamp", "Forest"])
        .build()
}

#[test]
fn r406_3_clone_shell_exiles_one_of_four_face_down_and_its_creature_enters_when_it_dies() {
    let mut t = board();
    let bears = imprint(&mut t, "Grizzly Bears");
    cite!(["406.3"]; assert!(t.g.exile.contains(&bears) && t.g.hidden(bears).is_some(), "exiled face down"));
    cite!(["406.3"]; assert!(t.g.sees(0, bears) && !t.g.sees(1, bears)));
    // Forest, the fifth card, is now on top; the three others are under it
    let library: Vec<String> = t.g.players[0].library.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    cite!(["401.4"]; assert_eq!(library.last().map(String::as_str), Some("Forest"), "{library:?}"));
    assert_eq!(library.len(), 4);
    shell_dies(&mut t);
    cite!(["603.10a", "406.3"]; assert!(t.g.battlefield.contains(&t.find_in(0, Zone::Battlefield, "Grizzly Bears"))));
    cite!(["110.2"]; assert_eq!(t.g.controller(t.find_in(0, Zone::Battlefield, "Grizzly Bears")), 0));
}

#[test]
fn r406_3_a_noncreature_card_clone_shell_exiled_stays_in_exile_face_up() {
    let mut t = board();
    imprint(&mut t, "Plains");
    shell_dies(&mut t);
    cite!(["406.3"]; assert_eq!(exile(&t), vec![("Plains".to_string(), false)], "turned face up, still in exile"));
    cite!(["608.2c"]; assert!(!t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Plains")));
}
