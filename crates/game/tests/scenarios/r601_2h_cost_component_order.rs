//! CR 601.2h: the payer pays the components of the total cost in any order, those that
//! involve random elements or move cards from a library to a public zone last; mana
//! abilities are activated before costs are paid (601.2g). What triggers as a component is
//! paid waits until the spell is cast (603.2, 603.3): no player gets priority and nothing
//! resolves between components. Where the order changes nothing, nobody is asked.
use crate::support::{cite, mana_pool, paid, refused};
use game::announcement::{CastCost, CastRoute};
use game::state::{Answer, Choice, Decision};
use game::{CardDef, CostComponent, Game, Move, ObjId, Target, Zone};

const JAB: usize = 0;
const PEACE: usize = 1;
const LEYLINE: usize = 2;
const VILIS: usize = 3;
const DEMON: usize = 4;
const KNIGHT: usize = 5;
const ISLAND: usize = 6;
const MOURNER: usize = 7;

fn game() -> Game {
    let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
    let real = |name: &str| CardDef::from_face(faces.iter().find(|f| f.name == name).unwrap()).unwrap();
    let defs = vec![
        real("Flame Jab"),
        real("Rest in Peace"),
        // with Rest in Peace, two replacements apply to a card A discards: A chooses (616.1)
        real("Leyline of the Void"),
        real("Vilis, Broker of Blood"),
        real("Demon of Death's Gate"),
        CardDef::new("Black Knight", "{B}", "Creature — Human Knight", "", Some((2, 2))).unwrap(),
        CardDef::new("Island", "", "Basic Land — Island", "", None).unwrap(),
        CardDef::new("Mourner", "{B}", "Enchantment", "Whenever one or more other creatures you control die, you gain 1 life.", None).unwrap(),
    ];
    for d in &defs { game::play::check(d).unwrap_or_else(|e| panic!("{}: {}", d.name(), e.0)); }
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..10 { g.put(p, ISLAND, Zone::Library); } }
    g
}

fn ordered(order: Option<Vec<CostComponent>>, mv: Move) -> Move {
    match order { Some(order) => Move::WithCostOrder(order, Box::new(mv)), None => mv }
}

/// Flame Jab cast with retrace (702.81a) from A's graveyard for A's {R}, discarding an
/// Island, with Rest in Peace and B's Leyline of the Void: the discard asks A which
/// replacement applies (616.1). A's pool at that question, and the game once Rest in Peace
/// is chosen.
fn retrace(order: Option<Vec<CostComponent>>) -> (u32, Game) {
    let mut g = game();
    g.put(0, PEACE, Zone::Battlefield);
    g.put(1, LEYLINE, Zone::Battlefield);
    let jab = g.put(0, JAB, Zone::Graveyard);
    let land = g.put(0, ISLAND, Zone::Hand);
    g.players[0].pool = mana_pool("R");
    let cast = Move::CastVia(CastRoute::Retrace, Box::new(Move::WithCosts(vec![vec![land]],
        Box::new(Move::Cast { card: jab, targets: vec![vec![Target::Player(1)]] }))));
    g.act(0, paid("R", ordered(order, cast))).unwrap();
    let Some(Decision::Choose { player: 0, choice: Choice::Replacement { among, .. } }) = g.decision.clone() else {
        panic!("expected the discard's replacement question, got {:?}", g.decision);
    };
    let pool = g.players[0].pool.total();
    // Rest in Peace's replacement, not the card's own
    let peace = among.into_iter().find(|r| g.obj(r.source).card == Some(PEACE)).expect("Rest in Peace applies");
    g.act(0, Move::Choose(Answer::Replacement(peace))).unwrap();
    (pool, g)
}

#[test]
fn r601_2h_retrace_mana_paid_first_is_spent_at_the_discard() {
    let (pool, g) = retrace(Some(vec![CostComponent::Mana, CostComponent::Other(0)]));
    cite!(["601.2h"]; assert_eq!(pool, 0, "the {{R}} is paid before the land is discarded"));
    cite!(["601.2h", "702.81a"]; assert_eq!(g.stack.len(), 1));
    assert_eq!(g.players[0].pool.total(), 0);
}

#[test]
fn r601_2h_retrace_discard_paid_first_leaves_the_mana_in_the_pool_at_the_discard() {
    let (pool, g) = retrace(Some(vec![CostComponent::Other(0), CostComponent::Mana]));
    cite!(["601.2h"]; assert_eq!(pool, 1, "the land is discarded while the {{R}} is still in the pool"));
    cite!(["601.2h", "702.81a"]; assert_eq!(g.stack.len(), 1));
    assert_eq!(g.players[0].pool.total(), 0);
}

#[test]
fn r601_2h_both_retrace_orders_end_alike_and_none_said_pays_the_mana_first_unasked() {
    let (_, first) = retrace(Some(vec![CostComponent::Mana, CostComponent::Other(0)]));
    let (_, last) = retrace(Some(vec![CostComponent::Other(0), CostComponent::Mana]));
    let (pool, unsaid) = retrace(None);
    // spending mana changes nothing another component sees: no order is asked
    cite!(["601.2h"]; assert_eq!(pool, 0));
    for g in [&last, &unsaid] {
        cite!(["601.2h"]; assert_eq!(g.players[0].pool, first.players[0].pool));
        assert_eq!(g.players[0].hand.len(), first.players[0].hand.len());
        assert_eq!(g.exile.iter().map(|o| g.obj(*o).card).collect::<Vec<_>>(), first.exile.iter().map(|o| first.obj(*o).card).collect::<Vec<_>>());
        assert_eq!(g.stack.iter().map(|o| g.obj(*o).card).collect::<Vec<_>>(), vec![Some(JAB)]);
    }
}

#[test]
fn r601_2h_an_order_naming_a_component_twice_or_missing_one_is_refused_unchanged() {
    for order in [vec![CostComponent::Mana], vec![CostComponent::Mana, CostComponent::Mana],
        vec![CostComponent::Mana, CostComponent::Other(0), CostComponent::Other(1)]] {
        let mut g = game();
        let jab = g.put(0, JAB, Zone::Graveyard);
        let land = g.put(0, ISLAND, Zone::Hand);
        g.players[0].pool = mana_pool("R");
        let before = format!("{g:?}");
        let cast = Move::CastVia(CastRoute::Retrace, Box::new(Move::WithCosts(vec![vec![land]],
            Box::new(Move::Cast { card: jab, targets: vec![vec![Target::Player(1)]] }))));
        cite!(["601.2h"]; refused("order each component of the cost once"): g.act(0, paid("R", ordered(Some(order), cast))));
        assert_eq!(format!("{g:?}"), before);
    }
}

#[test]
fn r601_2h_an_order_is_said_only_with_a_cast_or_an_activation() {
    let mut g = game();
    refused(g.act(0, Move::WithCostOrder(vec![CostComponent::Mana], Box::new(Move::Pass))), "a cost's order is said with a cast or an activation");
}

/// A, at 20 life, controls Vilis and two other black creatures and casts Demon of Death's
/// Gate for its alternative cost: pay 6 life and sacrifice those three (118.9).
fn demon() -> (Game, ObjId, [ObjId; 3]) {
    let mut g = game();
    let vilis = g.put(0, VILIS, Zone::Battlefield);
    let a = g.put(0, KNIGHT, Zone::Battlefield);
    let b = g.put(0, KNIGHT, Zone::Battlefield);
    let card = g.put(0, DEMON, Zone::Hand);
    (g, card, [vilis, a, b])
}
fn cast_demon(card: ObjId, sacrificed: [ObjId; 3], order: Option<Vec<CostComponent>>) -> Move {
    ordered(order, Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(vec![sacrificed.to_vec()],
        Box::new(Move::Cast { card, targets: vec![] })))))
}
/// The three sacrificed creatures go to A's graveyard together, in the order A chooses
/// (404.3): answered here as given.
fn order_graveyard(g: &mut Game) {
    if let Some(Decision::Choose { player: 0, choice: Choice::OrderCards { cards, .. } }) = g.decision.clone() {
        g.act(0, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}
/// The two components, as written: pay 6 life, then sacrifice three black creatures.
const LIFE: CostComponent = CostComponent::Other(0);
const SACRIFICE: CostComponent = CostComponent::Other(1);

#[test]
fn r601_2h_vilis_paying_life_first_triggers_once_and_draws_six() {
    let (mut g, card, sacrificed) = demon();
    g.act(0, cast_demon(card, sacrificed, Some(vec![LIFE, SACRIFICE]))).unwrap();
    order_graveyard(&mut g);
    // the trigger waits for the cast, and goes on the stack above the Demon (603.3)
    cite!(["601.2h", "119.4", "603.3"]; assert_eq!(g.stack.len(), 2));
    cite!(["601.2h"]; assert_eq!(g.players[0].life, 14));
    for o in sacrificed { cite!(["601.2h"]; assert_eq!(g.obj(o).zone, Zone::Gone)); }
    let hand = g.players[0].hand.len();
    g.act(0, Move::Pass).unwrap();
    g.act(1, Move::Pass).unwrap();
    cite!(["603.2", "119.4"]; assert_eq!(g.players[0].hand.len(), hand + 6, "Vilis draws as many as the life paid"));
    assert_eq!(g.players[0].life, 14);
}

#[test]
fn r601_2h_vilis_sacrificed_first_does_not_see_the_life_paid() {
    let (mut g, card, sacrificed) = demon();
    g.act(0, cast_demon(card, sacrificed, Some(vec![SACRIFICE, LIFE]))).unwrap();
    order_graveyard(&mut g);
    cite!(["601.2h", "603.2"]; assert_eq!(g.stack.len(), 1, "only the Demon"));
    cite!(["601.2h"]; assert_eq!(g.players[0].life, 14));
    assert_eq!(g.players[0].graveyard.len(), 3);
}

#[test]
fn r601_2h_where_the_order_matters_its_payer_is_asked_among_the_legal_orders() {
    let (mut g, card, sacrificed) = demon();
    g.act(0, cast_demon(card, sacrificed, None)).unwrap();
    let Some(Decision::Choose { player: 0, choice: Choice::CostOrder { orders, .. } }) = g.decision.clone() else {
        panic!("expected the order question, got {:?}", g.decision);
    };
    cite!(["601.2h"]; assert_eq!(orders.len(), 2));
    assert!(orders.contains(&vec![LIFE, SACRIFICE]) && orders.contains(&vec![SACRIFICE, LIFE]));
    // nothing is paid yet
    assert_eq!(g.players[0].life, 20);
    let mut other = g.clone();
    cite!(["601.2h"]; refused("pay the components of the cost in one of the orders offered"):
        other.act(0, Move::Choose(Answer::CostOrder(vec![LIFE]))));
    g.act(0, Move::Choose(Answer::CostOrder(vec![LIFE, SACRIFICE]))).unwrap();
    order_graveyard(&mut g);
    cite!(["601.2h", "603.3"]; assert_eq!(g.stack.len(), 2));
    assert_eq!(g.players[0].life, 14);
}

#[test]
fn r601_2h_three_creatures_sacrificed_die_together_and_without_vilis_the_order_is_not_asked() {
    let mut g = game();
    g.put(0, MOURNER, Zone::Battlefield);
    let a = g.put(0, KNIGHT, Zone::Battlefield);
    let b = g.put(0, KNIGHT, Zone::Battlefield);
    let c = g.put(0, KNIGHT, Zone::Battlefield);
    let card = g.put(0, DEMON, Zone::Hand);
    g.act(0, cast_demon(card, [a, b, c], None)).unwrap();
    // either order triggers Mourner once: the order is not asked, only how the three are
    // ordered in the graveyard
    cite!(["601.2h"]; assert!(matches!(g.decision, Some(Decision::Choose { choice: Choice::OrderCards { .. }, .. })), "{:?}", g.decision));
    order_graveyard(&mut g);
    assert_eq!(g.decision, None);
    assert_eq!(g.players[0].life, 14);
    // one sacrifice of three, one event: Mourner triggers once (603.2c, 701.21a)
    cite!(["601.2h", "603.2c"]; assert_eq!(g.stack.len(), 2, "the Demon and one Mourner trigger"));
}

