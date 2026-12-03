//! Pack tactics: "Whenever this creature attacks, if you attacked with creatures with total
//! power 6 or greater this combat, …". The creatures are those declared as attackers this
//! combat, with their power as they attacked (508.1); the condition is checked as the
//! ability triggers and again as it resolves (603.4), but what becomes of the attackers after
//! they attacked doesn't change what you attacked with (rulings on pack tactics: the ability
//! resolves even if the total power drops below 6). Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, Tgt, cite, mana_pool};
use game::{Move, ObjId, Target};
use ir::Part;

fn attack(t: &mut T, names: &[&str]) {
    let attackers: Vec<ObjId> = names.iter().map(|n| t.find_in_battlefield(n)).collect();
    for _ in 0..30 {
        if t.g.part == Part::DeclareAttackers && t.g.decision.is_some() { break; }
        t.g.act(t.g.priority, Move::Pass).unwrap();
    }
    t.g.act(0, Move::Attack(attackers.iter().map(|a| (*a, Target::Player(1))).collect())).unwrap();
}

fn hunter_counters(t: &T) -> u32 { t.g.counters(t.find_in_battlefield("Gnoll Hunter")).get("+1/+1").copied().unwrap_or(0) }

#[test]
fn r603_4_gnoll_hunter_with_total_power_7_gets_a_counter() {
    let mut t = Board::new(2).battlefield(0, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]).build();
    attack(&mut t, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]);
    // 2 + 3 + 2 = 7
    cite!(["508.1", "603.4"]; assert_eq!(t.g.stack.len(), 1, "it triggers"));
    t.settle();
    cite!(["508.1", "603.4"]; assert_eq!(hunter_counters(&t), 1));
}

#[test]
fn r603_4_gnoll_hunter_with_total_power_5_does_not_trigger() {
    let mut t = Board::new(2).battlefield(0, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]).build();
    // 2 + 3 = 5; the Bears stay home
    attack(&mut t, &["Gnoll Hunter", "Hill Giant"]);
    cite!(["603.4"]; assert!(t.g.stack.is_empty(), "the condition is false as it would trigger"));
    t.settle();
    cite!(["603.4"]; assert_eq!(hunter_counters(&t), 0));
}

#[test]
fn r603_4_gnoll_hunter_resolves_after_an_attacker_dies() {
    // the Giant is destroyed with the ability on the stack: the total of what is attacking is
    // now 4, but you attacked with 7
    let mut t = Board::new(2).battlefield(0, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]).hand(0, &["Lightning Bolt"]).build();
    attack(&mut t, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]);
    assert_eq!(t.g.stack.len(), 1);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Card("Hill Giant")], mana_pool("{R}")).unwrap();
    let boundary = t.settle();
    assert!(matches!(boundary, Boundary::Priority(_)), "{boundary:?}");
    t.expect().rules(["120.6", "704.5g"]).zone(0, game::Zone::Graveyard, &["Hill Giant", "Lightning Bolt"]).check();
    cite!(["508.1", "603.4"]; assert_eq!(hunter_counters(&t), 1));
}

#[test]
fn r508_1_hobgoblin_captain_with_total_power_exactly_6_gains_first_strike() {
    // 3 + 3 = 6: first strike
    let mut t = Board::new(2).battlefield(0, &["Hobgoblin Captain", "Hill Giant"]).build();
    attack(&mut t, &["Hobgoblin Captain", "Hill Giant"]);
    t.settle();
    let captain = t.find_in_battlefield("Hobgoblin Captain");
    cite!(["508.1", "603.4"]; assert!(t.g.has(captain, "first strike")));
}
