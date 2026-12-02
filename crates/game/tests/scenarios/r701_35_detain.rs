//! Detain (701.35a): "Until your next turn, that permanent can't attack or block and its
//! activated abilities can't be activated." Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::Decision;
use game::{Game, Move, ObjId, Target, Zone};

const SORCERER: usize = 0;
const INJUNCTION: usize = 1;
const LAVINIA: usize = 2;
const WURM: usize = 3;
const BEARS: usize = 4;
const ARRESTER: usize = 5;
const ISLAND: usize = 6;

/// Prodigal Sorcerer ("{T}: This creature deals 1 damage to any target."); Inaction Injunction
/// ("Detain target creature an opponent controls. Draw a card."); Lavinia of the Tenth
/// (Protection from red, "When Lavinia enters, detain each nonland permanent your opponents
/// control with mana value 4 or less."); Craw Wurm; Grizzly Bears; Azorius Arrester ("When
/// this creature enters, detain target creature an opponent controls."); Island.
fn setup() -> Game {
    let defs: Vec<_> = ["Prodigal Sorcerer", "Inaction Injunction", "Lavinia of the Tenth", "Craw Wurm", "Grizzly Bears", "Azorius Arrester", "Island"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..8 { g.put(p, ISLAND, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
fn resolve(g: &mut Game) { for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); } }
fn cast(g: &mut Game, def: usize, cost: &str, targets: &[ObjId]) {
    let card = g.put(0, def, Zone::Hand);
    g.players[0].pool = mana_pool(cost);
    let targets = targets.iter().map(|t| vec![Target::Object(*t)]).collect();
    g.act(0, paid(cost, Move::Cast { card, targets })).unwrap();
    resolve(g);
}
/// Passes, attacking and blocking with nothing, to the next turn's precombat main phase.
fn next_turn(g: &mut Game) {
    let turn = g.turn;
    while g.turn == turn || g.part != ir::Part::PrecombatMain || !g.stack.is_empty() {
        let mv = match g.decision {
            Some(Decision::Attackers { .. }) => Move::Attack(vec![]),
            Some(Decision::Blockers { .. }) => Move::Block(vec![]),
            _ => Move::Pass,
        };
        g.act(g.priority, mv).unwrap();
    }
}
/// May it block player 0's first creature (509.1b)? Player 0 has one.
fn blocks(g: &Game, o: ObjId) -> bool {
    let attacker = g.battlefield.iter().copied().find(|a| g.controller(*a) == 0 && g.obj(*a).card == Some(BEARS)).expect("player 0's Bears");
    !g.cant_block(o, attacker, &[o])
}
/// May player 1's Sorcerer block, and activate its ability at player 0?
fn free(g: &Game, o: ObjId) -> (bool, bool) {
    let mut ping = g.clone();
    ping.priority = 1;
    let activated = ping.act(1, Move::Activate { source: o, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] }).is_ok();
    (blocks(g, o), activated)
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Inaction Injunction", "Lavinia of the Tenth", "Azorius Arrester", "Lyev Skyknight", "Isperia's Skywatch", "Lyev Decree", "Azorius Justiciar"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r701_35a_it_cant_attack_block_or_activate_until_your_next_turn() {
    let mut g = setup();
    g.put(0, BEARS, Zone::Battlefield);
    let sorcerer = g.put(1, SORCERER, Zone::Battlefield);
    cast(&mut g, INJUNCTION, "CU", &[sorcerer]);
    cite!(["701.35a"]; assert!(!blocks(&g, sorcerer)));
    next_turn(&mut g);
    // its controller's turn, since whose beginning it has been theirs
    cite!(["701.35a"]; assert_eq!((g.active, !g.cant_attack(sorcerer, Target::Player(0)), free(&g, sorcerer)), (1, false, (false, false))));
    next_turn(&mut g);
    // the detaining player's next turn has begun: it is over (611.2a)
    cite!(["701.35a", "611.2a"]; assert_eq!((g.active, free(&g, sorcerer)), (0, (true, true))));
}

#[test]
fn r701_35a_detain_each_is_of_the_permanents_there_as_it_resolves() {
    let mut g = setup();
    g.put(0, BEARS, Zone::Battlefield);
    let sorcerer = g.put(1, SORCERER, Zone::Battlefield);
    let wurm = g.put(1, WURM, Zone::Battlefield);
    cast(&mut g, LAVINIA, "CCCWU", &[]);
    resolve(&mut g);
    // mana value 3, and not the Wurm's 6
    cite!(["701.35a"]; assert_eq!((blocks(&g, sorcerer), blocks(&g, wurm)), (false, true)));
    // a creature that enters later is not detained (611.2c)
    let bears = g.put(1, BEARS, Zone::Battlefield);
    cite!(["701.35a", "611.2c"]; assert!(blocks(&g, bears)));
}

#[test]
fn r701_35a_a_triggered_detain() {
    let mut g = setup();
    g.put(0, BEARS, Zone::Battlefield);
    let sorcerer = g.put(1, SORCERER, Zone::Battlefield);
    let card = g.put(0, ARRESTER, Zone::Hand);
    g.players[0].pool = mana_pool("CW");
    g.act(0, paid("CW", Move::Cast { card, targets: vec![] })).unwrap();
    resolve(&mut g);
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(sorcerer)]])).unwrap();
    resolve(&mut g);
    cite!(["701.35a"]; assert!(!blocks(&g, sorcerer)));
    next_turn(&mut g);
    cite!(["701.35a"]; assert_eq!((!g.cant_attack(sorcerer, Target::Player(0)), free(&g, sorcerer)), (false, (false, false))));
}
