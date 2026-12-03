//! More of "Pay X {E}" (1f818cb), past r107_3a_pay_x_energy, on the cards' rulings:
//! - Chthonian Nightmare gives three energy on entering, and can't be activated without a
//!   target only to return itself to hand;
//! - its ability and HELIOS One's are activated only as a sorcery;
//! - X may be 0: a mana value 0 card or permanent;
//! - HELIOS One destroys only a nonland permanent;
//! - Sphinx of the Revelation's energy comes from life gained by lifelink, stays past the
//!   turn, and pays X.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chthonian Nightmare", "HELIOS One", "Sphinx of the Revelation", "Grizzly Bears", "Ornithopter", "Shock", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn energy(t: &T, p: usize) -> u32 { t.g.counters(Target::Player(p)).get("energy").copied().unwrap_or(0) }

/// Answer the order of the cost's components, if asked (601.2h).
fn order_costs(t: &mut T) {
    if let Some(Decision::Choose { player: 0, choice: Choice::CostOrder { orders, .. } }) = t.g.decision.clone() {
        t.answer(0, Answer::CostOrder(orders[0].clone())).unwrap();
    }
}

fn nightmare(x: u32, source: ObjId, targets: Vec<Target>, sacrificed: ObjId) -> Move {
    Move::WithX(x, Box::new(Move::Activate { source, ability: 1, targets: vec![targets], paying: vec![vec![sacrificed]] }))
}

fn helios(x: u32, source: ObjId, target: ObjId) -> Move {
    paid("CCC", Move::WithX(x, Box::new(Move::Activate { source, ability: 2, targets: vec![vec![Target::Object(target)]], paying: vec![] })))
}

// Rules: 107.14, 601.2c
// Given: player 0 holds Chthonian Nightmare ("When this enchantment enters, you get {E}{E}{E}.
// / Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return
// target creature card with mana value X from your graveyard to the battlefield.") and
// controls Grizzly Bears; their graveyard is empty.
// When: player 0 casts the Nightmare, then activates it with X = 0 and no target.
// Expect: three energy; the activation is refused: it must have a target (its ruling).
#[test]
fn r601_2c_chthonian_nightmare_needs_a_target() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Chthonian Nightmare"]).battlefield(0, &["Grizzly Bears"]).build();
    let bears = t.find_in(0, Zone::Battlefield, "Grizzly Bears");
    t.mana(0, "{1}{B}").cast(0, "Chthonian Nightmare", vec![], mana_pool("{1}{B}")).unwrap();
    t.resolve();
    cite!(["107.14"]; assert_eq!(energy(&t, 0), 3));
    let it = t.find_in(0, Zone::Battlefield, "Chthonian Nightmare");
    cite!(["601.2c"]; refused("there is no legal target for it"): t.g.clone().act(0, nightmare(0, it, vec![], bears)));
}

// Rules: 602.5d, 307.1
// Given: player 0 has three energy and controls Chthonian Nightmare, Grizzly Bears and HELIOS
// One, with Ornithopter (mana value 0) in their graveyard; player 1 controls a second
// Ornithopter.
// When: player 0 casts Shock at player 1 and, holding priority, activates each.
// Expect: both are refused: they are activated only as a sorcery, with an empty stack.
#[test]
fn r602_5d_x_energy_abilities_only_as_a_sorcery() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Shock"]).battlefield(0, &["Chthonian Nightmare", "Grizzly Bears", "HELIOS One"])
        .graveyard(0, &["Ornithopter"]).battlefield(1, &["Ornithopter"]).build();
    t.g.put_counters(Target::Player(0), "energy", 3);
    let (it, bears, helios_one) = (t.find_in(0, Zone::Battlefield, "Chthonian Nightmare"), t.find_in(0, Zone::Battlefield, "Grizzly Bears"), t.find_in(0, Zone::Battlefield, "HELIOS One"));
    let (thopter_card, thopter) = (t.find_in(0, Zone::Graveyard, "Ornithopter"), t.find_in(1, Zone::Battlefield, "Ornithopter"));
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(1)], mana_pool("R")).unwrap();
    assert_eq!(t.g.stack.len(), 1);
    cite!(["602.5d", "307.1"]; refused("that ability is activated only as a sorcery"): t.g.clone().act(0, nightmare(0, it, vec![Target::Object(thopter_card)], bears)));
    t.mana(0, "{3}");
    cite!(["602.5d", "307.1"]; refused("that ability is activated only as a sorcery"): t.g.clone().act(0, helios(0, helios_one, thopter)));
}

// Rules: 107.3a, 202.3, 107.14
// Given: player 0, with no energy, controls Chthonian Nightmare and Grizzly Bears, with
// Ornithopter ({0}) in their graveyard.
// When: player 0 activates the Nightmare with X = 0 at Ornithopter, sacrificing the Bears.
// Expect: nothing is paid in energy; Ornithopter returns and the Nightmare goes to hand.
#[test]
fn r107_3a_x_may_be_zero_for_a_mana_value_0_card() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chthonian Nightmare", "Grizzly Bears"]).graveyard(0, &["Ornithopter"]).build();
    let (it, bears, thopter) = (t.find_in(0, Zone::Battlefield, "Chthonian Nightmare"), t.find_in(0, Zone::Battlefield, "Grizzly Bears"), t.find_in(0, Zone::Graveyard, "Ornithopter"));
    t.g.act(0, nightmare(0, it, vec![Target::Object(thopter)], bears)).unwrap();
    order_costs(&mut t);
    t.resolve();
    cite!(["107.3a", "202.3"]; assert!(t.g.battlefield.iter().any(|o| t.g.obj(*o).chars.name == "Ornithopter")));
    cite!(["107.14"]; assert_eq!((energy(&t, 0), t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Chthonian Nightmare")), (0, true)));
}

// Rules: 107.3a, 202.3, 115.1
// Given: player 0, with no energy, controls HELIOS One ("{3}, {T}, Pay X {E}, Sacrifice this
// land: Destroy target nonland permanent with mana value X."); player 1 controls Ornithopter
// and a Forest (both mana value 0).
// When: player 0 activates it with X = 0 at the Forest, then at Ornithopter.
// Expect: the Forest isn't a legal target; Ornithopter is destroyed and HELIOS One sacrificed.
#[test]
fn r115_1_helios_one_destroys_only_a_nonland_permanent() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["HELIOS One"]).battlefield(1, &["Ornithopter", "Forest"]).build();
    let helios_one = t.find_in(0, Zone::Battlefield, "HELIOS One");
    let (thopter, forest) = (t.find_in(1, Zone::Battlefield, "Ornithopter"), t.find_in(1, Zone::Battlefield, "Forest"));
    t.mana(0, "{3}");
    cite!(["115.1"]; refused("an illegal target, Forest: it is a land"): t.g.clone().act(0, helios(0, helios_one, forest)));
    t.g.act(0, helios(0, helios_one, thopter)).unwrap();
    order_costs(&mut t);
    t.resolve();
    cite!(["107.3a", "202.3"]; assert_eq!((t.g.battlefield.contains(&thopter), t.g.battlefield.contains(&forest), t.g.battlefield.contains(&helios_one)), (false, true, false)));
}

// Rules: 122.1, 510.2, 702.15b
// Given: player 0 controls Sphinx of the Revelation (4/5 flying, lifelink; "Whenever you gain
// life, you get that many {E}. / {W}{U}{U}, {T}, Pay X {E}: Draw X cards.").
// When: the Sphinx attacks player 1, unblocked; the turn ends; on player 0's next turn they
// activate it with X = 4.
// Expect: player 0 gains 4 life and gets four energy, which stay past the turn (its ruling);
// then the four are paid and player 0 draws four.
#[test]
fn r122_1_sphinx_of_the_revelation_energy_stays_and_pays() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Sphinx of the Revelation"]).build();
    let sphinx = t.find_in(0, Zone::Battlefield, "Sphinx of the Revelation");
    for _ in 0..100 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => { t.g.act(0, Move::Attack(vec![(sphinx, Target::Player(1))])).unwrap(); }
            Some((1, Asked::Blockers { .. })) => { t.g.act(1, Move::Block(vec![])).unwrap(); }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["702.15b", "510.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life, energy(&t, 0)), (24, 16, 4)));
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["122.1"]; assert_eq!(energy(&t, 0), 4));
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{W}{U}{U}");
    t.g.act(0, paid("WUU", Move::WithX(4, Box::new(Move::Activate { source: sphinx, ability: 2, targets: vec![], paying: vec![] })))).unwrap();
    order_costs(&mut t);
    t.resolve();
    cite!(["107.3a"]; assert_eq!((energy(&t, 0), t.g.players[0].hand.len()), (0, hand + 4)));
}
