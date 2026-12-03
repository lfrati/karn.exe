//! Review of "gets an additional" (5cf8a4d) past the r613_4c check, with real cards, on the side
//! that must not change: a spell's "until end of turn" changes affect only what they affected as
//! it resolved (611.2c), its count is taken as it resolves (608.2h), and "you control" is the
//! caster's. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Take to the Streets", "Gallant Citizen", "Desert's Due", "Desert of the True", "Glistening Deluge", "Savannah Lions", "Hill Giant", "Grizzly Bears", "Craw Wurm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn pt(t: &T, o: ObjId) -> (Option<i32>, Option<i32>) { (t.g.power(o), t.g.toughness(o)) }
fn settle(t: &mut T) {
    for _ in 0..10 {
        match t.settle() {
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 611.2c, 613.4c
// Given: player 0 controls Gallant Citizen (1/1 Human Citizen) and holds Take to the Streets
// ("Creatures you control get +2/+2 until end of turn. Citizens you control get an additional +1/+1
// and gain vigilance until end of turn.") and a second Gallant Citizen; player 1 controls a
// Gallant Citizen.
// When: player 0 casts Take to the Streets, then the second Citizen.
// Expect: the first Citizen is 4/4 with vigilance; player 1's is 1/1 without; the Citizen cast
// afterward is 1/1 without vigilance (611.2c).
#[test]
fn r611_2c_take_to_the_streets_only_your_citizens_as_it_resolved() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Gallant Citizen"]).battlefield(1, &["Gallant Citizen"])
        .hand(0, &["Take to the Streets", "Gallant Citizen"]).build();
    let (mine, theirs) = (t.find_in(0, Zone::Battlefield, "Gallant Citizen"), t.find_in(1, Zone::Battlefield, "Gallant Citizen"));
    t.mana(0, "{4}{G}").cast(0, "Take to the Streets", vec![], mana_pool("CCCCG")).unwrap();
    settle(&mut t);
    cite!(["613.4c"]; assert_eq!((pt(&t, mine), t.g.has(mine, "Vigilance")), ((Some(4), Some(4)), true)));
    cite!(["611.2c"]; assert_eq!((pt(&t, theirs), t.g.has(theirs, "Vigilance")), ((Some(1), Some(1)), false)));
    t.mana(0, "{G}{W}").cast(0, "Gallant Citizen", vec![], mana_pool("GW")).unwrap();
    settle(&mut t);
    let late = *t.g.battlefield.iter().find(|o| **o != mine && **o != theirs && t.g.obj(**o).chars.name == "Gallant Citizen").unwrap();
    cite!(["611.2c"]; assert_eq!((pt(&t, late), t.g.has(late, "Vigilance")), ((Some(1), Some(1)), false)));
}

// Rules: 608.2h, 613.4c
// Given: player 0 controls Desert of the True (a Desert) and holds Desert's Due ("Target creature
// gets -2/-2 until end of turn. It gets an additional -1/-1 until end of turn for each Desert you
// control.") and a second Desert of the True; player 1 controls Craw Wurm (6/4) and a Desert of
// the True.
// When: player 0 casts Desert's Due at the Wurm, then plays the second Desert.
// Expect: one Desert of player 0's as it resolved: the Wurm is 3/1, and stays 3/1 after the
// second Desert enters (608.2h).
#[test]
fn r608_2h_deserts_due_counts_your_deserts_as_it_resolves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Desert of the True"]).battlefield(1, &["Craw Wurm", "Desert of the True"])
        .hand(0, &["Desert's Due", "Desert of the True"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    t.mana(0, "{1}{B}").cast(0, "Desert's Due", vec![Tgt::Object(wurm)], mana_pool("CB")).unwrap();
    settle(&mut t);
    cite!(["613.4c", "608.2h"]; assert_eq!(pt(&t, wurm), (Some(3), Some(1))));
    let desert = t.find_in(0, Zone::Hand, "Desert of the True");
    t.g.act(0, Move::PlayLand(desert)).unwrap();
    settle(&mut t);
    assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Desert of the True" && t.g.controller(**o) == 0).count(), 2);
    cite!(["608.2h"]; assert_eq!(pt(&t, wurm), (Some(3), Some(1))));
}

// Rules: 611.2c, 613.4c, 704.5f
// Given: player 1 controls Savannah Lions (white 2/1), Hill Giant (red 3/3) and Craw Wurm (green
// 6/4); player 0 holds Glistening Deluge ("All creatures get -1/-1 until end of turn. Creatures
// that are green and/or white get an additional -2/-2 until end of turn.") and Grizzly Bears.
// When: player 0 casts the Deluge, then the Bears.
// Expect: the Lions die; the Giant is 2/2; the Wurm 3/1; the Bears, cast afterward, 2/2.
#[test]
fn r611_2c_glistening_deluge_colors_as_it_resolved() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Savannah Lions", "Hill Giant", "Craw Wurm"])
        .hand(0, &["Glistening Deluge", "Grizzly Bears"]).build();
    let (giant, wurm) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Craw Wurm"));
    t.mana(0, "{1}{B}{B}").cast(0, "Glistening Deluge", vec![], mana_pool("CBB")).unwrap();
    settle(&mut t);
    t.expect().rules(["704.5f"]).zone(1, Zone::Graveyard, &["Savannah Lions"]).check();
    cite!(["613.4c"]; assert_eq!((pt(&t, giant), pt(&t, wurm)), ((Some(2), Some(2)), (Some(3), Some(1)))));
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    settle(&mut t);
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["611.2c"]; assert_eq!(pt(&t, bears), (Some(2), Some(2))));
}
