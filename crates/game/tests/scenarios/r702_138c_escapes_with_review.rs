//! Review of "escapes with" (a6162ac) past the r702_138c check, with cards it runs that no test
//! named: each escaped creature enters with its own number of counters (Ox of Agonas, Underworld
//! Charger, Voracious Typhon, Phoenix of Ash, Loathsome Chimera, Underworld Rage-Hound), its
//! other abilities still work (the Ox's enters trigger, the Charger can't block, the Phoenix has
//! haste), its escape cost asks for exactly its own number of other cards, and a Clone copying
//! an escaped creature was not cast with escape and gets no counters (702.138c, 707.2). Every
//! card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastRoute;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Ox of Agonas", "Underworld Charger", "Voracious Typhon", "Phoenix of Ash", "Loathsome Chimera", "Underworld Rage-Hound", "Clone",
        "Memnite", "Grizzly Bears", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts `name` from their graveyard with escape, exiling `others` of the Memnites
/// there, paying `mana`.
fn escape(t: &mut T, name: &str, mana: &str, others: usize) -> Result<(), String> {
    let card = t.find_in(0, Zone::Graveyard, name);
    let paid: Vec<ObjId> = t.g.players[0].graveyard.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Memnite").take(others).collect();
    t.g.act(0, Move::Paying(mana_pool(mana), Box::new(Move::CastVia(CastRoute::Escape,
        Box::new(Move::WithCosts(vec![paid], Box::new(Move::Cast { card, targets: vec![] }))))))).map(|_| ())
}

fn plus(t: &T, o: ObjId) -> u32 { t.g.counters(Target::Object(o)).get("+1/+1").copied().unwrap_or(0) }

fn pt(t: &T, o: ObjId) -> (Option<i32>, Option<i32>) { (t.g.power(o), t.g.toughness(o)) }

fn memnites(n: usize) -> Vec<&'static str> { vec!["Memnite"; n] }

// Rules: 702.138a, 702.138c, 603.2
// Given: Ox of Agonas ("When this creature enters, discard your hand, then draw three cards. /
// Escape—{R}{R}, Exile eight other cards from your graveyard. / This creature escapes with a
// +1/+1 counter on it.") and eight Memnites are in player 0's graveyard; player 0 holds Grizzly
// Bears.
// When: player 0 escapes it exiling seven; then eight.
// Expect: seven is refused; with eight it is a 5/3 with one counter, the Bears are discarded and
// player 0 holds three cards.
#[test]
fn r702_138c_ox_of_agonas_escapes_with_one_counter_and_its_trigger() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Ox of Agonas"]).graveyard(0, &memnites(8)).hand(0, &["Grizzly Bears"]).build();
    t.mana(0, "{R}{R}");
    cite!(["702.138a", "601.2h"]; refused("asks for exactly 8 card(s): 7 chosen"): escape(&mut t.clone(), "Ox of Agonas", "RR", 7));
    cite!(["702.138a"]; ok: escape(&mut t, "Ox of Agonas", "RR", 8));
    t.resolve();
    let ox = t.find_in(0, Zone::Battlefield, "Ox of Agonas");
    cite!(["702.138c"]; assert_eq!((plus(&t, ox), pt(&t, ox)), (1, (Some(5), Some(3)))));
    t.expect().rules(["603.2", "701.9a"]).zone(0, Zone::Graveyard, &["Grizzly Bears"]).check();
    cite!(["121.1"]; assert_eq!(t.g.players[0].hand.len(), 3));
    cite!(["702.138a"]; assert_eq!(t.g.exile.len(), 8));
}

// Rules: 702.138c, 509.1b
// Given: Underworld Charger ("This creature can't block. / Escape—{4}{B}, Exile three other
// cards ... / This creature escapes with two +1/+1 counters on it.") and three Memnites are in
// player 0's graveyard; player 0 controls Ornithopter and player 1 Grizzly Bears.
// When: player 0 escapes it; in player 1's turn the Bears attack.
// Expect: it is a 5/5; blocking with it is refused, with the Ornithopter is not.
#[test]
fn r702_138c_underworld_charger_escapes_with_two_and_still_cant_block() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Underworld Charger"]).graveyard(0, &memnites(3)).battlefield(0, &["Ornithopter"])
        .battlefield(1, &["Grizzly Bears"]).build();
    t.mana(0, "{4}{B}");
    cite!(["702.138a"]; ok: escape(&mut t, "Underworld Charger", "CCCCB", 3));
    t.resolve();
    let (charger, bears) = (t.find_in(0, Zone::Battlefield, "Underworld Charger"), t.find_in_battlefield("Grizzly Bears"));
    cite!(["702.138c"]; assert_eq!((plus(&t, charger), pt(&t, charger)), (2, (Some(5), Some(5)))));
    t.to_no_combat(1, Part::PrecombatMain);
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 1 })) { break; }
        let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    t.g.act(1, Move::Attack(vec![(bears, Target::Player(0))])).unwrap();
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Blockers { player: 0 })) { break; }
        let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["509.1b"]; assert!(matches!(t.g.decision, Some(Decision::Blockers { player: 0 })), "{:?}", t.g.decision));
    cite!(["509.1b"]; refused("Underworld Charger can't block Grizzly Bears"): t.g.clone().act(0, Move::Block(vec![(charger, bears)])));
    let thopter = t.find_in_battlefield("Ornithopter");
    cite!(["509.1a"]; ok: t.g.act(0, Move::Block(vec![(thopter, bears)])));
}

// Rules: 702.138c, 707.2
// Given: Voracious Typhon ("Escape—{5}{G}{G}, Exile four other cards ... / This creature escapes
// with three +1/+1 counters on it.") and four Memnites are in player 0's graveyard; player 0
// holds Clone.
// When: player 0 escapes the Typhon, then casts Clone copying it.
// Expect: the Typhon is 7/7; the Clone, a copy not cast with escape, is a 4/4 with no counters.
#[test]
fn r707_2_a_clone_of_an_escaped_typhon_gets_no_counters() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Voracious Typhon"]).graveyard(0, &memnites(4)).hand(0, &["Clone"]).build();
    t.mana(0, "{5}{G}{G}");
    cite!(["702.138a"]; ok: escape(&mut t, "Voracious Typhon", "CCCCCGG", 4));
    t.resolve();
    let typhon = t.find_in(0, Zone::Battlefield, "Voracious Typhon");
    cite!(["702.138c"]; assert_eq!((plus(&t, typhon), pt(&t, typhon)), (3, (Some(7), Some(7)))));
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("CCCU")).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::Objects { .. } | Asked::OptionalObjects { .. } | Asked::Select { .. }) => { t.answer(0, Answer::Objects(vec![typhon])).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    let copy = *t.g.battlefield.iter().find(|o| **o != typhon && t.g.obj(**o).chars.name == "Voracious Typhon").expect("the Clone is a copy");
    cite!(["707.2", "702.138c"]; assert_eq!((plus(&t, copy), pt(&t, copy)), (0, (Some(4), Some(4)))));
}

// Rules: 702.138c, 702.10b
// Given: Phoenix of Ash (2/2 flying, haste; "Escape—{2}{R}{R}, Exile three other cards ... / This
// creature escapes with a +1/+1 counter on it.") and three Memnites are in player 0's graveyard.
// When: player 0 escapes it and attacks with it at once.
// Expect: a 3/3 with flying; it attacks the turn it came, and player 1 loses 3.
#[test]
fn r702_10b_an_escaped_phoenix_of_ash_attacks_at_once() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Phoenix of Ash"]).graveyard(0, &memnites(3)).build();
    t.mana(0, "{2}{R}{R}");
    cite!(["702.138a"]; ok: escape(&mut t, "Phoenix of Ash", "CCRR", 3));
    t.resolve();
    let phoenix = t.find_in(0, Zone::Battlefield, "Phoenix of Ash");
    cite!(["702.138c"]; assert_eq!((plus(&t, phoenix), pt(&t, phoenix)), (1, (Some(3), Some(3)))));
    cite!(["702.9a"]; assert!(t.g.has(phoenix, "Flying")));
    t.pass_all();
    for _ in 0..20 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) { break; }
        let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
        t.g.act(p, Move::Pass).unwrap();
    }
    cite!(["702.10b"]; ok: t.g.act(0, Move::Attack(vec![(phoenix, Target::Player(1))])));
    t.to_no_combat(0, Part::PostcombatMain);
    t.expect().rules(["510.1"]).life(1, 17).check();
}

// Rules: 702.138c, 508.1d
// Given: Loathsome Chimera (4/1; escapes with a +1/+1 counter, exiling three) and Underworld
// Rage-Hound (3/1, "attacks each combat if able"; escapes with a +1/+1 counter, exiling three)
// are in player 0's graveyard with six Memnites; player 0 holds a Loathsome Chimera too.
// When: player 0 casts the Chimera from their hand, then escapes the other Chimera and the
// Hound; then declares no attackers in the next turn.
// Expect: the Chimera cast from the hand is 4/1; the escaped one is 5/2, the Hound 4/2; declaring
// no attackers, with the Hound able, is refused.
#[test]
fn r702_138c_loathsome_chimera_and_rage_hound() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Loathsome Chimera", "Underworld Rage-Hound"]).graveyard(0, &memnites(6))
        .hand(0, &["Loathsome Chimera"]).build();
    t.mana(0, "{2}{G}").cast(0, "Loathsome Chimera", vec![], mana_pool("CCG")).unwrap();
    t.resolve();
    let cast = t.find_in(0, Zone::Battlefield, "Loathsome Chimera");
    t.mana(0, "{4}{G}");
    cite!(["702.138a"]; ok: escape(&mut t, "Loathsome Chimera", "CCCCG", 3));
    t.resolve();
    let escaped = *t.g.battlefield.iter().find(|o| **o != cast && t.g.obj(**o).chars.name == "Loathsome Chimera").expect("escaped");
    t.mana(0, "{3}{R}");
    cite!(["702.138a"]; ok: escape(&mut t, "Underworld Rage-Hound", "CCCR", 3));
    t.resolve();
    let hound = t.find_in(0, Zone::Battlefield, "Underworld Rage-Hound");
    cite!(["702.138c"]; assert_eq!((pt(&t, cast), pt(&t, escaped), pt(&t, hound)), ((Some(4), Some(1)), (Some(5), Some(2)), (Some(4), Some(2)))));
    cite!(["702.138c"]; assert_eq!((plus(&t, cast), plus(&t, escaped), plus(&t, hound)), (0, 1, 1)));
    t.to_no_combat(1, Part::PrecombatMain);
    for _ in 0..200 {
        if matches!(t.g.decision, Some(Decision::Attackers { player: 0 })) { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { let Some((p, Asked::Priority)) = t.g.asked() else { panic!("{:?}", t.g.asked()) }; t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    cite!(["508.1d"]; refused("Underworld Rage-Hound attacks if able"): t.g.clone().act(0, Move::Attack(vec![])));
}
