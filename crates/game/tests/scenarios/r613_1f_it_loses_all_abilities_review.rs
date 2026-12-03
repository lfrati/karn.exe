//! Review of "it loses all abilities" of the permanent the text named (339403d) past the r613_1f
//! check, with real cards and their rulings, on the side that must not change: a characteristic-
//! defining ability goes too, leaving the printed number (Lhurgoyf, */1+*, is 0/1); a lord's
//! bonus to others ends; an ability gained afterward is kept (613.7); and Opportunistic Dragon
//! leaving before its trigger resolves takes nothing. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Merfolk Trickster", "Opportunistic Dragon", "Lhurgoyf", "Goblin King", "Raging Goblin", "Jump", "Grizzly Bears", "Hill Giant", "Elite Vanguard", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn pt(t: &T, o: ObjId) -> (Option<i32>, Option<i32>) { (t.g.power(o), t.g.toughness(o)) }
/// Player 0 flashes in Merfolk Trickster ("When this creature enters, tap target creature an
/// opponent controls. It loses all abilities until end of turn.") aiming its trigger at `target`.
fn trickster(t: &mut T, target: ObjId) {
    t.mana(0, "{U}{U}").cast(0, "Merfolk Trickster", vec![], mana_pool("UU")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(target)]])).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 613.1f, 604.3, 613.4a
// Given: player 1 controls Lhurgoyf ("Lhurgoyf's power is equal to the number of creature cards
// in all graveyards and its toughness is equal to that number plus 1."), with Grizzly Bears and
// Hill Giant in graveyards.
// When: player 0's Merfolk Trickster targets it.
// Expect: a 2/3 before; the ruling: */1+* with no ability defining it is 0/1.
#[test]
fn r613_4a_lhurgoyf_without_its_ability_is_0_1() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Lhurgoyf"]).graveyard(0, &["Grizzly Bears"]).graveyard(1, &["Hill Giant"])
        .hand(0, &["Merfolk Trickster"]).build();
    let goyf = t.find_in_battlefield("Lhurgoyf");
    assert_eq!(pt(&t, goyf), (Some(2), Some(3)));
    trickster(&mut t, goyf);
    cite!(["613.1f", "604.3"]; assert_eq!(pt(&t, goyf), (Some(0), Some(1))));
}

// Rules: 613.1f, 613.4c, 613.7
// Given: player 1 controls Goblin King ("Other Goblins get +1/+1 and have mountainwalk.") and
// Raging Goblin (1/1 haste); player 0 holds Merfolk Trickster.
// When: the Trickster targets the King.
// Expect: the Raging Goblin, 2/2 with mountainwalk before, is a 1/1 without it; it keeps its own
// haste.
#[test]
fn r613_1f_goblin_kings_bonus_to_others_ends() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Goblin King", "Raging Goblin"]).hand(0, &["Merfolk Trickster"]).build();
    let (king, goblin) = (t.find_in_battlefield("Goblin King"), t.find_in_battlefield("Raging Goblin"));
    assert_eq!((pt(&t, goblin), t.g.has(goblin, "Landwalk")), ((Some(2), Some(2)), true));
    trickster(&mut t, king);
    cite!(["613.1f", "613.4c"]; assert_eq!((pt(&t, goblin), t.g.has(goblin, "Landwalk"), t.g.has(goblin, "Haste")), ((Some(1), Some(1)), false, true)));
}

// Rules: 613.7, 613.1f
// Given: player 1 controls Grizzly Bears; player 0 holds Merfolk Trickster and Jump ("Target
// creature gains flying until end of turn.").
// When: the Trickster targets the Bears; then player 0 Jumps the Bears.
// Expect: Jump's effect has the later timestamp: the Bears have flying.
#[test]
fn r613_7_an_ability_gained_afterward_is_kept() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).hand(0, &["Merfolk Trickster", "Jump"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    trickster(&mut t, bears);
    assert!(t.g.abilities(bears).is_empty());
    t.mana(0, "{U}").cast(0, "Jump", vec![Tgt::Object(bears)], mana_pool("U")).unwrap();
    t.resolve();
    cite!(["613.7"]; assert!(t.g.has(bears, "Flying")));
}

// Rules: 611.2b
// Given: player 1 controls Elite Vanguard (2/1 Human Soldier); player 0 holds Opportunistic Dragon
// ("When this creature enters, choose target Human or artifact an opponent controls. For as long as
// this creature remains on the battlefield, gain control of that permanent, it loses all abilities,
// and it can't attack or block.") and Lightning Bolt.
// When: with the trigger on the stack aimed at the Vanguard, player 0 Bolts their own Dragon.
// Expect: the ruling: the Dragon left before its trigger resolved: player 1 keeps the Vanguard.
#[test]
fn r611_2b_opportunistic_dragon_gone_before_its_trigger_takes_nothing() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Elite Vanguard"]).hand(0, &["Opportunistic Dragon", "Lightning Bolt"]).build();
    let vanguard = t.find_in_battlefield("Elite Vanguard");
    t.mana(0, "{2}{R}{R}").cast(0, "Opportunistic Dragon", vec![], mana_pool("CCRR")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(vanguard)]])).unwrap(); break; }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(t.g.stack.len(), 1);
    let dragon = t.find_in_battlefield("Opportunistic Dragon");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(dragon)], mana_pool("R")).unwrap();
    t.resolve();
    assert!(t.g.stack.is_empty());
    t.expect().rules(["611.2b"]).zone(0, Zone::Graveyard, &["Lightning Bolt", "Opportunistic Dragon"]).check();
    cite!(["611.2b"]; assert_eq!(t.g.controller(vanguard), 1));
}
