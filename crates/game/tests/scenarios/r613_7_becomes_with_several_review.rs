//! Review of "becomes with several things after 'with'" (8bb9d0a) past the r613_7 check, with
//! Figure of Destiny's and Soulstone Sanctuary's rulings: a later step back overwrites the
//! power, toughness and types but not the abilities; a step taken when it isn't the type does
//! nothing; a pump before the becoming still applies (613.4c); no duration, so it is still a
//! creature next turn; and a land that becomes a creature the turn it came under its
//! controller's control can't tap for mana (302.6). Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{Game, Move, ObjId, Target, Zone};
use ir::{Ability, CardType, Part};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Figure of Destiny", "Soulstone Sanctuary", "Giant Growth"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const FIGURE: usize = 0;
const SANCTUARY: usize = 1;
const GROWTH: usize = 2;

fn setup() -> Game {
    let mut g = Game::new(vec![oracle("Figure of Destiny"), oracle("Soulstone Sanctuary"), oracle("Giant Growth")], 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, GROWTH, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn activated(g: &Game, o: ObjId, n: usize) -> usize {
    g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).nth(n).unwrap().0
}
fn activate(g: &mut Game, o: ObjId, n: usize, units: &str) {
    let ability = activated(g, o, n);
    g.players[0].pool = mana_pool(units);
    g.act(0, paid(units, Move::Activate { source: o, ability, targets: vec![], paying: vec![] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}
fn pt(g: &Game, o: ObjId) -> (Option<i32>, Option<i32>) { (g.power(o), g.toughness(o)) }
fn subtypes(g: &Game, o: ObjId) -> Vec<String> { g.seen(o, None).subtypes.iter().map(|s| s.name().to_string()).collect() }

// Rules: 613.4b, 613.1f, 613.7
// Given: player 0 controls Figure of Destiny, an 8/8 Kithkin Spirit Warrior Avatar with flying and
// first strike.
// When: player 0 activates its first ability again.
// Expect: the ruling: a 2/2 Kithkin Spirit that still has flying and first strike.
#[test]
fn r613_7_figure_of_destiny_steps_back_but_keeps_its_abilities() {
    let mut g = setup();
    let figure = g.put(0, FIGURE, Zone::Battlefield);
    activate(&mut g, figure, 0, "R");
    activate(&mut g, figure, 1, "RRR");
    activate(&mut g, figure, 2, "RRRRRR");
    activate(&mut g, figure, 0, "W");
    cite!(["613.4b", "613.7"]; assert_eq!(pt(&g, figure), (Some(2), Some(2))));
    cite!(["613.1f"]; assert!(g.has(figure, "Flying") && g.has(figure, "First strike")));
    let names = subtypes(&g, figure);
    cite!(["613.1d", "613.7"]; assert!(names.contains(&"Spirit".to_string()) && !names.contains(&"Warrior".to_string()) && !names.contains(&"Avatar".to_string()), "{names:?}"));
}

// Rules: 608.2c, 613.4b
// Given: Figure of Destiny, a 1/1 Kithkin.
// When: player 0 activates its second ability (a Spirit only); then makes it a 2/2 Spirit and
// activates its third (a Warrior only).
// Expect: each checks its type as it resolves and does nothing: 1/1, then 2/2 without flying.
#[test]
fn r608_2c_a_step_when_it_isnt_the_type_does_nothing() {
    let mut g = setup();
    let figure = g.put(0, FIGURE, Zone::Battlefield);
    activate(&mut g, figure, 1, "RRR");
    cite!(["608.2c"]; assert_eq!(pt(&g, figure), (Some(1), Some(1))));
    activate(&mut g, figure, 0, "R");
    activate(&mut g, figure, 2, "RRRRRR");
    cite!(["608.2c"]; assert_eq!(pt(&g, figure), (Some(2), Some(2))));
    cite!(["608.2c"]; assert!(!g.has(figure, "Flying")));
}

// Rules: 613.4c, 613.4b
// Given: Figure of Destiny, a 4/4 Kithkin Spirit Warrior; player 0 holds Giant Growth.
// When: player 0 gives it +3/+3, then makes it an 8/8.
// Expect: the becoming sets its base, the pump modifies it after (ruling): 11/11.
#[test]
fn r613_4c_a_pump_before_the_becoming_still_applies() {
    let mut g = setup();
    let figure = g.put(0, FIGURE, Zone::Battlefield);
    activate(&mut g, figure, 0, "R");
    activate(&mut g, figure, 1, "RRR");
    let growth = g.put(0, GROWTH, Zone::Hand);
    g.players[0].pool = mana_pool("G");
    g.act(0, paid("G", Move::Cast { card: growth, targets: vec![vec![Target::Object(figure)]] })).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    assert_eq!(pt(&g, figure), (Some(7), Some(7)));
    activate(&mut g, figure, 2, "RRRRRR");
    cite!(["613.4c", "613.4b"]; assert_eq!(pt(&g, figure), (Some(11), Some(11))));
}

// Rules: 611.2a, 302.6, 205.1b
// Given: player 0 controls Soulstone Sanctuary from the start of the turn, and plays a second one
// this turn.
// When: player 0 animates both, then passes to player 0's next turn.
// Expect: the new one, a creature now, can't tap for mana this turn (ruling, 302.6); the first can.
// The ability has no duration: both are still 3/3 creatures next turn.
#[test]
fn r611_2a_soulstone_sanctuary_stays_a_creature_and_a_new_one_cant_tap() {
    let mut g = Game::new(vec![oracle("Figure of Destiny"), oracle("Soulstone Sanctuary"), oracle("Giant Growth")], 2, 20);
    for p in 0..2 { for _ in 0..8 { g.put(p, GROWTH, Zone::Library); } }
    let old = g.put(0, SANCTUARY, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, SANCTUARY, Zone::Hand);
    g.act(0, Move::PlayLand(card)).unwrap();
    let new = g.battlefield.iter().copied().find(|o| *o != old).expect("the land played");
    activate(&mut g, old, 1, "CCCC");
    activate(&mut g, new, 1, "CCCC");
    let mana = |g: &Game, o: ObjId| g.clone().act(0, Move::Activate { source: o, ability: activated(g, o, 0), targets: vec![], paying: vec![] });
    cite!(["302.6"]; refused("has not been under your control since your turn began"): mana(&g, new));
    cite!(["302.6"]; ok: mana(&g, old));
    let turn = g.turn;
    while g.turn < turn + 2 || g.part != Part::PrecombatMain {
        let mv = match g.decision {
            Some(game::state::Decision::Attackers { .. }) => Move::Attack(vec![]),
            Some(game::state::Decision::Blockers { .. }) => Move::Block(vec![]),
            _ => Move::Pass,
        };
        g.act(g.decision_maker(g.priority), mv).unwrap();
    }
    cite!(["611.2a", "205.1b"]; assert!(g.is_a(old, CardType::Creature) && g.is_a(new, CardType::Creature) && pt(&g, new) == (Some(3), Some(3))));
}
