//! Devour (702.82): "As this object enters, you may sacrifice any number of creatures. This
//! permanent enters with N +1/+1 counters on it for each creature sacrificed this way.", and
//! devour [quality] of [quality] permanents. Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::{Answer, Choice, Decision};
use game::{Game, Move, ObjId, Zone};

const DRAGON: usize = 0;
const BEARS: usize = 1;
const CAPRICHROME: usize = 2;
const ORNITHOPTER: usize = 3;
const SOL_RING: usize = 4;
const MOUNTAIN: usize = 5;
const BLOOD_ARTIST: usize = 6;
const BROODMOTHER: usize = 7;

/// Predator Dragon (Flying, haste, Devour 2), Grizzly Bears, Caprichrome (Flash, Vigilance,
/// Devour artifact 1), Ornithopter, Sol Ring, Mountain, Blood Artist ("Whenever this
/// creature or another creature dies, target player loses 1 life and you gain 1 life.") and
/// Dragon Broodmother ("At the beginning of each upkeep, create a 1/1 red and green Dragon
/// creature token with flying and devour 2.").
fn setup() -> Game {
    let defs: Vec<_> = ["Predator Dragon", "Grizzly Bears", "Caprichrome", "Ornithopter", "Sol Ring", "Mountain", "Blood Artist", "Dragon Broodmother"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, MOUNTAIN, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}

/// Casts `def` from player 0's hand and passes until it resolves and asks what it devours.
fn cast(g: &mut Game, def: usize, cost: &str) -> ObjId {
    let card = g.put(0, def, Zone::Hand);
    g.players[0].pool = mana_pool(cost);
    g.act(0, paid(cost, Move::Cast { card, targets: vec![] })).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
    card
}
fn offered(g: &Game) -> Option<Vec<ObjId>> {
    match &g.decision {
        Some(Decision::Choose { player: 0, choice: Choice::Select { among, min: 0, max } }) if *max == among.len() => {
            let mut among = among.clone();
            among.sort();
            Some(among)
        }
        _ => None,
    }
}
/// Answers what it devours, then the order of its owner's graveyard if asked.
fn devour(g: &mut Game, objects: Vec<ObjId>) {
    g.act(0, Move::Choose(Answer::Objects(objects))).unwrap();
    while let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = &g.decision {
        let (player, cards) = (*player, cards.clone());
        g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}
fn dragon(g: &Game) -> ObjId { g.battlefield.iter().copied().find(|o| g.obj(*o).card == Some(DRAGON)).expect("the Dragon entered") }
fn plus(g: &Game, o: ObjId) -> u32 { g.counters(o).get("+1/+1").copied().unwrap_or(0) }

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Predator Dragon", "Caprichrome", "Gorger Wurm", "Mycoloth", "Thunder-Thrash Elder", "Feasting Hobbit", "Famished Worldsire"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_82a_it_enters_with_n_counters_for_each_creature_sacrificed() {
    let mut g = setup();
    let bears = [g.put(0, BEARS, Zone::Battlefield), g.put(0, BEARS, Zone::Battlefield)];
    let theirs = g.put(1, BEARS, Zone::Battlefield);
    g.put(0, SOL_RING, Zone::Battlefield);
    cast(&mut g, DRAGON, "CCCRRR");
    // its controller's creatures only: a sacrifice is of what they control (701.21a)
    cite!(["702.82a", "701.21a"]; assert_eq!(offered(&g), Some(bears.to_vec())));
    devour(&mut g, bears.to_vec());
    let dragon = dragon(&g);
    cite!(["702.82a"]; assert_eq!((plus(&g, dragon), g.power(dragon)), (4, Some(8))));
    cite!(["702.82a"]; assert!(bears.iter().all(|b| !g.battlefield.contains(b)) && g.players[0].graveyard.len() == 2));
    cite!(["702.82a"]; assert!(g.battlefield.contains(&theirs)));
}

#[test]
fn r702_82a_it_may_sacrifice_none() {
    let mut g = setup();
    let bears = g.put(0, BEARS, Zone::Battlefield);
    cast(&mut g, DRAGON, "CCCRRR");
    devour(&mut g, vec![]);
    let dragon = dragon(&g);
    cite!(["702.82a"]; assert_eq!((plus(&g, dragon), g.battlefield.contains(&bears)), (0, true)));
}

#[test]
fn r702_82a_with_nothing_to_sacrifice_nothing_is_asked() {
    let mut g = setup();
    cast(&mut g, DRAGON, "CCCRRR");
    cite!(["702.82a"]; assert_eq!(g.decision, None));
    cite!(["702.82a"]; assert_eq!(plus(&g, dragon(&g)), 0));
}

#[test]
fn r702_82a_another_players_creature_is_not_devoured() {
    let mut g = setup();
    let mine = g.put(0, BEARS, Zone::Battlefield);
    let theirs = g.put(1, BEARS, Zone::Battlefield);
    cast(&mut g, DRAGON, "CCCRRR");
    cite!(["702.82a", "701.21a"]; refused("a chosen object is not among the offered objects (608.2d): choose between 0 and 1 distinct matching objects"):
        g.clone().act(0, Move::Choose(Answer::Objects(vec![theirs]))));
    devour(&mut g, vec![mine]);
    cite!(["702.82a"]; assert_eq!(plus(&g, dragon(&g)), 2));
}

#[test]
fn r702_82c_devour_artifact_sacrifices_artifacts() {
    let mut g = setup();
    let ornithopter = g.put(0, ORNITHOPTER, Zone::Battlefield);
    let ring = g.put(0, SOL_RING, Zone::Battlefield);
    g.put(0, BEARS, Zone::Battlefield);
    cast(&mut g, CAPRICHROME, "CCCW");
    let mut artifacts = vec![ornithopter, ring];
    artifacts.sort();
    cite!(["702.82c"]; assert_eq!(offered(&g), Some(artifacts.clone())));
    devour(&mut g, artifacts);
    let goat = g.battlefield.iter().copied().find(|o| g.obj(*o).card == Some(CAPRICHROME)).unwrap();
    cite!(["702.82c"]; assert_eq!((plus(&g, goat), g.power(goat)), (2, Some(4))));
}

#[test]
fn r702_82a_the_devoured_creatures_die() {
    let mut g = setup();
    g.put(0, BLOOD_ARTIST, Zone::Battlefield);
    let bears = g.put(0, BEARS, Zone::Battlefield);
    cast(&mut g, DRAGON, "CCCRRR");
    devour(&mut g, vec![bears]);
    // Blood Artist sees the Bears die (700.4): its ability triggers
    cite!(["702.82a", "700.4"]; assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. })), "{:?}", g.decision));
}

#[test]
fn r702_82a_a_token_with_devour_devours_as_it_enters() {
    let mut g = setup();
    let broodmother = g.put(0, BROODMOTHER, Zone::Battlefield);
    let bears = g.put(0, BEARS, Zone::Battlefield);
    // to the next upkeep, the opponent's: the Broodmother's token is its controller's
    while offered(&g).is_none() {
        let mv = if matches!(g.decision, Some(Decision::Attackers { .. })) { Move::Attack(vec![]) } else { Move::Pass };
        g.act(g.priority, mv).unwrap();
    }
    // any creature its controller controls, the Broodmother too
    cite!(["702.82a", "111.1"]; assert_eq!(offered(&g), Some(vec![broodmother, bears])));
    devour(&mut g, vec![bears]);
    let token = g.battlefield.iter().copied().find(|o| g.obj(*o).card.is_none()).expect("the Dragon token");
    cite!(["702.82a"]; assert_eq!((plus(&g, token), g.power(token), g.battlefield.contains(&bears)), (2, Some(3), false)));
}
