//! Review of "activate only during …" (55c00ee) past the r601_3 check, with one card of each
//! window and every card whose restriction is not about timing, each allowed and refused: your
//! upkeep, an opponent's upkeep, any upkeep, combat, the end of combat step, your turn before
//! attackers are declared (and not in a second combat, by the rulings of Fire Bowman and Rapid
//! Fire), before the combat damage step, the declare attackers step when you were attacked; a
//! Swamp checked only as it is activated, three artifacts, once each turn. Every card is read
//! from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Llanowar Augur", "Trade Caravan", "Dwarven Armory", "Kjeldoran Elite Guard", "Desert", "Fire Bowman", "Rapid Fire", "Panic", "Relentless Assault",
        "Angus Mackenzie", "Kongming's Contraptions", "Coffin Puppets", "Kuldotha Phoenix", "Gate to Phyrexia", "Grizzly Bears", "Hill Giant",
        "Swamp", "Forest", "Ornithopter", "Memnite"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const NOW: &str = "that ability can't be activated now: its own text says when it may be (602.5)";

/// On this copy of the game, the players before `p` pass, so that `p` has priority.
fn priority_to(g: &mut Game, p: usize) {
    for _ in 0..g.players.len() {
        let q = g.decision_maker(g.priority);
        if q == p { return; }
        g.act(q, Move::Pass).unwrap();
    }
}

/// Would player `p` activating this ability, with this mana in their pool, these targets and
/// these objects paying its cost, be allowed now? Tried on a copy of the game.
fn try_activate(t: &T, p: usize, source: ObjId, ability: usize, mana: &str, targets: Vec<Vec<Target>>, paying: Vec<Vec<ObjId>>) -> Result<Game, String> {
    let mut g = t.g.clone();
    priority_to(&mut g, p);
    g.players[p].pool = mana_pool(mana);
    g.act(p, paid(mana, Move::Activate { source, ability, targets, paying })).map(|_| g)
}

/// Pass until player `p`'s `part` with the stack empty; `p` attacks with these whenever they
/// declare attackers, and no one blocks.
fn to(t: &mut T, p: usize, part: Part, attackers: &[(ObjId, Target)]) {
    for _ in 0..3000 {
        if t.g.active == p && t.g.part == part && t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))) { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { let with = if player == p { attackers.to_vec() } else { vec![] }; t.g.act(player, Move::Attack(with)).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("never reached player {p}'s {part:?}");
}

// Rules: 602.5
// Given: player 0's Llanowar Augur ("Sacrifice this creature: Target creature gets +3/+3 and
// gains trample until end of turn. Activate only during your upkeep."), player 1's Dwarven
// Armory ("{2}, Sacrifice a land: Put a +2/+2 counter on target creature. Activate only during
// any upkeep step.") and Forest, and player 1's Trade Caravan with two currency counters
// ("Remove two currency counters from this creature: Untap target basic land. Activate only
// during an opponent's upkeep.").
// When: each is tried in player 0's precombat main phase, player 0's upkeep and player 1's
// upkeep.
// Expect: the Augur only in player 0's upkeep; the Armory in either upkeep; the Caravan only in
// player 0's upkeep, an opponent's.
#[test]
fn r602_5_your_upkeep_any_upkeep_and_an_opponents_upkeep() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Llanowar Augur"]).battlefield(1, &["Dwarven Armory", "Trade Caravan"])
        .tapped(1, &["Forest"]).counters("Trade Caravan", "currency", 2).build();
    let (augur, armory, caravan, forest) = (t.find_in_battlefield("Llanowar Augur"), t.find_in_battlefield("Dwarven Armory"),
        t.find_in_battlefield("Trade Caravan"), t.find_in_battlefield("Forest"));
    let check = |t: &T, when: &str, augur_ok: bool, armory_ok: bool, caravan_ok: bool| {
        let a = try_activate(t, 0, augur, 0, "", vec![vec![Target::Object(augur)]], vec![]);
        let b = try_activate(t, 1, armory, 0, "CC", vec![vec![Target::Object(caravan)]], vec![vec![forest]]);
        let c = try_activate(t, 1, caravan, 1, "", vec![vec![Target::Object(forest)]], vec![]);
        if augur_ok { cite!(["602.5"]; case: when; ok: a); } else { cite!(["602.5"]; case: when; refused(NOW): a); }
        if armory_ok { cite!(["602.5"]; case: when; ok: b); } else { cite!(["602.5"]; case: when; refused(NOW): b); }
        if caravan_ok { cite!(["602.5"]; case: when; ok: c); } else { cite!(["602.5"]; case: when; refused(NOW): c); }
    };
    check(&t, "player 0's main phase", false, false, false);
    to(&mut t, 1, Part::Upkeep, &[]);
    check(&t, "player 1's upkeep", false, true, false);
    to(&mut t, 0, Part::Upkeep, &[]);
    check(&t, "player 0's upkeep", true, true, true);
}

// Rules: 602.5, 511.1
// Given: player 0's Grizzly Bears and Kjeldoran Elite Guard ("{T}: Target creature gets +2/+2
// until end of turn. … Activate only during combat."); player 1's Desert ("{T}: This land deals
// 1 damage to target attacking creature. Activate only during the end of combat step.").
// When: the Bears attack; each is tried in the precombat main phase, the declare blockers step
// and the end of combat step.
// Expect: the Guard in both combat steps, not before; the Desert only in the end of combat
// step, where the 1 damage is dealt.
#[test]
fn r602_5_during_combat_and_the_end_of_combat_step() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Kjeldoran Elite Guard"]).battlefield(1, &["Desert"]).build();
    let (bears, guard, desert) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Kjeldoran Elite Guard"), t.find_in_battlefield("Desert"));
    let on = || vec![vec![Target::Object(bears)]];
    let attack = [(bears, Target::Player(1))];
    cite!(["602.5"]; case: "main phase"; refused(NOW): try_activate(&t, 0, guard, 0, "", on(), vec![]));
    cite!(["602.5"]; case: "main phase"; refused(NOW): try_activate(&t, 1, desert, 1, "", on(), vec![]));
    to(&mut t, 0, Part::DeclareBlockers, &attack);
    cite!(["602.5"]; case: "declare blockers"; ok: try_activate(&t, 0, guard, 0, "", on(), vec![]));
    cite!(["602.5"]; case: "declare blockers"; refused(NOW): try_activate(&t, 1, desert, 1, "", on(), vec![]));
    to(&mut t, 0, Part::EndOfCombat, &attack);
    cite!(["602.5"]; case: "end of combat"; ok: try_activate(&t, 0, guard, 0, "", on(), vec![]));
    let mut g = try_activate(&t, 1, desert, 1, "", on(), vec![]).expect("the Desert in the end of combat step");
    g.act(1, Move::Pass).unwrap();
    g.act(0, Move::Pass).unwrap();
    cite!(["511.1"]; assert_eq!(g.obj(bears).damage, 1));
}

// Rules: 602.5, 508.1
// Given: player 0's Fire Bowman ("Sacrifice this creature: It deals 1 damage to any target.
// Activate only during your turn, before attackers are declared.") and Angus Mackenzie ("{G}{W}{U},
// {T}: Prevent all combat damage that would be dealt this turn. Activate only before the combat
// damage step.").
// When: each is tried in player 0's precombat main phase, in player 1's main phase, and in
// player 0's postcombat main phase.
// Expect: both in player 0's precombat main; in player 1's turn only Angus; after combat
// neither.
#[test]
fn r602_5_your_turn_before_attackers_and_before_combat_damage() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Fire Bowman", "Angus Mackenzie"]).build();
    let (bowman, angus) = (t.find_in_battlefield("Fire Bowman"), t.find_in_battlefield("Angus Mackenzie"));
    let shoot = |t: &T| try_activate(t, 0, bowman, 0, "", vec![vec![Target::Player(1)]], vec![]);
    let prevent = |t: &T| try_activate(t, 0, angus, 0, "GWU", vec![], vec![]);
    cite!(["602.5"]; case: "player 0's precombat main"; ok: shoot(&t));
    cite!(["602.5"]; case: "player 0's precombat main"; ok: prevent(&t));
    to(&mut t, 0, Part::PostcombatMain, &[]);
    cite!(["602.5", "508.1"]; case: "player 0's postcombat main"; refused(NOW): shoot(&t));
    cite!(["602.5"]; case: "player 0's postcombat main"; refused(NOW): prevent(&t));
    to(&mut t, 1, Part::PrecombatMain, &[]);
    t.g.act(1, Move::Pass).unwrap();
    cite!(["602.5"]; case: "player 1's main"; refused(NOW): shoot(&t));
    cite!(["602.5"]; case: "player 1's main"; ok: prevent(&t));
}

// Rules: 602.5, 601.3, 500.8, 505.1a
// Given: player 0's Fire Bowman and Grizzly Bears; player 0 holds Relentless Assault ("After
// this main phase, there is an additional combat phase followed by an additional main
// phase."), Rapid Fire ("Cast this spell only before blockers are declared.") and Panic ("Cast
// this spell only during combat before blockers are declared.").
// When: after a first combat where the Bears attack, player 0 casts Relentless Assault; in the
// beginning of the additional combat, player 0 tries the Bowman, Rapid Fire and Panic.
// Expect: the Bowman and Rapid Fire refused: "before attackers/blockers are declared" is before
// the declare attackers/blockers step of the first combat phase of the turn (the rulings of
// Fire Bowman and Rapid Fire); Panic allowed: "during combat before blockers are declared" is of
// each combat phase (its ruling).
#[test]
fn r500_8_before_attackers_are_declared_is_only_before_the_first_combat() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Fire Bowman", "Grizzly Bears"]).hand(0, &["Relentless Assault", "Rapid Fire", "Panic"]).build();
    let (bowman, bears) = (t.find_in_battlefield("Fire Bowman"), t.find_in_battlefield("Grizzly Bears"));
    to(&mut t, 0, Part::PostcombatMain, &[(bears, Target::Player(1))]);
    let turn = t.g.turn;
    t.mana(0, "{2}{R}{R}").cast(0, "Relentless Assault", vec![], mana_pool("CCRR")).unwrap();
    t.resolve();
    to(&mut t, 0, Part::BeginningOfCombat, &[]);
    cite!(["500.8"]; assert_eq!(t.g.turn, turn, "the additional combat of the same turn"));
    cite!(["602.5"]; case: "the Bowman"; refused(NOW): try_activate(&t, 0, bowman, 0, "", vec![vec![Target::Player(1)]], vec![]));
    let rapid = t.find_in(0, Zone::Hand, "Rapid Fire");
    let mut g = t.g.clone();
    g.players[0].pool = mana_pool("CCCW");
    cite!(["601.3"]; case: "Rapid Fire"; refused("that spell can't be cast now: its own text says when it may be (601.3)"):
        g.act(0, paid("CCCW", Move::Cast { card: rapid, targets: vec![vec![Target::Object(bears)]] })));
    let panic = t.find_in(0, Zone::Hand, "Panic");
    let mut g = t.g.clone();
    g.players[0].pool = mana_pool("R");
    cite!(["601.3"]; case: "Panic"; ok: g.act(0, paid("R", Move::Cast { card: panic, targets: vec![vec![Target::Object(bears)]] })));
}

// Rules: 602.5, 508.3b
// Given: player 1's Kongming's Contraptions ("{T}: This creature deals 2 damage to target
// attacking creature. Activate only during the declare attackers step and only if you've been
// attacked this step."); player 0's Hill Giant.
// When: the Giant attacks player 1; in another game, it doesn't attack.
// Expect: allowed in the declare attackers step when attacked, the Giant dealt 2; refused when
// not attacked (no attacking creature is needed to see it refused for the window).
#[test]
fn r508_3b_kongmings_contraptions_when_you_were_attacked() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Hill Giant"]).battlefield(1, &["Kongming's Contraptions"]).build();
    let (giant, contraptions) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Kongming's Contraptions"));
    cite!(["602.5"]; case: "main phase"; refused(NOW): try_activate(&t, 1, contraptions, 0, "", vec![vec![Target::Object(giant)]], vec![]));
    to(&mut t, 0, Part::DeclareAttackers, &[(giant, Target::Player(1))]);
    let mut g = try_activate(&t, 1, contraptions, 0, "", vec![vec![Target::Object(giant)]], vec![]).expect("attacked this step");
    g.act(1, Move::Pass).unwrap();
    g.act(0, Move::Pass).unwrap();
    cite!(["508.3b"]; assert_eq!(g.obj(giant).damage, 2));
    // the next step: no longer attacked "this step"
    to(&mut t, 0, Part::DeclareBlockers, &[(giant, Target::Player(1))]);
    cite!(["602.5"]; case: "declare blockers"; refused(NOW): try_activate(&t, 1, contraptions, 0, "", vec![vec![Target::Object(giant)]], vec![]));
}

// Rules: 602.5, 602.2
// Given: Coffin Puppets in player 0's graveyard ("Sacrifice two lands: Return this card from
// your graveyard to the battlefield. Activate only during your upkeep and only if you control a
// Swamp."); player 0 controls a Swamp and a Forest; in another game, two Forests.
// When: player 0 activates it in their upkeep, sacrificing both lands.
// Expect: allowed with the Swamp though it is sacrificed for the cost (its ruling: it checks
// only on activation), and the Puppets return; refused with two Forests.
#[test]
fn r602_5_coffin_puppets_checks_its_swamp_only_as_it_is_activated() {
    for swamp in [true, false] {
        let lands = if swamp { ["Swamp", "Forest"] } else { ["Forest", "Forest"] };
        let mut t = Board::new(2).fill(8).active(1).at(Part::End).battlefield(0, &lands).graveyard(0, &["Coffin Puppets"]).build();
        to(&mut t, 0, Part::Upkeep, &[]);
        let puppets = t.find_in(0, Zone::Graveyard, "Coffin Puppets");
        let lands: Vec<ObjId> = t.g.battlefield.clone();
        let tried = try_activate(&t, 0, puppets, 0, "", vec![], vec![lands.clone()]);
        if swamp {
            cite!(["602.5"]; ok: tried);
            t.g.act(0, paid("", Move::Activate { source: puppets, ability: 0, targets: vec![], paying: vec![lands] })).unwrap();
            loop {
                match t.settle() {
                    Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
                    Boundary::Priority(_) => break,
                    other => panic!("{other:?}"),
                }
            }
            cite!(["602.5"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Coffin Puppets")));
        } else {
            cite!(["602.5"]; case: "two Forests"; refused("the activation condition does not hold (602.5)"): tried);
        }
    }
}

// Rules: 602.5
// Given: Kuldotha Phoenix in player 0's graveyard ("Metalcraft — {4}: Return this card from
// your graveyard to the battlefield. Activate only during your upkeep and only if you control
// three or more artifacts."); player 0 controls Ornithopter and Memnite; in another game, also
// another Ornithopter.
// When: player 0 activates it in their upkeep.
// Expect: refused with two artifacts; allowed with three.
#[test]
fn r602_5_kuldotha_phoenix_with_three_artifacts() {
    for artifacts in [2, 3] {
        let mut t = Board::new(2).fill(8).active(1).at(Part::End).battlefield(0, &["Ornithopter", "Memnite", "Ornithopter"][..artifacts])
            .graveyard(0, &["Kuldotha Phoenix"]).build();
        to(&mut t, 0, Part::Upkeep, &[]);
        let phoenix = t.find_in(0, Zone::Graveyard, "Kuldotha Phoenix");
        let tried = try_activate(&t, 0, phoenix, 1, "CCCC", vec![], vec![]);
        if artifacts == 2 { cite!(["602.5"]; case: "two artifacts"; refused("the activation condition does not hold (602.5)"): tried); } else { cite!(["602.5"]; case: "three artifacts"; ok: tried); }
    }
}

// Rules: 602.5b
// Given: player 0's Gate to Phyrexia ("Sacrifice a creature: Destroy target artifact. Activate
// only during your upkeep and only once each turn."), two Grizzly Bears; player 1's two
// Ornithopters.
// When: in player 0's upkeep player 0 activates it, then tries again.
// Expect: the first destroys an Ornithopter; the second is refused.
#[test]
fn r602_5b_gate_to_phyrexia_once_each_turn() {
    let mut t = Board::new(2).fill(8).active(1).at(Part::End).battlefield(0, &["Gate to Phyrexia", "Grizzly Bears", "Grizzly Bears"])
        .battlefield(1, &["Ornithopter", "Ornithopter"]).build();
    to(&mut t, 0, Part::Upkeep, &[]);
    let gate = t.find_in_battlefield("Gate to Phyrexia");
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    let thopters: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Ornithopter").collect();
    t.g.act(0, paid("", Move::Activate { source: gate, ability: 0, targets: vec![vec![Target::Object(thopters[0])]], paying: vec![vec![bears[0]]] })).unwrap();
    t.resolve();
    cite!(["602.5b"]; assert!(!t.g.battlefield.contains(&thopters[0])));
    cite!(["602.5b"]; refused("that ability is activated only once each turn"): try_activate(&t, 0, gate, 0, "", vec![vec![Target::Object(thopters[1])]], vec![vec![bears[1]]]));
}
