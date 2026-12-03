//! Review of "can't untap more than N permanents during their untap steps" (2070fed) past the
//! r502_3 check, with the cards it runs that no test named: Damping Field counts an artifact
//! creature as an artifact (its ruling) and lets a creature untap; Imi Statue limits its own
//! controller too; Smoke limits creatures and not lands, and asks nothing when one creature is
//! tapped; two Stoic Angels still let a player untap one creature, not two (its ruling); Winter
//! Moon limits nonbasic lands and lets a basic one untap. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Damping Field", "Imi Statue", "Smoke", "Stoic Angel", "Winter Moon", "Ornithopter", "Grizzly Bears", "Forest", "Tropical Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until this player is asked which permanents untap.
fn to_untap_choice(t: &mut T, p: usize) -> (Vec<ObjId>, usize) {
    for _ in 0..2000 {
        match t.g.decision.clone() {
            Some(Decision::Choose { player, choice: Choice::Select { among, min, max } }) => {
                assert_eq!((player, t.g.part, min), (p, Part::Untap, max));
                return (among, min);
            }
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("player {p} was never asked which permanents untap");
}

fn controlled(t: &T, p: usize, name: &str) -> Vec<ObjId> {
    t.g.battlefield.iter().copied().filter(|o| t.g.controller(*o) == p && t.g.obj(*o).chars.name == name).collect()
}

fn tapped(t: &T, objects: &[ObjId]) -> Vec<bool> { objects.iter().map(|o| t.g.obj(*o).tapped).collect() }

fn sorted(mut v: Vec<ObjId>) -> Vec<ObjId> { v.sort(); v }

// Rules: 502.3
// Given: player 0 controls Damping Field ("Players can't untap more than one artifact during
// their untap steps."); player 1 controls two tapped Ornithoppers and a tapped Grizzly Bears.
// When: player 1's untap step begins.
// Expect: player 1 chooses one of the Ornithopters, artifacts though creatures; the Bears
// untap.
#[test]
fn r502_3_damping_field_counts_artifact_creatures() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Damping Field"])
        .tapped(1, &["Ornithopter", "Ornithopter", "Grizzly Bears"]).build();
    let (thopters, bears) = (controlled(&t, 1, "Ornithopter"), t.find_in(1, Zone::Battlefield, "Grizzly Bears"));
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3"]; assert_eq!((sorted(among), count), (sorted(thopters.clone()), 1)));
    t.answer(1, Answer::Objects(vec![thopters[0]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &[thopters[0], thopters[1], bears]), [false, true, false]));
}

// Rules: 502.3
// Given: player 0 controls Imi Statue ("Players can't untap more than one artifact during their
// untap steps.") and two tapped Ornithopters.
// When: player 0's next untap step begins.
// Expect: its own controller untaps only one of them.
#[test]
fn r502_3_imi_statue_limits_its_controller_too() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Imi Statue"]).tapped(0, &["Ornithopter", "Ornithopter"]).build();
    let thopters = controlled(&t, 0, "Ornithopter");
    let (among, count) = to_untap_choice(&mut t, 0);
    cite!(["502.3"]; assert_eq!((sorted(among), count), (sorted(thopters.clone()), 1)));
    t.answer(0, Answer::Objects(vec![thopters[1]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &thopters), [true, false]));
}

// Rules: 502.3
// Given: player 0 controls Smoke ("Players can't untap more than one creature during their
// untap steps."); player 1 controls two tapped Grizzly Bears and a tapped Forest; on another
// board, one tapped Grizzly Bears and a tapped Forest.
// When: player 1's untap step begins.
// Expect: player 1 untaps one Bears of their choice and the Forest; on the other board nothing
// is asked and both untap.
#[test]
fn r502_3_smoke_limits_creatures_and_asks_nothing_within_the_limit() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Smoke"]).tapped(1, &["Grizzly Bears", "Grizzly Bears", "Forest"]).build();
    let (bears, forest) = (controlled(&t, 1, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Forest"));
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3"]; assert_eq!((sorted(among), count), (sorted(bears.clone()), 1)));
    t.answer(1, Answer::Objects(vec![bears[1]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &[bears[0], bears[1], forest]), [true, false, false]));
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Smoke"]).tapped(1, &["Grizzly Bears", "Forest"]).build();
    let (bears, forest) = (t.find_in(1, Zone::Battlefield, "Grizzly Bears"), t.find_in(1, Zone::Battlefield, "Forest"));
    t.to_no_combat(1, Part::Upkeep);
    cite!(["502.3"]; assert_eq!(tapped(&t, &[bears, forest]), [false, false]));
}

// Rules: 502.3, 101.2
// Given: player 0 controls two Stoic Angels ("Flying, vigilance / Players can't untap more than
// one creature during their untap steps."); player 1 controls three tapped Grizzly Bears.
// When: player 1's untap step begins.
// Expect: the limits don't add up (its ruling): player 1 untaps one, not two.
#[test]
fn r502_3_two_stoic_angels_still_let_one_creature_untap() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Stoic Angel", "Stoic Angel"])
        .tapped(1, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).build();
    let bears = controlled(&t, 1, "Grizzly Bears");
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3"]; assert_eq!((among.len(), count), (3, 1)));
    t.answer(1, Answer::Objects(vec![bears[2]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &bears), [true, true, false]));
}

// Rules: 502.3, 205.4c
// Given: player 0 controls Winter Moon ("Players can't untap more than one nonbasic land during
// their untap steps."); player 1 controls two tapped Tropical Islands and a tapped Forest.
// When: player 1's untap step begins.
// Expect: player 1 untaps one Tropical Island; the basic Forest untaps.
#[test]
fn r502_3_winter_moon_limits_only_nonbasic_lands() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Winter Moon"])
        .tapped(1, &["Tropical Island", "Tropical Island", "Forest"]).build();
    let (duals, forest) = (controlled(&t, 1, "Tropical Island"), t.find_in(1, Zone::Battlefield, "Forest"));
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3", "205.4c"]; assert_eq!((sorted(among), count), (sorted(duals.clone()), 1)));
    t.answer(1, Answer::Objects(vec![duals[0]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &[duals[0], duals[1], forest]), [false, true, false]));
}
