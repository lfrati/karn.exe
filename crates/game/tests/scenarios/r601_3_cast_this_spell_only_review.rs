//! Review of "cast this spell only …" (55c00ee) past the r601_3 check, with one card of each
//! window and every card whose restriction is not about timing, each allowed and refused: an
//! opponent's upkeep, combat before or after blockers are declared, combat on an opponent's
//! turn, the declare attackers step when a planeswalker, not you, was attacked, your turn; an
//! opponent's creature spell, a snow land, fewer creatures than each opponent, two Doctors on
//! only one face of an adventurer, two Vampires, another green spell, another spell, a creature
//! that died. Every card is read from its Oracle text.
use crate::support::*;
use ir::mana::ManaSymbol;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Festival", "Panic", "Chaotic Strike", "Wake the Dead", "Heavy Fog", "Seedtime", "Lure of Prey", "Blizzard", "Even the Odds",
        "Twice Upon a Time // Unlikely Meeting", "Feast of Blood", "Talara's Battalion", "Hewed Stone Retainers", "Skyshroud Condor",
        "Grim Wanderer", "Teleport", "Rapid Fire", "Relentless Assault", "Grizzly Bears", "Hill Giant", "Lightning Bolt", "Shock",
        "Snow-Covered Forest", "Doctor Jane Foster", "Moonstone, Harsh Mistress", "Vampire Nighthawk", "Liliana, the Last Hope", "Giant Growth"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const NOW: &str = "that spell can't be cast now: its own text says when it may be (601.3)";

/// On this copy of the game, the players before `p` pass, so that `p` has priority.
fn priority_to(g: &mut Game, p: usize) {
    for _ in 0..g.players.len() {
        let q = g.decision_maker(g.priority);
        if q == p { return; }
        g.act(q, Move::Pass).unwrap();
    }
}

/// Would player `p` casting this card from their hand, with this mana and these targets, be
/// allowed now? Tried on a copy of the game.
fn try_cast(t: &T, p: usize, name: &str, mana: &str, targets: Vec<Vec<Target>>) -> Result<Game, String> {
    let card = t.find_in(p, Zone::Hand, name);
    let mut g = t.g.clone();
    priority_to(&mut g, p);
    for c in mana.chars() {
        g.add_mana(p, match c { 'W' => ManaSymbol::Color(Color::White), 'U' => ManaSymbol::Color(Color::Blue), 'B' => ManaSymbol::Color(Color::Black),
            'R' => ManaSymbol::Color(Color::Red), 'G' => ManaSymbol::Color(Color::Green), _ => ManaSymbol::Colorless });
    }
    g.act(p, Move::Paying(mana_pool(mana), Box::new(Move::Cast { card, targets }))).map(|_| g)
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

// Rules: 601.3
// Given: player 1 holds Festival ("Cast this spell only during an opponent's upkeep.").
// When: player 1 tries to cast it in their own upkeep, in player 0's precombat main phase, and
// in player 0's upkeep.
// Expect: only the last is allowed.
#[test]
fn r601_3_festival_only_during_an_opponents_upkeep() {
    let mut t = Board::new(2).fill(8).hand(1, &["Festival"]).build();
    to(&mut t, 1, Part::Upkeep, &[]);
    cite!(["601.3"]; case: "player 1's own upkeep"; refused(NOW): try_cast(&t, 1, "Festival", "W", vec![]));
    to(&mut t, 0, Part::PrecombatMain, &[]);
    cite!(["601.3"]; case: "player 0's main phase"; refused(NOW): try_cast(&t, 1, "Festival", "W", vec![]));
    to(&mut t, 0, Part::Upkeep, &[]);
    cite!(["601.3"]; case: "player 0's upkeep"; ok: try_cast(&t, 1, "Festival", "W", vec![]));
}

// Rules: 601.3, 509.1
// Given: player 0's Grizzly Bears; player 1 holds Panic ("Cast this spell only during combat
// before blockers are declared.") and Chaotic Strike ("Cast this spell only during combat after
// blockers are declared.").
// When: player 1 tries each in player 0's precombat main phase, beginning of combat, declare
// attackers step (the Bears attacking) and declare blockers step.
// Expect: Panic only in the beginning of combat and the declare attackers step; Chaotic Strike
// only in the declare blockers step.
#[test]
fn r601_3_panic_before_blockers_and_chaotic_strike_after() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(1, &["Panic", "Chaotic Strike"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let on = || vec![vec![Target::Object(bears)]];
    let attack = [(bears, Target::Player(1))];
    cite!(["601.3"]; case: "precombat main"; refused(NOW): try_cast(&t, 1, "Panic", "R", on()));
    cite!(["601.3"]; case: "precombat main"; refused(NOW): try_cast(&t, 1, "Chaotic Strike", "CR", on()));
    to(&mut t, 0, Part::BeginningOfCombat, &attack);
    cite!(["601.3"]; case: "beginning of combat"; ok: try_cast(&t, 1, "Panic", "R", on()));
    cite!(["601.3"]; case: "beginning of combat"; refused(NOW): try_cast(&t, 1, "Chaotic Strike", "CR", on()));
    to(&mut t, 0, Part::DeclareAttackers, &attack);
    cite!(["601.3"]; case: "declare attackers"; ok: try_cast(&t, 1, "Panic", "R", on()));
    cite!(["601.3"]; case: "declare attackers"; refused(NOW): try_cast(&t, 1, "Chaotic Strike", "CR", on()));
    to(&mut t, 0, Part::DeclareBlockers, &attack);
    cite!(["601.3", "509.1"]; case: "declare blockers"; refused(NOW): try_cast(&t, 1, "Panic", "R", on()));
    cite!(["601.3", "509.1"]; case: "declare blockers"; ok: try_cast(&t, 1, "Chaotic Strike", "CR", on()));
}

// Rules: 601.3
// Given: player 1 holds Wake the Dead ("Cast this spell only during combat on an opponent's
// turn.") and Hill Giant in their graveyard.
// When: player 1 tries it, X = 1 on the Giant, in their own beginning of combat, then in player
// 0's beginning of combat.
// Expect: refused on their own turn; allowed on player 0's.
#[test]
fn r601_3_wake_the_dead_only_in_combat_on_an_opponents_turn() {
    let mut t = Board::new(2).fill(8).hand(1, &["Wake the Dead"]).graveyard(1, &["Hill Giant"]).build();
    let giant = t.find_in(1, Zone::Graveyard, "Hill Giant");
    let wake = |t: &T| {
        let card = t.find_in(1, Zone::Hand, "Wake the Dead");
        let mut g = t.g.clone();
        priority_to(&mut g, 1);
        for s in [ManaSymbol::Colorless, ManaSymbol::Color(Color::Black), ManaSymbol::Color(Color::Black)] { g.add_mana(1, s); }
        g.act(1, Move::Paying(mana_pool("CBB"), Box::new(Move::WithX(1, Box::new(Move::Cast { card, targets: vec![vec![Target::Object(giant)]] }))))).map(|_| g)
    };
    to(&mut t, 1, Part::BeginningOfCombat, &[]);
    cite!(["601.3"]; case: "player 1's own combat"; refused(NOW): wake(&t));
    to(&mut t, 0, Part::BeginningOfCombat, &[]);
    cite!(["601.3"]; case: "player 0's combat"; ok: wake(&t));
}

// Rules: 601.3, 508.3b
// Given: player 0's Grizzly Bears and Hill Giant; player 1's Liliana, the Last Hope; player 1
// holds Heavy Fog ("Cast this spell only during the declare attackers step and only if you've
// been attacked this step.").
// When: player 0 attacks only Liliana; in another game, player 0 attacks player 1.
// Expect: refused when only the planeswalker was attacked (its ruling: "a creature needs to
// have attacked you"); allowed when player 1 was attacked.
#[test]
fn r508_3b_heavy_fog_needs_you_attacked_not_your_planeswalker() {
    for at_player in [false, true] {
        let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Liliana, the Last Hope"])
            .counters("Liliana, the Last Hope", "loyalty", 3).hand(1, &["Heavy Fog"]).build();
        let (bears, liliana) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Liliana, the Last Hope"));
        let defender = if at_player { Target::Player(1) } else { Target::Object(liliana) };
        to(&mut t, 0, Part::DeclareAttackers, &[(bears, defender)]);
        if at_player {
            cite!(["601.3", "508.3b"]; case: "player 1 attacked"; ok: try_cast(&t, 1, "Heavy Fog", "CG", vec![]));
        } else {
            cite!(["601.3", "508.3b"]; case: "only Liliana attacked"; refused(NOW): try_cast(&t, 1, "Heavy Fog", "CG", vec![]));
        }
    }
}

// Rules: 601.3
// Given: player 0 holds Teleport ("Cast this spell only during the declare attackers step.")
// and Seedtime ("Cast this spell only during your turn."); player 1 holds Seedtime too.
// When: in player 0's beginning of combat and declare attackers step, and in player 0's main
// phase.
// Expect: Teleport only in the declare attackers step; player 0's Seedtime in their turn, player
// 1's not.
#[test]
fn r601_3_teleport_in_the_declare_attackers_step_and_seedtime_in_your_turn() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Teleport", "Seedtime"]).hand(1, &["Seedtime"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["601.3"]; case: "player 0's turn"; ok: try_cast(&t, 0, "Seedtime", "CG", vec![]));
    cite!(["601.3"]; case: "not player 1's turn"; refused(NOW): try_cast(&t, 1, "Seedtime", "CG", vec![]));
    to(&mut t, 0, Part::BeginningOfCombat, &[]);
    cite!(["601.3"]; case: "beginning of combat"; refused(NOW): try_cast(&t, 0, "Teleport", "UUU", vec![vec![Target::Object(bears)]]));
    to(&mut t, 0, Part::DeclareAttackers, &[]);
    cite!(["601.3"]; case: "declare attackers"; ok: try_cast(&t, 0, "Teleport", "UUU", vec![vec![Target::Object(bears)]]));
}

// Rules: 601.3
// Given: player 0 holds Lure of Prey ("Cast this spell only if an opponent cast a creature spell
// this turn.") and Grizzly Bears; player 1 holds Grizzly Bears too.
// When: player 0 tries Lure of Prey, then casts their own Bears and tries again; then, in player
// 1's turn, player 1 casts Bears and player 0 tries again.
// Expect: refused, refused (their own creature spell), then allowed.
#[test]
fn r601_3_lure_of_prey_after_an_opponents_creature_spell() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).hand(0, &["Lure of Prey", "Grizzly Bears"]).hand(1, &["Grizzly Bears"]).build();
    cite!(["601.3"]; case: "no creature spell"; refused(NOW): try_cast(&t, 0, "Lure of Prey", "CCGG", vec![]));
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "player 0's own creature spell"; refused(NOW): try_cast(&t, 0, "Lure of Prey", "CCGG", vec![]));
    to(&mut t, 1, Part::PrecombatMain, &[]);
    t.mana(1, "{1}{G}").cast(1, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "player 1's creature spell"; ok: try_cast(&t, 0, "Lure of Prey", "CCGG", vec![]));
}

// Rules: 601.3, 205.4g
// Given: player 0 holds Blizzard ("Cast this spell only if you control a snow land.") and
// controls a Forest; in another game, a Snow-Covered Forest.
// Expect: refused with the Forest; allowed with the Snow-Covered Forest.
#[test]
fn r601_3_blizzard_needs_a_snow_land() {
    let t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Forest"]).hand(0, &["Blizzard"]).build();
    cite!(["601.3"]; case: "a Forest"; refused(NOW): try_cast(&t, 0, "Blizzard", "GG", vec![]));
    let t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Snow-Covered Forest"]).hand(0, &["Blizzard"]).build();
    cite!(["601.3", "205.4g"]; case: "a Snow-Covered Forest"; ok: try_cast(&t, 0, "Blizzard", "GG", vec![]));
}

// Rules: 601.3
// Given: three players; player 0 holds Even the Odds ("Cast this spell only if you control
// fewer creatures than each opponent.") and controls one Grizzly Bears; player 1 controls two
// Bears.
// When: player 2 controls one Bears; in another game, two.
// Expect: refused when player 2 has as many as player 0; allowed when both opponents have more.
#[test]
fn r601_3_even_the_odds_fewer_than_each_opponent() {
    for theirs in [1, 2] {
        let two = ["Grizzly Bears", "Grizzly Bears"];
        let t = Board::new(3).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &two).battlefield(2, &two[..theirs])
            .hand(0, &["Even the Odds"]).build();
        if theirs == 1 {
            cite!(["601.3"]; case: "player 2 has as many"; refused(NOW): try_cast(&t, 0, "Even the Odds", "CCW", vec![]));
        } else {
            cite!(["601.3"]; case: "both have more"; ok: try_cast(&t, 0, "Even the Odds", "CCW", vec![]));
        }
    }
}

// Rules: 601.3, 715.3a
// Given: player 0 holds Twice Upon a Time // Unlikely Meeting ("Cast this spell only if you
// control two or more Doctors." on Twice Upon a Time only) and controls Doctor Jane Foster;
// in another game, also Moonstone, Harsh Mistress (both Doctors).
// When: player 0 tries each face.
// Expect: Unlikely Meeting, the Adventure, may be cast with one Doctor; Twice Upon a Time is
// refused with one and allowed with two.
#[test]
fn r715_3a_twice_upon_a_time_restricts_its_own_face_only() {
    let card = "Twice Upon a Time // Unlikely Meeting";
    let one = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Doctor Jane Foster"]).hand(0, &[card]).build();
    let adventure = |t: &T| {
        let card = t.find_in(0, Zone::Hand, "Twice Upon a Time");
        let mut g = t.g.clone();
        for s in [ManaSymbol::Colorless, ManaSymbol::Colorless, ManaSymbol::Color(Color::Blue)] { g.add_mana(0, s); }
        g.act(0, Move::Paying(mana_pool("CCU"), Box::new(Move::CastAs(game::card::CastAs::Adventure, Box::new(Move::Cast { card, targets: vec![] }))))).map(|_| g)
    };
    cite!(["715.3a"]; case: "the Adventure with one Doctor"; ok: adventure(&one));
    cite!(["601.3"]; case: "one Doctor"; refused(NOW): try_cast(&one, 0, "Twice Upon a Time", "CCCCUU", vec![]));
    let two = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Doctor Jane Foster", "Moonstone, Harsh Mistress"]).hand(0, &[card]).build();
    cite!(["601.3"]; case: "two Doctors"; ok: try_cast(&two, 0, "Twice Upon a Time", "CCCCUU", vec![]));
}

// Rules: 601.3
// Given: player 0 holds Feast of Blood ("Cast this spell only if you control two or more
// Vampires.") and controls one Vampire Nighthawk; in another game, two; player 1's Hill Giant.
// Expect: refused with one; allowed with two.
#[test]
fn r601_3_feast_of_blood_needs_two_vampires() {
    for vampires in [1, 2] {
        let t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &vec!["Vampire Nighthawk"; vampires]).battlefield(1, &["Hill Giant"])
            .hand(0, &["Feast of Blood"]).build();
        let giant = vec![vec![Target::Object(t.find_in_battlefield("Hill Giant"))]];
        if vampires == 1 {
            cite!(["601.3"]; case: "one Vampire"; refused(NOW): try_cast(&t, 0, "Feast of Blood", "CB", giant));
        } else {
            cite!(["601.3"]; case: "two Vampires"; ok: try_cast(&t, 0, "Feast of Blood", "CB", giant));
        }
    }
}

// Rules: 601.3
// Given: player 0 holds Talara's Battalion ("Cast this spell only if you've cast another green
// spell this turn."), Lightning Bolt and Giant Growth; player 0's Grizzly Bears.
// When: player 0 tries the Battalion; casts the Bolt and tries again; casts Giant Growth and
// tries again.
// Expect: refused, refused (the Bolt isn't green), allowed.
#[test]
fn r601_3_talaras_battalion_after_another_green_spell() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Talara's Battalion", "Lightning Bolt", "Giant Growth"]).build();
    cite!(["601.3"]; case: "no spell"; refused(NOW): try_cast(&t, 0, "Talara's Battalion", "CG", vec![]));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "a red spell"; refused(NOW): try_cast(&t, 0, "Talara's Battalion", "CG", vec![]));
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Card("Grizzly Bears")], mana_pool("G")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "a green spell"; ok: try_cast(&t, 0, "Talara's Battalion", "CG", vec![]));
}

// Rules: 601.3
// Given: player 0 holds Hewed Stone Retainers and Skyshroud Condor ("Cast this spell only if
// you've cast another spell this turn."); player 1 holds Lightning Bolt.
// When: player 1 Bolts player 0 in player 0's turn; then player 0 casts Shock.
// Expect: player 1's spell isn't one player 0 cast: both refused; after the Shock both allowed.
#[test]
fn r601_3_another_spell_is_one_you_cast() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).hand(0, &["Hewed Stone Retainers", "Skyshroud Condor", "Shock"]).hand(1, &["Lightning Bolt"]).build();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Player(0)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "the Retainers after player 1's spell"; refused(NOW): try_cast(&t, 0, "Hewed Stone Retainers", "CCC", vec![]));
    cite!(["601.3"]; case: "the Condor after player 1's spell"; refused(NOW): try_cast(&t, 0, "Skyshroud Condor", "CU", vec![]));
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["601.3"]; case: "the Retainers after the Shock"; ok: try_cast(&t, 0, "Hewed Stone Retainers", "CCC", vec![]));
    cite!(["601.3"]; case: "the Condor after the Shock"; ok: try_cast(&t, 0, "Skyshroud Condor", "CU", vec![]));
}

// Rules: 601.3, 700.4
// Given: player 1 holds Grim Wanderer (flash; "Cast this spell only if a creature died this
// turn."); player 0's Grizzly Bears; player 0 holds Lightning Bolt.
// When: player 1 tries it in player 0's main phase; then player 0 Bolts their own Bears.
// Expect: refused; then allowed: whoever controlled the creature that died (its ruling).
#[test]
fn r700_4_grim_wanderer_after_any_creature_died() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Lightning Bolt"]).hand(1, &["Grim Wanderer"]).build();
    cite!(["601.3"]; case: "no creature died"; refused(NOW): try_cast(&t, 1, "Grim Wanderer", "CB", vec![]));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Card("Grizzly Bears")], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["601.3", "700.4"]; case: "player 0's Bears died"; ok: try_cast(&t, 1, "Grim Wanderer", "CB", vec![]));
}
