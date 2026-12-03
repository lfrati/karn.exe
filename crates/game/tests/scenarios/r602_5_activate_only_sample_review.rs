//! Sample review of "cast or activate only during a part of the turn" (55c00ee): ten of the 96
//! cards it runs that no test named, each in its window and outside it (601.3, 602.5): Stern
//! Marshal and Goblin Firestarter before attackers are declared, Eternal Dragon, Life Chisel,
//! Hell's Caretaker and Black Carriage during the upkeep, Tears of Rage in the declare attackers
//! step, Gorilla War Cry before blockers, Surprise Deployment during combat, and Scorching Winds
//! only if you've been attacked this step. Every card is read from its Oracle text.
use crate::support::*;
use game::state::{Answer, Decision};

const CARDS: [&str; 10] = ["Stern Marshal", "Goblin Firestarter", "Eternal Dragon", "Life Chisel", "Hell's Caretaker", "Tears of Rage",
    "Gorilla War Cry", "Surprise Deployment", "Scorching Winds", "Black Carriage"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Grizzly Bears", "Memnite", "Savannah Lions"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes, declining attacks and blocks except player `p`'s attack with `attackers` at player
/// 1 - p, until player `p`'s `part` with the stack empty and a player to act.
fn to(t: &mut T, p: usize, part: Part, attackers: &[ObjId]) {
    let with: Vec<(ObjId, Target)> = attackers.iter().map(|o| (*o, Target::Player(1 - p))).collect();
    for _ in 0..3000 {
        if t.g.active == p && t.g.part == part && t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))) { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { let w = if player == p { with.clone() } else { vec![] }; t.g.act(player, Move::Attack(w)).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("never reached player {p}'s {part:?}");
}

/// Passes to the end of the stack, ordering cards put into a graveyard together.
fn finish(t: &mut T) {
    for _ in 0..20 {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => return,
        }
    }
}

fn activate(t: &mut T, source: ObjId, ability: usize, targets: Vec<Vec<Target>>, mana: &str, paying: Vec<Vec<ObjId>>) -> Result<(), String> {
    t.g.players[0].pool = mana_pool(mana);
    t.g.act(0, paid(mana, Move::Activate { source, ability, targets, paying })).map(|_| ())
}
fn cast(t: &mut T, p: usize, card: ObjId, mana: &str, targets: Vec<Vec<Target>>) -> Result<(), String> {
    t.g.players[p].pool = mana_pool(mana);
    t.g.act(p, paid(mana, Move::Cast { card, targets })).map(|_| ())
}

// Rules: 602.5
// Given: player 0 controls Stern Marshal ("{T}: Target creature gets +2/+2 until end of turn.
// Activate only during your turn, before attackers are declared.") and Goblin Firestarter
// ("Sacrifice this creature: It deals 1 damage to any target. Activate only during your turn,
// before attackers are declared.") and Grizzly Bears.
// When: they activate both in their precombat main phase; on another board, in their declare
// attackers step after the Bears attack.
// Expect: in the main phase the Bears are 4/4 and player 1 is at 19; once attackers are
// declared both are refused.
#[test]
fn r602_5_stern_marshal_and_goblin_firestarter_before_attackers_only() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Stern Marshal", "Goblin Firestarter", "Grizzly Bears"]).build();
    let [marshal, goblin, bears] = ["Stern Marshal", "Goblin Firestarter", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    let mut late = t.clone();
    cite!(["602.5"]; ok: activate(&mut t, marshal, 0, vec![vec![Target::Object(bears)]], "", vec![]));
    t.resolve();
    cite!(["602.5"]; ok: activate(&mut t, goblin, 0, vec![vec![Target::Player(1)]], "", vec![]));
    t.resolve();
    cite!(["602.5"]; assert_eq!((t.g.power(bears), t.g.players[1].life), (Some(4), 19)));

    to(&mut late, 0, Part::DeclareAttackers, &[bears]);
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut late, marshal, 0, vec![vec![Target::Object(bears)]], "", vec![]));
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut late, goblin, 0, vec![vec![Target::Player(1)]], "", vec![]));
}

// Rules: 602.5
// Given: player 0 has Eternal Dragon ("{3}{W}{W}: Return this card from your graveyard to your
// hand. Activate only during your upkeep.") in their graveyard and controls Life Chisel
// ("Sacrifice a creature: You gain life equal to the sacrificed creature's toughness. Activate
// only during your upkeep."), Hell's Caretaker ("{T}, Sacrifice a creature: Return target
// creature card from your graveyard to the battlefield. Activate only during your upkeep."),
// Grizzly Bears and Memnite, with Savannah Lions in their graveyard.
// When: they activate each in their precombat main phase; then in their next upkeep.
// Expect: each is refused in the main phase; in the upkeep the Dragon returns to their hand,
// the Chisel sacrificing the Bears gains 2 life, and the Caretaker sacrificing Memnite returns
// the Lions.
#[test]
fn r602_5_upkeep_only_dragon_chisel_and_caretaker() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Life Chisel", "Hell's Caretaker", "Grizzly Bears", "Memnite"])
        .graveyard(0, &["Eternal Dragon", "Savannah Lions"]).build();
    let [chisel, caretaker, bears, memnite] = ["Life Chisel", "Hell's Caretaker", "Grizzly Bears", "Memnite"].map(|n| t.find_in_battlefield(n));
    let (dragon, lions) = (t.find_in(0, Zone::Graveyard, "Eternal Dragon"), t.find_in(0, Zone::Graveyard, "Savannah Lions"));
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut t.clone(), dragon, 1, vec![], "CCCWW", vec![]));
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut t.clone(), chisel, 0, vec![], "", vec![vec![bears]]));
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut t.clone(), caretaker, 0, vec![vec![Target::Object(lions)]], "", vec![vec![memnite]]));
    to(&mut t, 0, Part::Upkeep, &[]);
    cite!(["602.5"]; ok: activate(&mut t, dragon, 1, vec![], "CCCWW", vec![]));
    t.resolve();
    cite!(["602.5"]; ok: activate(&mut t, chisel, 0, vec![], "", vec![vec![bears]]));
    t.resolve();
    cite!(["602.5"]; ok: activate(&mut t, caretaker, 0, vec![vec![Target::Object(lions)]], "", vec![vec![memnite]]));
    t.resolve();
    t.expect().rules(["602.5"]).zone(0, Zone::Hand, &["Eternal Dragon"]).life(0, 22).contains(0, Zone::Battlefield, "Savannah Lions")
        .zone(0, Zone::Graveyard, &["Grizzly Bears", "Memnite"]).check();
}

// Rules: 602.5, 302.6
// Given: player 0 controls Black Carriage, tapped ("This creature doesn't untap during your
// untap step." / "Sacrifice a creature: Untap this creature. Activate only during your
// upkeep."), and Memnite.
// When: they activate it in their main phase; then their next turn begins and, in the upkeep,
// they sacrifice Memnite.
// Expect: refused in the main phase; still tapped after the untap step; untapped in the upkeep.
#[test]
fn r602_5_black_carriage_untaps_only_in_the_upkeep() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).tapped(0, &["Black Carriage"]).battlefield(0, &["Memnite"]).build();
    let (carriage, memnite) = (t.find_in_battlefield("Black Carriage"), t.find_in_battlefield("Memnite"));
    assert!(t.g.obj(carriage).tapped);
    cite!(["602.5"]; refused("that ability can't be activated now: its own text says when it may be (602.5)"): activate(&mut t.clone(), carriage, 2, vec![], "", vec![vec![memnite]]));
    to(&mut t, 0, Part::Upkeep, &[]);
    cite!(["302.6"]; assert!(t.g.obj(carriage).tapped));
    cite!(["602.5"]; ok: activate(&mut t, carriage, 2, vec![], "", vec![vec![memnite]]));
    t.resolve();
    cite!(["602.5"]; assert!(!t.g.obj(carriage).tapped));
}

// Rules: 601.3
// Given: player 0 controls Grizzly Bears and Memnite and holds Tears of Rage ("Cast this spell
// only during the declare attackers step. / Attacking creatures you control get +X/+0 until end
// of turn, where X is the number of attacking creatures. Sacrifice those creatures at the
// beginning of the next end step.").
// When: they cast it in the main phase; then in the declare attackers step after both attack,
// and the turn goes on to its end step.
// Expect: refused in the main phase; the Bears are 4/2 and Memnite 3/1, player 1 is at 13, and
// both are sacrificed at the end step.
#[test]
fn r601_3_tears_of_rage_in_the_declare_attackers_step() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Memnite"]).hand(0, &["Tears of Rage"]).build();
    let [bears, memnite] = ["Grizzly Bears", "Memnite"].map(|n| t.find_in_battlefield(n));
    let tears = t.find_in(0, Zone::Hand, "Tears of Rage");
    cite!(["601.3"]; refused("that spell can't be cast now: its own text says when it may be (601.3)"): cast(&mut t.clone(), 0, tears, "CCRR", vec![]));
    to(&mut t, 0, Part::DeclareAttackers, &[bears, memnite]);
    cite!(["601.3"]; ok: cast(&mut t, 0, tears, "CCRR", vec![]));
    t.resolve();
    cite!(["601.3"]; assert_eq!((t.g.power(bears), t.g.power(memnite)), (Some(4), Some(3))));
    for _ in 0..300 {
        if t.g.part == Part::End && t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))) { break; }
        match t.g.asked() {
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((p, Asked::OrderCards { cards, .. })) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["601.3"]).life(1, 13).zone(0, Zone::Graveyard, &["Grizzly Bears", "Memnite", "Tears of Rage"]).check();
}

// Rules: 601.3
// Given: player 0 controls Grizzly Bears, which attacks, and holds Gorilla War Cry ("Cast this
// spell only during combat before blockers are declared. / All creatures gain menace until end
// of turn.") and Surprise Deployment ("Cast this spell only during combat. / You may put a
// nonwhite creature card from your hand onto the battlefield. At the beginning of the next end
// step, return that creature to your hand."), with another Grizzly Bears and Savannah Lions in
// hand.
// When: they cast each in the main phase; then War Cry in the declare blockers step; then
// Surprise Deployment there, and the turn goes to its end step; on another board, War Cry in
// the declare attackers step.
// Expect: both refused in the main phase; War Cry refused once blockers are declared and
// allowed before, giving menace; Surprise Deployment offers the Bears, not the white Lions,
// and the Bears return to the hand at the end step.
#[test]
fn r601_3_gorilla_war_cry_before_blockers_and_surprise_deployment_during_combat() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"])
        .hand(0, &["Gorilla War Cry", "Surprise Deployment", "Grizzly Bears", "Savannah Lions"]).build();
    let attacker = t.find_in_battlefield("Grizzly Bears");
    let [cry, deployment, bears, lions] = ["Gorilla War Cry", "Surprise Deployment", "Grizzly Bears", "Savannah Lions"].map(|n| t.find_in(0, Zone::Hand, n));
    cite!(["601.3"]; refused("that spell can't be cast now: its own text says when it may be (601.3)"): cast(&mut t.clone(), 0, cry, "CR", vec![]));
    cite!(["601.3"]; refused("that spell can't be cast now: its own text says when it may be (601.3)"): cast(&mut t.clone(), 0, deployment, "CCCW", vec![]));
    let mut early = t.clone();
    to(&mut early, 0, Part::DeclareAttackers, &[attacker]);
    cite!(["601.3"]; ok: cast(&mut early, 0, cry, "CR", vec![]));
    early.resolve();
    cite!(["601.3"]; assert!(early.g.has(attacker, "Menace")));

    to(&mut t, 0, Part::DeclareBlockers, &[attacker]);
    cite!(["601.3"]; refused("that spell can't be cast now: its own text says when it may be (601.3)"): cast(&mut t.clone(), 0, cry, "CR", vec![]));
    cite!(["601.3"]; ok: cast(&mut t, 0, deployment, "CCCW", vec![]));
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(0, Asked::OptionalObjects { among, .. }) => {
                cite!(["601.3"]; assert!(among.contains(&bears) && !among.contains(&lions), "{among:?}"));
                t.answer(0, Answer::OptionalObjects(Some(vec![bears]))).unwrap();
            }
            Boundary::Question(0, Asked::Objects { among, .. } | Asked::Select { among, .. }) => {
                cite!(["601.3"]; assert!(among.contains(&bears) && !among.contains(&lions), "{among:?}"));
                t.answer(0, Answer::Objects(vec![bears])).unwrap();
            }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Grizzly Bears").count(), 2);
    t.to_no_combat(0, Part::End);
    finish(&mut t);
    t.expect().rules(["601.3"]).zone(0, Zone::Hand, &["Gorilla War Cry", "Grizzly Bears", "Savannah Lions"]).check();
}

// Rules: 601.3, 508.1
// Given: player 1 controls Grizzly Bears and Memnite; player 0 holds Scorching Winds ("Cast
// this spell only during the declare attackers step and only if you've been attacked this
// step. / Scorching Winds deals 1 damage to each attacking creature.") and controls Savannah
// Lions.
// When: in player 0's own declare attackers step, with the Lions attacking, they cast it; then
// in player 1's, with both of player 1's creatures attacking player 0.
// Expect: refused on player 0's turn (they weren't attacked); on player 1's, Memnite dies and
// the Bears have 1 damage; the Lions, not attacking, have none.
#[test]
fn r601_3_scorching_winds_only_if_you_were_attacked() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Savannah Lions"]).battlefield(1, &["Grizzly Bears", "Memnite"])
        .hand(0, &["Scorching Winds"]).build();
    let lions = t.find_in_battlefield("Savannah Lions");
    let [bears, memnite] = ["Grizzly Bears", "Memnite"].map(|n| t.find_in_battlefield(n));
    let winds = t.find_in(0, Zone::Hand, "Scorching Winds");
    to(&mut t, 0, Part::DeclareAttackers, &[lions]);
    cite!(["601.3"]; refused("that spell can't be cast now: its own text says when it may be (601.3)"): cast(&mut t.clone(), 0, winds, "R", vec![]));
    to(&mut t, 1, Part::DeclareAttackers, &[bears, memnite]);
    // player 1, the active player, passes first
    if t.g.priority == 1 { t.g.act(1, Move::Pass).unwrap(); }
    cite!(["601.3", "508.1"]; ok: cast(&mut t, 0, winds, "R", vec![]));
    t.resolve();
    cite!(["601.3"]; assert_eq!((t.g.obj(bears).damage, t.g.obj(lions).damage), (1, 0)));
    t.expect().rules(["601.3"]).zone(1, Zone::Graveyard, &["Memnite"]).check();
    assert!(!t.g.battlefield.contains(&memnite));
}
