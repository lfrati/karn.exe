//! "Players can't untap more than two permanents during their untap steps." (Static Orb): in
//! their untap step the active player untaps all their permanents (502.3) but that many of
//! those the limit is about, which ones of their choice. Every card is read from its Oracle
//! text.
use crate::support::*;
use game::state::{Choice, Decision};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Static Orb", "Winter Orb", "Mungha Wurm", "Grizzly Bears", "Forest"] {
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

// Rules: 502.3
// Given: player 0 controls an untapped Static Orb ("As long as this artifact is untapped,
// players can't untap more than two permanents during their untap steps."); player 1
// controls three tapped Grizzly Bears.
// When: player 1's untap step begins.
// Expect: player 1 chooses two of the three to untap; the third stays tapped.
#[test]
fn r502_3_static_orb_lets_the_active_player_untap_two_of_their_choice() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Static Orb"])
        .tapped(1, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).build();
    let bears = controlled(&t, 1, "Grizzly Bears");
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3"]; assert_eq!((among.len(), count), (3, 2)));
    cite!(["608.2d"]; refused("3 chosen (608.2d): choose between 2 and 2 distinct matching objects"): t.answer(1, Answer::Objects(bears.clone())).map(|_| ()));
    t.answer(1, Answer::Objects(vec![bears[0], bears[2]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &bears), [false, true, false]));
    cite!(["502.4"]; assert_eq!((t.g.active, t.g.part), (1, Part::Upkeep)));
}

// Rules: 502.3
// Given: player 0 controls a tapped Static Orb; player 1 controls three tapped Grizzly Bears.
// When: player 1's untap step begins.
// Expect: the Orb's limit doesn't apply, so all three untap (Winter Orb ruling).
#[test]
fn r502_3_a_tapped_static_orb_limits_nothing() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).tapped(0, &["Static Orb"])
        .tapped(1, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).build();
    let bears = controlled(&t, 1, "Grizzly Bears");
    t.to_no_combat(1, Part::Upkeep);
    cite!(["502.3"]; assert_eq!(tapped(&t, &bears), [false, false, false]));
}

// Rules: 502.3
// Given: player 0 controls Winter Orb ("As long as this artifact is untapped, players can't
// untap more than one land during their untap steps."); player 1 controls two tapped Forests
// and a tapped Grizzly Bears.
// When: player 1's untap step begins.
// Expect: player 1 chooses one Forest to untap; the Bears untaps as it would anyway.
#[test]
fn r502_3_winter_orb_limits_only_lands() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Winter Orb"])
        .tapped(1, &["Forest", "Forest", "Grizzly Bears"]).build();
    let forests = controlled(&t, 1, "Forest");
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    let (among, count) = to_untap_choice(&mut t, 1);
    cite!(["502.3"]; assert_eq!((among, count), (forests.clone(), 1)));
    t.answer(1, Answer::Objects(vec![forests[1]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &[forests[0], forests[1], bears]), [true, false, false]));
}

// Rules: 502.3
// Given: player 0 controls Mungha Wurm ("You can't untap more than one land during your
// untap step.") and two tapped Forests; player 1 controls two tapped Forests.
// When: player 1's untap step, then player 0's, begins.
// Expect: player 1's Forests both untap; player 0 untaps one of theirs.
#[test]
fn r502_3_mungha_wurm_limits_only_its_controller() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Mungha Wurm"]).tapped(0, &["Forest", "Forest"])
        .tapped(1, &["Forest", "Forest"]).build();
    let theirs = controlled(&t, 1, "Forest");
    t.to_no_combat(1, Part::Upkeep);
    cite!(["502.3"]; assert_eq!(tapped(&t, &theirs), [false, false]));
    let (among, count) = to_untap_choice(&mut t, 0);
    cite!(["502.3"]; assert_eq!((among.len(), count), (2, 1)));
    t.answer(0, Answer::Objects(vec![among[0]])).unwrap();
    cite!(["502.3"]; assert_eq!(tapped(&t, &among), [false, true]));
}
