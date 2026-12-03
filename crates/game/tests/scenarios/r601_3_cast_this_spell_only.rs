//! "Cast this spell only before the combat damage step.": a spell's own restriction on when it
//! may begin to be cast (601.3), however it would be cast, checked as casting begins.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Berserk", "Grizzly Bears", "Defiant Stand", "Illusory Angel", "Colossus of Sardia"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's Grizzly Bears and Berserk in hand, in player 0's precombat main phase.
fn bears() -> (T, ObjId) {
    let t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Berserk"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    (t, bears)
}

fn berserk(t: &mut T, on: ObjId) -> Result<(), String> {
    t.mana(0, "{G}").cast(0, "Berserk", vec![Tgt::Object(on)], mana_pool("G")).map(|_| ())
}

/// Pass until player 0 declares attackers, and attack player 1 with these.
fn attack(t: &mut T, with: &[ObjId]) { attack_as(t, 0, with) }

/// Pass until player `p` declares attackers, and attack the other player with these.
fn attack_as(t: &mut T, p: usize, with: &[ObjId]) {
    for _ in 0..200 {
        if matches!(t.g.decision, Some(Decision::Attackers { player }) if player == p) {
            t.g.act(p, Move::Attack(with.iter().map(|o| (*o, Target::Player(1 - p))).collect())).unwrap();
            return;
        }
        if let Some(Decision::Attackers { player }) = t.g.decision { t.g.act(player, Move::Attack(vec![])).unwrap(); continue; }
        if let Some(Decision::Blockers { player }) = t.g.decision { t.g.act(player, Move::Block(vec![])).unwrap(); continue; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    panic!("no declaration of attackers: {:?}", t.g.decision);
}

// Rules: 601.3, 510.1
// Given: player 0's Grizzly Bears attacks player 1, unblocked.
// When: player 0 casts Berserk on it in the declare attackers step; the turn goes on to its end.
// Expect: the Bears deal 4 trample damage; at the beginning of the end step they are destroyed,
// since they attacked this turn.
#[test]
fn r601_3_berserk_before_the_combat_damage_step_and_its_attacker_is_destroyed() {
    let (mut t, bears) = bears();
    attack(&mut t, &[bears]);
    cite!(["601.3"]; ok: berserk(&mut t, bears));
    t.resolve();
    cite!(["601.3"]; assert_eq!(t.g.power(bears), Some(4)));
    t.to_no_combat(0, Part::End);
    t.pass_all();
    t.expect().rules(["601.3", "510.1"]).life(1, 16).zone(0, Zone::Graveyard, &["Berserk", "Grizzly Bears"]).check();
}

// Rules: 601.3
// Given: player 0's Grizzly Bears, which hasn't attacked.
// When: player 0 casts Berserk on it in the precombat main phase, and the turn goes on to its end.
// Expect: it may be cast then; the Bears didn't attack, so the delayed ability destroys nothing.
#[test]
fn r601_3_berserk_on_a_creature_that_didnt_attack_destroys_nothing() {
    let (mut t, bears) = bears();
    cite!(["601.3"]; ok: berserk(&mut t, bears));
    t.resolve();
    t.to_no_combat(0, Part::End);
    t.pass_all();
    t.expect().rules(["601.3"]).zone(0, Zone::Battlefield, &["Grizzly Bears"]).check();
}

// Rules: 601.3
// Given: player 0's Grizzly Bears attacked; the combat damage step has begun.
// When: player 0 tries to cast Berserk in the combat damage step, then in the postcombat main
// phase.
// Expect: both are refused: the card says it is cast only before the combat damage step.
#[test]
fn r601_3_berserk_cant_be_cast_from_the_combat_damage_step_on() {
    let (mut t, bears) = bears();
    attack(&mut t, &[bears]);
    for _ in 0..50 {
        if t.g.part == Part::CombatDamage { break; }
        if let Some(Decision::Blockers { player }) = t.g.decision { t.g.act(player, Move::Block(vec![])).unwrap(); continue; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    assert_eq!(t.g.part, Part::CombatDamage);
    cite!(["601.3"]; refused("its own text says when it may be"): berserk(&mut t, bears));
    t.to_no_combat(0, Part::PostcombatMain);
    cite!(["601.3"]; refused("its own text says when it may be"): berserk(&mut t, bears));
}

fn defiant_stand(t: &mut T, on: ObjId) -> Result<(), String> {
    t.mana(0, "{1}{W}").cast(0, "Defiant Stand", vec![Tgt::Object(on)], mana_pool("CW")).map(|_| ())
}

// Rules: 601.3, 508.3b
// Given: player 1's Grizzly Bears attacks player 0; player 0 controls a tapped Hill Giant.
// When: player 0 casts Defiant Stand on the Giant in that declare attackers step.
// Expect: it may be cast, since player 0 was attacked this step: the Giant is 4/6 and untapped.
#[test]
fn r601_3_defiant_stand_when_you_have_been_attacked_this_step() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).tapped(0, &["Hill Giant"]).hand(0, &["Defiant Stand"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    attack_as(&mut t, 1, &[bears]);
    t.g.act(1, Move::Pass).unwrap();
    cite!(["601.3", "508.3b"]; ok: defiant_stand(&mut t, giant));
    t.resolve();
    cite!(["601.3"]; assert_eq!((t.g.power(giant), t.g.toughness(giant), t.g.obj(giant).tapped), (Some(4), Some(6), false)));
}

// Rules: 601.3, 508.3b
// Given: player 0's own declare attackers step, attacking player 1 with Grizzly Bears.
// When: player 0 tries to cast Defiant Stand; and, in player 0's precombat main phase.
// Expect: both are refused: player 0 wasn't attacked this step, and it isn't the declare
// attackers step.
#[test]
fn r601_3_defiant_stand_is_refused_when_you_werent_attacked() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Defiant Stand"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["601.3"]; refused("its own text says when it may be"): defiant_stand(&mut t, bears));
    attack_as(&mut t, 0, &[bears]);
    cite!(["601.3", "508.3b"]; refused("its own text says when it may be"): defiant_stand(&mut t, bears));
}

// Rules: 601.3
// Given: player 0 holds Illusory Angel and Grizzly Bears, in the precombat main phase.
// When: player 0 tries to cast the Angel first; then casts the Bears, and the Angel again.
// Expect: the first is refused; once another spell was cast this turn, the Angel may be cast.
#[test]
fn r601_3_illusory_angel_only_after_another_spell() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Illusory Angel", "Grizzly Bears"]).build();
    let angel = |t: &mut T| t.mana(0, "{2}{U}").cast(0, "Illusory Angel", vec![], mana_pool("CCU")).map(|_| ());
    cite!(["601.3"]; refused("its own text says when it may be"): angel(&mut t));
    t.g.players[0].pool = Default::default();
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    cite!(["601.3"]; ok: angel(&mut t));
    t.resolve();
    t.expect().rules(["601.3"]).zone(0, Zone::Battlefield, &["Grizzly Bears", "Illusory Angel"]).check();
}

// Rules: 602.5, 503.1
// Given: player 0's tapped Colossus of Sardia, which doesn't untap during its controller's untap
// step ("{9}: Untap this creature. Activate only during your upkeep.").
// When: player 0 activates it in their precombat main phase; then in their next upkeep.
// Expect: the first is refused; in the upkeep it may be activated, and the Colossus untaps.
#[test]
fn r602_5_colossus_of_sardia_only_during_your_upkeep() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).tapped(0, &["Colossus of Sardia"]).build();
    let colossus = t.find_in_battlefield("Colossus of Sardia");
    let untap = |t: &mut T| t.mana(0, "{9}").activate(0, "Colossus of Sardia", 2, vec![], mana_pool("CCCCCCCCC")).map(|_| ());
    cite!(["602.5"]; refused("its own text says when it may be"): untap(&mut t));
    t.g.players[0].pool = Default::default();
    t.to_no_combat(0, Part::Upkeep);
    cite!(["602.5", "503.1"]; ok: untap(&mut t));
    t.resolve();
    cite!(["602.5"]; assert!(!t.g.obj(colossus).tapped));
}
