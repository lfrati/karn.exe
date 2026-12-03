//! "You may pay any amount of {E}", "of life": the payer chooses the number as they pay, zero
//! too, but no more {E} than they have nor more life than their life total (107.1c, 107.14,
//! 119.4); "that much" is what was paid. Every card is read from its Oracle text.
use crate::support::{Board, Boundary, T, cite, mana_pool, on};
use game::binding::Value;
use game::legal::Asked;
use game::state::Answer;
use game::{Move, Target, Zone};

fn energy(t: &T, p: usize) -> u32 { t.g.counters(Target::Player(p)).get("energy").copied().unwrap_or(0) }

/// Settles to the number asked of player 0; its ceiling.
fn most(t: &mut T) -> u32 {
    match t.settle() {
        Boundary::Question(0, Asked::Number { min: 0, max }) => max,
        other => panic!("the amount is asked: {other:?}"),
    }
}
/// Chooses `n`, then pays it, or declines the payment.
fn pay(t: &mut T, n: u32, paid: bool) {
    t.g.act(0, Move::Choose(Answer::Value(Value::Number(n)))).unwrap();
    let Some((0, Asked::Pay { .. })) = t.g.asked() else { panic!("the payment is asked: {:?}", t.g.asked()) };
    let answer = if paid { Answer::Pay { plan: vec![], with: None, tapped: vec![] } } else { Answer::No };
    t.g.act(0, Move::Choose(answer)).unwrap();
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Galvanic Discharge", "Harnessed Lightning", "Die Young", "Aether Spike", "Vizkopa Confessor", "Craw Wurm", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0, with one {E}, casts Galvanic Discharge at player 1's Craw Wurm (6/4): "Choose
/// target creature or planeswalker. You get {E}{E}{E} (three energy counters), then you may pay
/// any amount of {E}. Galvanic Discharge deals that much damage to that permanent."
fn discharge() -> T {
    let mut t = Board::new(2).fill(5).hand(0, &["Galvanic Discharge"]).battlefield(1, &["Craw Wurm"]).build();
    t.g.put_counters(Target::Player(0), "energy", 1);
    t.mana(0, "{R}");
    t.cast(0, "Galvanic Discharge", vec![on(1, Zone::Battlefield, "Craw Wurm")], mana_pool("R")).unwrap();
    t
}

#[test]
fn r107_14_no_more_energy_than_the_player_has_can_be_paid() {
    let mut t = discharge();
    cite!(["107.14", "107.1c"]; assert_eq!(most(&mut t), 4));
}

#[test]
fn r107_1c_that_much_damage_is_the_energy_paid() {
    let mut t = discharge();
    let _ = most(&mut t);
    pay(&mut t, 4, true);
    t.resolve();
    cite!(["107.14"]; assert_eq!(energy(&t, 0), 0));
    cite!(["107.1c", "704.5g"]; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Craw Wurm")));
}

#[test]
fn r107_1c_three_paid_is_three_damage() {
    let mut t = discharge();
    let _ = most(&mut t);
    pay(&mut t, 3, true);
    t.resolve();
    cite!(["107.14"]; assert_eq!(energy(&t, 0), 1));
    let wurm = t.find_in(1, Zone::Battlefield, "Craw Wurm");
    cite!(["107.1c"]; assert_eq!(t.g.obj(wurm).damage, 3));
}

#[test]
fn r107_1c_zero_paid_deals_no_damage() {
    let mut t = discharge();
    let _ = most(&mut t);
    pay(&mut t, 0, true);
    t.resolve();
    cite!(["107.1c"]; assert_eq!(energy(&t, 0), 4));
    let wurm = t.find_in(1, Zone::Battlefield, "Craw Wurm");
    cite!(["107.1c"]; assert_eq!(t.g.obj(wurm).damage, 0));
}

#[test]
fn r118_12_a_payment_declined_deals_no_damage() {
    let mut t = discharge();
    let _ = most(&mut t);
    pay(&mut t, 2, false);
    t.resolve();
    cite!(["118.12"]; assert_eq!(energy(&t, 0), 4));
    let wurm = t.find_in(1, Zone::Battlefield, "Craw Wurm");
    cite!(["118.12"]; assert_eq!(t.g.obj(wurm).damage, 0));
}

/// Player 0 casts Die Young at player 1's Grizzly Bears (2/2): "Choose target creature. You
/// get {E}{E} (two energy counters), then you may pay any amount of {E}. The creature gets
/// -1/-1 until end of turn for each {E} paid this way."
fn die_young(paid: u32) -> T {
    let mut t = Board::new(2).fill(5).hand(0, &["Die Young"]).battlefield(1, &["Grizzly Bears"]).build();
    t.mana(0, "{1}{B}");
    t.cast(0, "Die Young", vec![on(1, Zone::Battlefield, "Grizzly Bears")], mana_pool("CB")).unwrap();
    assert_eq!(most(&mut t), 2);
    pay(&mut t, paid, true);
    t.resolve();
    t
}

#[test]
fn r107_1c_one_energy_paid_is_minus_1_minus_1() {
    let t = die_young(1);
    let bears = t.find_in(1, Zone::Battlefield, "Grizzly Bears");
    cite!(["107.1c", "613.4c"]; assert_eq!((t.g.power(bears), t.g.toughness(bears)), (Some(1), Some(1))));
    cite!(["107.14"]; assert_eq!(energy(&t, 0), 1));
}

#[test]
fn r107_1c_two_energy_paid_kill_the_bears() {
    let t = die_young(2);
    cite!(["107.1c", "704.5f"]; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
}

/// Player 1 casts Hill Giant; player 0, with one {E}, responds with Aether Spike: "Choose
/// target spell. You get {E}{E} (two energy counters), then you may pay any amount of {E}.
/// Counter that spell unless its controller pays {1} for each {E} paid this way."
#[test]
fn r107_1c_the_spells_controller_pays_1_for_each_energy_paid() {
    let mut t = Board::new(2).fill(5).active(1).hand(0, &["Aether Spike"]).hand(1, &["Hill Giant"]).build();
    t.g.put_counters(Target::Player(0), "energy", 1);
    t.mana(1, "{3}{R}");
    t.cast(1, "Hill Giant", vec![], mana_pool("{3}{R}")).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{1}{U}");
    t.cast(0, "Aether Spike", vec![on(1, Zone::Stack, "Hill Giant")], mana_pool("CU")).unwrap();
    cite!(["107.14"]; assert_eq!(most(&mut t), 3));
    pay(&mut t, 3, true);
    let cost = match t.settle() { Boundary::Question(1, Asked::Pay { cost, .. }) => cost, other => panic!("the Giant's controller pays: {other:?}") };
    cite!(["107.1c", "118.12"]; assert_eq!(cost.0, vec![ir::mana::ManaSymbol::Generic(3)]));
    t.g.act(1, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    cite!(["701.6a"]; assert!(t.g.players[1].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Hill Giant")));
}

/// Player 0, at 7 life, casts Vizkopa Confessor; its trigger targets player 1, who holds
/// Lightning Bolt and Shock: "When this creature enters, pay any amount of life. Target
/// opponent reveals that many cards from their hand. You choose one of them and exile it."
fn confessor() -> T {
    let mut t = Board::new(2).fill(5).life(7).hand(0, &["Vizkopa Confessor"]).hand(1, &["Lightning Bolt", "Shock"]).build();
    t.mana(0, "{3}{W}{B}");
    t.cast(0, "Vizkopa Confessor", vec![], mana_pool("CCCWB")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Targets { .. }) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Player(1)]])).unwrap(); }
            _ => break,
        }
    }
    t
}

#[test]
fn r119_4_no_more_life_than_the_life_total_can_be_paid() {
    let mut t = confessor();
    cite!(["119.4", "107.1c"]; assert_eq!(most(&mut t), 7));
}

#[test]
fn r119_4b_zero_life_paid_reveals_nothing() {
    let mut t = confessor();
    let _ = most(&mut t);
    pay(&mut t, 0, true);
    t.resolve();
    cite!(["119.4b"]; assert_eq!(t.g.players[0].life, 7));
    cite!(["107.1c"]; assert_eq!(t.g.players[1].hand.len(), 2));
}

#[test]
fn r107_1c_two_life_paid_reveals_two_and_one_is_exiled() {
    let mut t = confessor();
    let _ = most(&mut t);
    pay(&mut t, 2, true);
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(among[..count].to_vec()))).unwrap(); }
            Boundary::Question(p, Asked::OptionalObjects { among, count, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(among[..count].to_vec()))).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    cite!(["119.4"]; assert_eq!(t.g.players[0].life, 5));
    cite!(["107.1c", "406.3"]; assert_eq!(t.g.players[1].hand.len(), 1));
    cite!(["406.3"]; assert_eq!(t.g.exile.len(), 1));
}
