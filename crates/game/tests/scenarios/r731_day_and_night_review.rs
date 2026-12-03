//! Review of day and night (38bad4c) past the r731 check, with real cards and Brutal Cathar's
//! rulings: a spell cast as another resolves is a spell the active player cast, a copy is not
//! (731.2b, 707.10), and a daybound permanent that turns over doesn't leave the battlefield, so
//! what it exiled "until it leaves" stays exiled until the back face leaves. Every card is read
//! from its Oracle text.
use crate::support::*;
use game::day_night::Time;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Brutal Cathar", "Hookhand Mariner", "Memory Plunder", "Double Vision", "Lightning Bolt", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May | Asked::Retarget { .. }) => { t.answer(p, Answer::No).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
/// Hookhand Mariner on player 0's side makes it day; player 0 and then player 1 cast nothing in
/// their turns: it is night, in player 0's main phase.
fn night(t: &mut T) {
    t.g.state_based_actions();
    assert_eq!(t.g.day_night(), Some(Time::Day));
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    assert_eq!(t.g.day_night(), Some(Time::Night));
}

// Rules: 731.2b, 608.2g, 601.2i
// Given: night; player 0 holds Memory Plunder, with Lightning Bolt in player 1's graveyard.
// When: in player 0's turn player 0 casts Memory Plunder and, as it resolves, the Bolt at player 1.
// Expect: player 0 cast two spells that turn: in player 1's untap step night becomes day.
#[test]
fn r731_2b_a_spell_cast_as_another_resolves_is_counted() {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Hookhand Mariner // Riphook Raider"]).graveyard(1, &["Lightning Bolt"]).hand(0, &["Memory Plunder"]).build();
    night(&mut t);
    let bolt = t.find_in(1, Zone::Graveyard, "Lightning Bolt");
    t.mana(0, "{U}{U}{U}{U}").cast(0, "Memory Plunder", vec![Tgt::Object(bolt)], mana_pool("UUUU")).unwrap();
    t.pass_all();
    let Some((0, Asked::Cast { .. })) = t.asked() else { panic!("expected the cast offer: {:?}", t.asked()) };
    t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
    drive(&mut t);
    assert_eq!(t.g.players[1].life, 17);
    t.to_no_combat(1, Part::Upkeep);
    cite!(["731.2b", "601.2i"]; assert_eq!(t.g.day_night(), Some(Time::Day)));
}

// Rules: 731.2b, 707.10
// Given: night; player 0 controls Double Vision ("Whenever you cast your first instant or sorcery
// spell each turn, copy that spell.") and holds Lightning Bolt.
// When: in player 0's turn player 0 Bolts player 1, and the copy is made.
// Expect: player 1 takes 6; a copy isn't cast: one spell, so it stays night.
#[test]
fn r707_10_a_copy_is_not_a_spell_cast() {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Hookhand Mariner // Riphook Raider", "Double Vision"]).hand(0, &["Lightning Bolt"]).build();
    night(&mut t);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    drive(&mut t);
    cite!(["707.10"]; assert_eq!(t.g.players[1].life, 14));
    t.to_no_combat(1, Part::Upkeep);
    cite!(["731.2b", "707.10"]; assert_eq!(t.g.day_night(), Some(Time::Night)));
}

// Rules: 701.27f, 610.3, 702.145b
// Given: player 1 controls Grizzly Bears; player 0 holds Brutal Cathar ("Whenever this creature
// enters or transforms into Brutal Cathar, exile target creature an opponent controls until this
// creature leaves the battlefield." Daybound) and Lightning Bolt.
// When: player 0 casts the Cathar, exiling the Bears; it becomes night and the Cathar turns into
// Moonrage Brute; player 0 then Bolts their own Brute.
// Expect: the ruling: transforming isn't leaving: the Bears stay exiled while it is the Brute.
// When the Brute dies, the Bears return to the battlefield under player 1's control.
#[test]
fn r610_3_brutal_cathar_turned_over_keeps_its_creature_exiled() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).hand(0, &["Brutal Cathar // Moonrage Brute", "Lightning Bolt"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{W}").cast(0, "Brutal Cathar", vec![], mana_pool("CCW")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap(); }
            Boundary::Priority(_) if !t.g.stack.is_empty() => { t.pass_all(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    t.expect().rules(["610.3"]).zone(1, Zone::Exile, &["Grizzly Bears"]).check();
    assert_eq!(t.g.day_night(), Some(Time::Day));
    // player 0 cast one spell: still day; player 1 casts none: night in player 0's untap step
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    assert_eq!(t.g.day_night(), Some(Time::Night));
    let brute = t.find_in_battlefield("Moonrage Brute");
    t.expect().rules(["701.27f", "610.3"]).zone(1, Zone::Exile, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &[]).check();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(brute)], mana_pool("R")).unwrap();
    drive(&mut t);
    t.expect().rules(["610.3"]).zone(1, Zone::Battlefield, &["Grizzly Bears"]).zone(0, Zone::Graveyard, &["Brutal Cathar", "Lightning Bolt"]).check();
    let back = t.find_in_battlefield("Grizzly Bears");
    cite!(["610.3"]; assert_eq!(t.g.controller(back), 1));
}
