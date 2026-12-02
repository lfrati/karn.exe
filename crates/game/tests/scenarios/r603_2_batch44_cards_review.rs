//! Review of the cards newly running in batch 44 past their checks, with real cards: Mana
//! Drain's mana at the next main phase, Sacrifice's mana value, Energy Tap's "if you do",
//! Thunderbreak Regent and Ashenmoor Liege targeted by an opponent and by their controller,
//! Ashenmoor Liege's two bonuses on a black and red creature, Lavinia, Azorius Renegade
//! countering a spell no mana was spent on, Court Hussar by the mana spent, Furnace Punisher's
//! basic lands, and Personal Sanctuary in an opponent's turn. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Mana Drain", "Sacrifice", "Energy Tap", "Thunderbreak Regent", "Ashenmoor Liege", "Lavinia, Azorius Renegade", "Court Hussar", "Furnace Punisher",
        "Personal Sanctuary", "Shivan Dragon", "Shock", "Hill Giant", "Rakdos Cackler", "Grizzly Bears", "Ornithopter", "Tundra", "Plains"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
fn shock(t: &mut T, p: usize, target: Target) {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == "Shock").expect("a Shock");
    t.mana(p, "{R}");
    t.g.act(p, paid("R", Move::Cast { card, targets: vec![vec![target]] })).unwrap();
}

// Rules: 106.4, 603.7
// Given: player 1 holds Hill Giant ({3}{R}, mana value 4); player 0 holds Mana Drain.
// When: in player 1's main phase player 1 casts the Giant and player 0 Mana Drains it.
// Expect: the Giant is countered; player 0's pool is empty until their next main phase begins,
// when it gets {C}{C}{C}{C}.
#[test]
fn r603_7_mana_drain_adds_the_mana_value_at_your_next_main_phase() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).hand(1, &["Hill Giant"]).hand(0, &["Mana Drain"]).build();
    t.mana(1, "{3}{R}").cast(1, "Hill Giant", vec![], mana_pool("CCCR")).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let giant = *t.g.stack.last().unwrap();
    t.mana(0, "{U}{U}").cast(0, "Mana Drain", vec![Tgt::Object(giant)], mana_pool("UU")).unwrap();
    drive(&mut t);
    t.expect().rules(["701.6"]).contains(1, Zone::Graveyard, "Hill Giant").check();
    t.to_no_combat(0, Part::Upkeep);
    cite!(["603.7"]; assert_eq!(t.g.players[0].pool, mana_pool("")));
    for _ in 0..20 {
        if t.g.part == Part::PrecombatMain && t.g.stack.is_empty() { break; }
        if t.g.stack.is_empty() { t.pass_all(); } else { drive(&mut t); }
    }
    cite!(["603.7", "106.4"]; assert_eq!(t.g.players[0].pool, mana_pool("CCCC")));
}

// Rules: 601.2h, 202.3
// Given: player 0 controls Hill Giant (mana value 4) and holds Sacrifice.
// When: player 0 casts Sacrifice, sacrificing the Giant.
// Expect: {B}{B}{B}{B} in the pool; the Giant in the graveyard.
#[test]
fn r601_2h_sacrifice_adds_the_sacrificed_creatures_mana_value() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hill Giant"]).hand(0, &["Sacrifice"]).build();
    let (giant, card) = (t.find_in_battlefield("Hill Giant"), t.find_in(0, Zone::Hand, "Sacrifice"));
    t.mana(0, "{B}");
    t.g.act(0, Move::WithCosts(vec![vec![giant]], Box::new(paid("B", Move::Cast { card, targets: vec![] })))).unwrap();
    drive(&mut t);
    cite!(["202.3"]; assert_eq!(t.g.players[0].pool, mana_pool("BBBB")));
    t.expect().rules(["601.2h"]).zone(0, Zone::Graveyard, &["Hill Giant", "Sacrifice"]).check();
}

// Rules: 608.2c, 701.26a
// Given: player 0 controls Hill Giant and holds Energy Tap ("Tap target untapped creature you
// control. If you do, add an amount of {C} equal to that creature's mana value.").
// When: player 0 casts Energy Tap at the Giant; on another board the Giant becomes tapped before
// it resolves.
// Expect: tapped by the spell: {C}{C}{C}{C}. Already tapped as it resolves, it isn't tapped by
// it: the target is illegal ("untapped"), so the spell does nothing.
#[test]
fn r608_2c_energy_tap_adds_mana_only_if_it_taps() {
    for tapped in [false, true] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Hill Giant"]).hand(0, &["Energy Tap"]).build();
        let giant = t.find_in_battlefield("Hill Giant");
        t.mana(0, "{U}").cast(0, "Energy Tap", vec![Tgt::Object(giant)], mana_pool("U")).unwrap();
        if tapped { t.g.tap(giant); }
        drive(&mut t);
        cite!(["608.2c"]; case: tapped; assert_eq!(t.g.players[0].pool, if tapped { mana_pool("") } else { mana_pool("CCCC") }));
    }
}

// Rules: 603.2, 115.10
// Given: player 0 controls Thunderbreak Regent and Shivan Dragon; player 1 holds two Shocks;
// player 0 holds Shock.
// When: player 1 Shocks the Shivan Dragon; then player 0 Shocks their own Regent.
// Expect: an opponent targeting a Dragon of player 0's: 3 damage to player 1 (and the Shock's 2 to
// the Dragon). Player 0's own Shock: no trigger.
#[test]
fn r603_2_thunderbreak_regent_punishes_only_an_opponents_target() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Thunderbreak Regent", "Shivan Dragon"]).hand(1, &["Shock"]).hand(0, &["Shock"]).build();
    let (regent, dragon) = (t.find_in_battlefield("Thunderbreak Regent"), t.find_in_battlefield("Shivan Dragon"));
    shock(&mut t, 1, Target::Object(dragon));
    drive(&mut t);
    cite!(["603.2"]; assert_eq!((t.g.players[1].life, t.g.obj(dragon).damage), (17, 2)));
    t.to_no_combat(0, Part::PrecombatMain);
    shock(&mut t, 0, Target::Object(regent));
    drive(&mut t);
    cite!(["603.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life, t.g.obj(regent).damage), (20, 17, 2)));
}

// Rules: 603.2, 613.4c
// Given: player 0 controls Ashenmoor Liege and Rakdos Cackler (black and red, 1/1); player 1 holds
// Shock.
// When: player 1 Shocks the Liege (4/1).
// Expect: the Cackler, black and red, gets both bonuses: 3/3. The Liege dies, and player 1 loses 4
// life.
#[test]
fn r603_2_ashenmoor_liege_two_bonuses_and_a_targeted_trigger() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Ashenmoor Liege", "Rakdos Cackler"]).hand(1, &["Shock"]).build();
    let (liege, cackler) = (t.find_in_battlefield("Ashenmoor Liege"), t.find_in_battlefield("Rakdos Cackler"));
    cite!(["613.4c"]; assert_eq!((t.g.power(cackler), t.g.toughness(cackler)), (Some(3), Some(3))));
    shock(&mut t, 1, Target::Object(liege));
    drive(&mut t);
    cite!(["603.2"]; assert_eq!((t.g.players[1].life, t.g.battlefield.contains(&liege)), (16, false)));
    assert_eq!((t.g.power(cackler), t.g.toughness(cackler)), (Some(1), Some(1)));
}

// Rules: 601.2h, 603.4
// Given: player 0 controls Lavinia, Azorius Renegade; player 1 controls one Plains and holds
// Ornithopter (mana value 0) and Shock.
// When: player 1 casts Ornithopter, spending no mana; then Shock.
// Expect: no mana was spent on the Ornithopter: it is countered. The Shock (mana value 1, one land)
// is cast and resolves.
#[test]
fn r603_4_lavinia_counters_a_spell_no_mana_was_spent_on() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Lavinia, Azorius Renegade"]).battlefield(1, &["Plains"])
        .hand(1, &["Ornithopter", "Shock"]).build();
    let card = t.find_in(1, Zone::Hand, "Ornithopter");
    t.g.act(1, Move::Cast { card, targets: vec![] }).unwrap();
    drive(&mut t);
    t.expect().rules(["603.4"]).contains(1, Zone::Graveyard, "Ornithopter").check();
    shock(&mut t, 1, Target::Player(0));
    drive(&mut t);
    cite!(["601.2h"]; assert_eq!(t.g.players[0].life, 18));
}

// Rules: 601.2h, 603.4
// Given: player 0 holds two Court Hussars ({2}{U}, "sacrifice it unless {W} was spent to cast it").
// When: player 0 casts one paying {W}{C}{U}, the other {C}{C}{U}.
// Expect: the first stays; the second is sacrificed.
#[test]
fn r601_2h_court_hussar_stays_only_if_white_was_spent() {
    for (pool, stays) in [("CWU", true), ("CCU", false)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Court Hussar"]).build();
        let card = t.find_in(0, Zone::Hand, "Court Hussar");
        t.mana(0, &format!("{{{}}}{{{}}}{{U}}", &pool[0..1], &pool[1..2]));
        t.g.act(0, paid(pool, Move::Cast { card, targets: vec![] })).unwrap();
        drive(&mut t);
        cite!(["601.2h"]; case: pool; assert_eq!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Court Hussar"), stays));
    }
}

// Rules: 603.2, 205.4c
// Given: player 0 controls Furnace Punisher; player 1 controls Tundra and Plains (one basic land).
// When: player 1's upkeep begins; then, with a second Plains, again a turn later.
// Expect: the nonbasic Tundra doesn't count: 2 damage. With two basic lands, none.
#[test]
fn r205_4c_furnace_punisher_counts_only_basic_lands() {
    for (lands, life) in [(&["Tundra", "Plains"][..], 18), (&["Tundra", "Plains", "Plains"][..], 20)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Furnace Punisher"]).battlefield(1, lands).build();
        t.to_no_combat(1, Part::Draw);
        cite!(["205.4c"]; case: lands.len(); assert_eq!(t.g.players[1].life, life));
    }
}

// Rules: 615.1, 500.1
// Given: player 0 controls Personal Sanctuary ("During your turn, prevent all damage that would be
// dealt to you."); player 1 holds two Shocks.
// When: player 1 Shocks player 0 in player 0's turn, and again in player 1's.
// Expect: the first is prevented; the second isn't: player 0 at 18.
#[test]
fn r615_1_personal_sanctuary_only_during_your_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Personal Sanctuary"]).hand(1, &["Shock", "Shock"]).build();
    t.g.act(0, Move::Pass).unwrap();
    shock(&mut t, 1, Target::Player(0));
    drive(&mut t);
    cite!(["615.1"]; assert_eq!(t.g.players[0].life, 20));
    t.to_no_combat(1, Part::PrecombatMain);
    shock(&mut t, 1, Target::Player(0));
    drive(&mut t);
    cite!(["615.1"]; assert_eq!(t.g.players[0].life, 18));
}
