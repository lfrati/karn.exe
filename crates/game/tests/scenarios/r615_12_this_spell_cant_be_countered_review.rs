//! Review of "this spell can't be countered and the damage can't be prevented" (be2a176) past
//! the r615_12 checks: hellbent is read as Demonfire resolves, not as it is cast; a copy of
//! Banefire has the X of the original (707.10); damage that can't be prevented leaves a
//! prevention shield it passes over for the next damage (615.12); and a Banefire whose target is
//! gone doesn't resolve, which is not countering it (608.2b, ruling). Every card is read from
//! its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Banefire", "Demonfire", "Twincast", "Cancel", "Healing Salve", "Jayemdae Tome", "Unsummon", "Inviolability", "Craw Wurm", "Lightning Bolt", "Shock"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts `spell` with X at `target`, paying `pool`: the spell on the stack.
fn cast_x(t: &mut T, spell: &str, x: u32, pool: &str, target: Target) -> ObjId {
    let card = t.find_in(0, Zone::Hand, spell);
    t.mana(0, &pool.chars().map(|c| if c == 'C' { "{C}".to_string() } else { format!("{{{c}}}") }).collect::<String>());
    t.g.act(0, paid(pool, Move::WithX(x, Box::new(Move::Cast { card, targets: vec![vec![target]] })))).unwrap();
    *t.g.stack.last().expect("the spell is on the stack")
}
/// Player 0 passes; player 1 casts Cancel at `spell`.
fn cancel(t: &mut T, spell: ObjId) {
    let cancel = t.find_in(1, Zone::Hand, "Cancel");
    t.mana(1, "{1}{U}{U}");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, paid("CUU", Move::Cast { card: cancel, targets: vec![vec![Target::Object(spell)]] })).unwrap();
}
fn resolve_all(t: &mut T) {
    for _ in 0..12 {
        if t.g.stack.is_empty() { return; }
        match t.settle() {
            Boundary::Question(p, Asked::Retarget { original, .. }) => { t.g.act(p, Move::Choose(Answer::Targets(original))).unwrap(); }
            Boundary::Priority(_) => { if t.g.stack.is_empty() { return; } t.pass_all(); }
            other => panic!("{other:?}"),
        }
    }
}
/// Player 1's Craw Wurm enchanted with player 0's Inviolability ("Prevent all damage that would be
/// dealt to enchanted creature."); Cancel in player 1's hand.
fn shielded(t: &mut T) -> ObjId {
    let wurm = t.find_in_battlefield("Craw Wurm");
    let aura = t.find_in_battlefield("Inviolability");
    assert!(t.g.attach(aura, Target::Object(wurm)));
    wurm
}

// Rules: 113.6g, 615.12, 701.6
// Given: player 0 holds Demonfire and Lightning Bolt; player 1's Craw Wurm has Inviolability.
// When: player 0 casts Demonfire (X = 4) at the Wurm, holding a card, then casts Lightning Bolt at
// player 1 in response, emptying the hand; player 1 casts Cancel at Demonfire.
// Expect: hellbent as it matters: Cancel doesn't counter it, and the 4 damage can't be prevented:
// the Wurm is exiled.
#[test]
fn r113_6g_demonfire_is_hellbent_when_its_hand_empties_after_casting() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Demonfire", "Lightning Bolt"]).hand(1, &["Cancel"])
        .battlefield(1, &["Craw Wurm"]).battlefield(0, &["Inviolability"]).build();
    let wurm = shielded(&mut t);
    let demonfire = cast_x(&mut t, "Demonfire", 4, "CCCCR", Target::Object(wurm));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    t.pass_all();
    assert!(t.g.players[0].hand.is_empty());
    cancel(&mut t, demonfire);
    resolve_all(&mut t);
    t.expect().rules(["113.6g", "701.6", "615.12"]).zone(1, Zone::Exile, &["Craw Wurm"]).zone(1, Zone::Graveyard, &["Cancel"]).life(1, 17).check();
}

// Rules: 113.6g, 701.6
// Given: player 0 holds only Demonfire and controls Jayemdae Tome ("{4}, {T}: Draw a card.").
// When: player 0 casts Demonfire (X = 2) at player 1, then draws with the Tome in response;
// player 1 casts Cancel at Demonfire.
// Expect: no longer hellbent: Demonfire is countered; player 1 stays at 20.
#[test]
fn r113_6g_demonfire_cast_hellbent_is_countered_once_a_card_is_drawn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Demonfire"]).hand(1, &["Cancel"]).battlefield(0, &["Jayemdae Tome"]).build();
    let tome = t.find_in_battlefield("Jayemdae Tome");
    let demonfire = cast_x(&mut t, "Demonfire", 2, "CCR", Target::Player(1));
    t.mana(0, "{4}");
    t.g.act(0, paid("CCCC", Move::Activate { source: tome, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    t.pass_all();
    assert_eq!(t.g.players[0].hand.len(), 1);
    cancel(&mut t, demonfire);
    resolve_all(&mut t);
    cite!(["113.6g", "701.6"]; assert_eq!(t.g.players[1].life, 20));
    t.expect().rules(["701.6"]).zone(0, Zone::Graveyard, &["Demonfire"]).check();
}

// Rules: 707.10, 107.3a, 701.6
// Given: player 0 holds Banefire and Twincast; player 1 holds Cancel.
// When: player 0 casts Banefire at player 1 with X = 4, then with X = 5, copies it with Twincast,
// and player 1 casts Cancel at the copy.
// Expect: the copy has the original's X: at 4 it is countered and player 1 takes 4 (16); at 5 it
// can't be, and player 1 takes 10 (10).
#[test]
fn r707_10_a_copy_of_banefire_has_its_x() {
    for (x, pool, life) in [(4, "CCCCR", 16), (5, "CCCCCR", 10)] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Banefire", "Twincast"]).hand(1, &["Cancel"]).build();
        let banefire = cast_x(&mut t, "Banefire", x, pool, Target::Player(1));
        t.mana(0, "{U}{U}").cast(0, "Twincast", vec![Tgt::Object(banefire)], mana_pool("UU")).unwrap();
        t.pass_all();
        if let Some((p, Asked::Retarget { original, .. })) = t.asked() { t.g.act(p, Move::Choose(Answer::Targets(original))).unwrap(); }
        let copy = *t.g.stack.last().unwrap();
        assert_ne!(copy, banefire);
        cancel(&mut t, copy);
        resolve_all(&mut t);
        cite!(["707.10", "701.6"]; case: format!("X = {x}"); assert_eq!(t.g.players[1].life, life));
    }
}

// Rules: 615.12, 615.7
// Given: player 1 has cast Healing Salve's second mode ("Prevent the next 3 damage that would be
// dealt to any target this turn.") at themselves; player 0 holds Banefire and Shock.
// When: player 0 casts Banefire with X = 5 at player 1, then Shock at player 1.
// Expect: Banefire's 5 can't be prevented and doesn't use up the shield (15); the shield then
// prevents Shock's 2 (15).
#[test]
fn r615_12_damage_that_cant_be_prevented_leaves_the_shield_for_the_next() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Banefire", "Shock"]).hand(1, &["Healing Salve"]).build();
    let salve = t.find_in(1, Zone::Hand, "Healing Salve");
    t.mana(1, "{W}");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, paid("W", Move::Modes(vec![1], Box::new(Move::Cast { card: salve, targets: vec![vec![Target::Player(1)]] })))).unwrap();
    resolve_all(&mut t);
    cast_x(&mut t, "Banefire", 5, "CCCCCR", Target::Player(1));
    resolve_all(&mut t);
    cite!(["615.12"]; assert_eq!(t.g.players[1].life, 15));
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    resolve_all(&mut t);
    cite!(["615.7", "615.12"]; assert_eq!(t.g.players[1].life, 15));
}

// Rules: 608.2b
// Given: player 0 holds Banefire; player 1 controls Craw Wurm and holds Unsummon.
// When: player 0 casts Banefire at the Wurm with X = 5; player 1 returns the Wurm to hand.
// Expect: its only target is gone, so Banefire doesn't resolve (not countered, ruling): it goes
// to the graveyard; nobody is dealt damage.
#[test]
fn r608_2b_banefire_that_cant_be_countered_still_doesnt_resolve_without_its_target() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Banefire"]).hand(1, &["Unsummon"]).battlefield(1, &["Craw Wurm"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    cast_x(&mut t, "Banefire", 5, "CCCCCR", Target::Object(wurm));
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{U}").cast(1, "Unsummon", vec![Tgt::Object(wurm)], mana_pool("U")).unwrap();
    resolve_all(&mut t);
    t.expect().rules(["608.2b"]).zone(0, Zone::Graveyard, &["Banefire"]).contains(1, Zone::Hand, "Craw Wurm").life(0, 20).life(1, 20).check();
}
