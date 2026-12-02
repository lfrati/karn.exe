//! Review of "can't cast more than one spell each turn" (4f50e65): a spell cast this turn counts
//! though it was cast before the rule applied, or was countered (the rulings of Rule of Law,
//! Arcane Laboratory and Deafening Silence); only the spells the rule describes count and are
//! limited; and only the players it names are (Curse of Exhaustion). Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Rule of Law", "Deafening Silence", "Ethersworn Canonist", "Curse of Exhaustion", "Counterspell", "Shock", "Lightning Bolt", "Grizzly Bears", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Whether this player could cast this card of their hand now, paying with this pool.
fn can_cast(t: &mut T, p: usize, name: &str, targets: Vec<Target>, pool: &str) -> bool {
    let card = t.find_in(p, Zone::Hand, name);
    t.mana(p, &pool.chars().map(|c| format!("{{{c}}}")).collect::<String>().replace("{C}", "{1}"));
    let mut g = t.g.clone();
    let targets = targets.into_iter().map(|target| vec![target]).collect();
    g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets }))).is_ok()
}

// Rules: 601.3, 101.2
// Given: player 0 holds Rule of Law ("Each player can't cast more than one spell each turn.") and
// Shock; player 1 holds Lightning Bolt and a second.
// When: player 0 casts Rule of Law, and it resolves.
// Expect: player 0 can't cast Shock: Rule of Law was their spell this turn, cast before the rule
// applied. Player 1 may cast one Bolt that turn, not a second.
#[test]
fn r601_3_rule_of_law_counts_the_spell_cast_before_it_applied() {
    let mut t = Board::new(2).fill(10).hand(0, &["Rule of Law", "Shock"]).hand(1, &["Lightning Bolt", "Lightning Bolt"]).build();
    t.mana(0, "{2}{W}").cast(0, "Rule of Law", vec![], mana_pool("CCW")).unwrap();
    t.resolve();
    cite!(["601.3", "101.2"]; assert!(!can_cast(&mut t, 0, "Shock", vec![Target::Player(1)], "R")));
    // player 1, in player 0's turn
    t.g.act(0, Move::Pass).unwrap();
    assert_eq!(t.g.decision_maker(t.g.priority), 1);
    let bolts: Vec<ObjId> = t.g.players[1].hand.clone();
    t.mana(1, "{R}{R}");
    t.g.act(1, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: bolts[0], targets: vec![vec![Target::Player(0)]] }))).unwrap();
    cite!(["601.3"]; assert!(t.g.clone().act(1, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: bolts[1], targets: vec![vec![Target::Player(0)]] }))).err().as_deref() == Some("an effect prohibits casting that spell (601.3)")));
}

// Rules: 601.3, 701.6a
// Given: Rule of Law on the battlefield; in player 1's turn, player 1 holds two Shocks and player
// 0 holds Counterspell.
// When: player 1 casts Shock and player 0 counters it.
// Expect: player 1 can't cast the second Shock: the countered spell counts (its ruling).
#[test]
fn r601_3_a_countered_spell_counts_toward_the_limit() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Rule of Law"]).hand(1, &["Shock", "Shock"]).hand(0, &["Counterspell"]).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let shocks: Vec<ObjId> = t.g.players[1].hand.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Shock").collect();
    t.mana(1, "{R}{R}");
    t.g.act(1, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[0], targets: vec![vec![Target::Player(0)]] }))).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let shock = t.g.stack[0];
    t.mana(0, "{U}{U}").cast(0, "Counterspell", vec![Tgt::Object(shock)], mana_pool("UU")).unwrap();
    t.resolve();
    assert!(t.g.stack.is_empty() && t.g.players[0].life == 20, "the Shock was countered");
    cite!(["601.3", "701.6a"]; assert!(t.g.clone().act(1, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[1], targets: vec![vec![Target::Player(0)]] }))).err().as_deref() == Some("an effect prohibits casting that spell (601.3)")));
}

// Rules: 601.3
// Given: player 0's Deafening Silence ("Each player can't cast more than one noncreature spell
// each turn."); player 0 holds Grizzly Bears, Shock and a second Shock.
// When: player 0 casts Grizzly Bears, then Shock.
// Expect: the Bears don't count: the first Shock is cast; the second is refused.
#[test]
fn r601_3_deafening_silence_limits_only_noncreature_spells() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Deafening Silence"]).hand(0, &["Grizzly Bears", "Shock", "Shock"]).build();
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    t.resolve();
    let shocks: Vec<ObjId> = t.g.players[0].hand.clone();
    t.mana(0, "{R}{R}");
    cite!(["601.3"]; assert!(t.g.act(0, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[0], targets: vec![vec![Target::Player(1)]] }))).is_ok()));
    t.resolve();
    cite!(["601.3"]; assert!(t.g.clone().act(0, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[1], targets: vec![vec![Target::Player(1)]] }))).err().as_deref() == Some("an effect prohibits casting that spell (601.3)")));
}

// Rules: 601.3
// Given: player 0's Ethersworn Canonist ("Each player who has cast a nonartifact spell this turn
// can't cast additional nonartifact spells."); player 0 holds Ornithopter, Shock and Grizzly
// Bears.
// When: player 0 casts Ornithopter, then Shock.
// Expect: the Ornithopter doesn't count: Shock is cast; then the Bears are refused.
#[test]
fn r601_3_ethersworn_canonist_limits_only_nonartifact_spells() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Ethersworn Canonist"]).hand(0, &["Ornithopter", "Shock", "Grizzly Bears"]).build();
    t.cast(0, "Ornithopter", vec![], mana_pool("")).unwrap();
    t.resolve();
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["601.3"]; assert!(!can_cast(&mut t, 0, "Grizzly Bears", vec![], "CG")));
}

// Rules: 601.3, 303.4
// Given: player 0's Curse of Exhaustion ("Enchanted player can't cast more than one spell each
// turn.") on player 1; each player holds two Shocks.
// When: in player 1's turn, each casts one Shock.
// Expect: player 1 can't cast a second; player 0 can.
#[test]
fn r601_3_curse_of_exhaustion_limits_only_the_enchanted_player() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Curse of Exhaustion"]).hand(0, &["Shock", "Shock"]).hand(1, &["Shock", "Shock"]).build();
    let curse = t.find_in_battlefield("Curse of Exhaustion");
    assert!(t.g.attach(curse, Target::Player(1)));
    t.to_no_combat(1, Part::PrecombatMain);
    for p in [1, 0] {
        let shocks: Vec<ObjId> = t.g.players[p].hand.clone();
        t.mana(p, "{R}{R}");
        while t.g.decision_maker(t.g.priority) != p { let q = t.g.decision_maker(t.g.priority); t.g.act(q, Move::Pass).unwrap(); }
        t.g.act(p, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[0], targets: vec![vec![Target::Player(1 - p)]] }))).unwrap();
        t.resolve();
        while t.g.decision_maker(t.g.priority) != p { let q = t.g.decision_maker(t.g.priority); t.g.act(q, Move::Pass).unwrap(); }
        let second = t.g.clone().act(p, Move::Paying(mana_pool("R"), Box::new(Move::Cast { card: shocks[1], targets: vec![vec![Target::Player(1 - p)]] })));
        cite!(["601.3", "303.4"]; case: format!("player {p}"); assert_eq!(second.is_ok(), p == 0));
    }
}
