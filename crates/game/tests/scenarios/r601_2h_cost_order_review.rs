//! Review of the order of a cost's components (448c004, #42). Paying them in another order
//! can end alike in every zone and life total and still differ in what triggered on the way:
//! a creature sacrificed after life is paid can die with another power than one sacrificed
//! before, which an ability that triggered on its dying reads as it last existed (608.2h).
//! The payer is then asked the order (601.2h).
use crate::support::cite;
use game::announcement::CastCost;
use game::state::{Answer, Choice, Decision};
use game::{CardDef, CostComponent, Game, Move, ObjId, Target, Zone};

const DEMON: usize = 0;
const KRESH: usize = 1;
const SHADOW: usize = 2;
const KNIGHT: usize = 3;
const ISLAND: usize = 4;

fn game() -> Game {
    let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
    let real = |name: &str| CardDef::from_face(faces.iter().find(|f| f.name == name).unwrap()).unwrap();
    let defs = vec![real("Demon of Death's Gate"), real("Kresh the Bloodbraided"), real("Death's Shadow"),
        CardDef::new("Black Knight", "{B}", "Creature — Human Knight", "", Some((2, 2))).unwrap(),
        CardDef::new("Island", "", "Basic Land — Island", "", None).unwrap()];
    for d in &defs { game::play::check(d).unwrap_or_else(|e| panic!("{}: {}", d.name(), e.0)); }
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..10 { g.put(p, ISLAND, Zone::Library); } }
    g
}

/// The two components, as written: pay 6 life, then sacrifice three black creatures.
const LIFE: CostComponent = CostComponent::Other(0);
const SACRIFICE: CostComponent = CostComponent::Other(1);

/// Player 0, at 10 life, controls Kresh the Bloodbraided ("Whenever another creature dies, you
/// may put X +1/+1 counters on Kresh, where X is that creature's power."), Death's Shadow (13/13,
/// "gets -X/-X, where X is your life total": 3/3) and two 2/2 black Knights, and casts Demon of
/// Death's Gate for "pay 6 life and sacrifice three black creatures", sacrificing those three,
/// in this order or none said; the order is answered with `asked` if it is asked. Then
/// everything resolves, each "may" taken. Kresh's +1/+1 counters, and whether the order was
/// asked.
fn demon(order: Option<Vec<CostComponent>>, asked: Vec<CostComponent>) -> (u32, bool) {
    let mut g = game();
    g.players[0].life = 10;
    let kresh = g.put(0, KRESH, Zone::Battlefield);
    let sacrificed: Vec<ObjId> = [SHADOW, KNIGHT, KNIGHT].into_iter().map(|c| g.put(0, c, Zone::Battlefield)).collect();
    assert_eq!(g.power(sacrificed[0]), Some(3));
    let card = g.put(0, DEMON, Zone::Hand);
    let cast = Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(vec![sacrificed], Box::new(Move::Cast { card, targets: vec![] }))));
    g.act(0, match order { Some(order) => Move::WithCostOrder(order, Box::new(cast)), None => cast }).unwrap();
    let mut was_asked = false;
    for _ in 0..40 {
        match g.decision.clone() {
            Some(Decision::Choose { player, choice: Choice::CostOrder { orders, .. } }) => {
                was_asked = true;
                assert!(orders.contains(&vec![LIFE, SACRIFICE]) && orders.contains(&vec![SACRIFICE, LIFE]), "{orders:?}");
                g.act(player, Move::Choose(Answer::CostOrder(asked.clone()))).unwrap();
            }
            Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) => g.act(player, Move::Choose(Answer::Objects(cards))).unwrap(),
            Some(Decision::Choose { player, choice: Choice::May { .. } }) => g.act(player, Move::Choose(Answer::Yes)).unwrap(),
            Some(Decision::Order { player, abilities }) => g.act(player, Move::Order((0..abilities.len()).collect())).unwrap(),
            Some(other) => panic!("unexpected {other:?}"),
            None if g.stack.is_empty() => break,
            None => { let p = g.priority; g.act(p, Move::Pass).unwrap(); }
        }
    }
    assert!(g.stack.is_empty() && g.players[0].life == 4);
    (g.counters(Target::Object(kresh)).get("+1/+1").copied().unwrap_or(0), was_asked)
}

// Rules: 601.2h, 608.2h, 603.10a
// Given: as `demon` says.
// When: player 0 says the order: life first, or the sacrifice first.
// Expect: paid first, the life leaves player 0 at 4 and the Shadow dies a 9/9: Kresh gets 9 + 2
// + 2 counters; sacrificed first, the Shadow dies a 3/3: 3 + 2 + 2.
#[test]
fn r608_2h_death_s_shadow_dies_as_big_as_the_life_paid_before_made_it() {
    cite!(["601.2h", "608.2h", "603.10a"]; assert_eq!(demon(Some(vec![LIFE, SACRIFICE]), vec![]), (13, false)));
    cite!(["601.2h", "608.2h", "603.10a"]; assert_eq!(demon(Some(vec![SACRIFICE, LIFE]), vec![]), (7, false)));
}

// Rules: 601.2h
// Given: as `demon` says.
// When: player 0 casts the Demon saying no order.
// Expect: the orders end alike in every zone and life total, and differ only in the power the
// Shadow died with: player 0 is asked, and gets what the order they choose gives.
#[test]
fn r601_2h_an_order_that_changes_only_what_a_trigger_reads_is_asked() {
    cite!(["601.2h"]; assert_eq!(demon(None, vec![SACRIFICE, LIFE]), (7, true)));
    cite!(["601.2h"]; assert_eq!(demon(None, vec![LIFE, SACRIFICE]), (13, true)));
}
