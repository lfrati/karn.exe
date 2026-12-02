//! "Tap or untap": whether the permanent is tapped or untapped (701.26) is chosen as the
//! instruction is followed (608.2d), and "you may" chooses neither. Every card is read from its
//! Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::{ActionOptionBody, Answer, Choice, Decision};
use game::{Game, Move, ObjId, Target, Zone};

const BEARS: usize = 0;
const TWIDDLE: usize = 1;
const TOILS: usize = 2;
const PESTERMITE: usize = 3;
const ISLAND: usize = 4;

/// Grizzly Bears; Twiddle ("You may tap or untap target artifact, creature, or land."); Toils
/// of Night and Day ("You may tap or untap target permanent, then you may tap or untap another
/// target permanent."); Pestermite (Flash, flying, "When this creature enters, you may tap or
/// untap target permanent."); Island.
fn setup() -> Game {
    let defs: Vec<_> = ["Grizzly Bears", "Twiddle", "Toils of Night and Day", "Pestermite", "Island"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, ISLAND, Zone::Library); } }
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
/// The tap and untap offered, of these permanents.
fn offered(g: &Game) -> Vec<ActionOptionBody> {
    match &g.decision {
        Some(Decision::Choose { player: 0, choice: Choice::Alternative { among, optional: true } }) => {
            among.iter().enumerate().map(|(i, option)| { assert_eq!(option.index, i); option.body.clone() }).collect()
        }
        other => panic!("a choice to tap or untap, not {other:?}"),
    }
}
fn both(on: ObjId) -> Vec<ActionOptionBody> {
    [ir::Verb::Tap, ir::Verb::Untap].into_iter().map(|verb| ActionOptionBody::Objects { verb, among: vec![on], count: 1 }).collect()
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Twiddle", "Toils of Night and Day", "Pestermite", "Fatestitcher", "Bounding Krasis", "Teardrop Kami", "Sword of the Paruns"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r608_2d_tap_or_untap_is_chosen_as_it_resolves() {
    let mut g = setup();
    let bears = g.put(1, BEARS, Zone::Battlefield);
    let tapped = g.clone();
    cast(&mut g, TWIDDLE, "U", &[bears]);
    cite!(["608.2d", "701.26a"]; assert_eq!(offered(&g), both(bears)));
    cite!(["608.2d"]; refused("choose one of the offered actions, or decline if optional (608.2d)"):
        g.clone().act(0, Move::Choose(Answer::Alternative(2))));
    g.act(0, Move::Choose(Answer::Alternative(0))).unwrap();
    cite!(["701.26a"]; assert!(g.obj(bears).tapped));
    // the other way: a tapped creature untapped
    let mut g = tapped;
    g.tap(bears);
    cast(&mut g, TWIDDLE, "U", &[bears]);
    g.act(0, Move::Choose(Answer::Alternative(1))).unwrap();
    cite!(["701.26b"]; assert!(!g.obj(bears).tapped));
}

#[test]
fn r608_2d_you_may_chooses_neither() {
    let mut g = setup();
    let bears = g.put(1, BEARS, Zone::Battlefield);
    g.tap(bears);
    cast(&mut g, TWIDDLE, "U", &[bears]);
    g.act(0, Move::Choose(Answer::No)).unwrap();
    cite!(["608.2d"]; assert!(g.obj(bears).tapped && g.decision.is_none() && g.stack.is_empty()));
}

#[test]
fn r608_2d_each_target_is_tapped_or_untapped_by_its_own_choice() {
    let mut g = setup();
    let (mine, theirs) = (g.put(0, BEARS, Zone::Battlefield), g.put(1, BEARS, Zone::Battlefield));
    g.tap(mine);
    cast(&mut g, TOILS, "CCU", &[mine, theirs]);
    cite!(["608.2d"]; assert_eq!(offered(&g), both(mine)));
    g.act(0, Move::Choose(Answer::Alternative(1))).unwrap();
    cite!(["608.2d"]; assert_eq!(offered(&g), both(theirs)));
    g.act(0, Move::Choose(Answer::Alternative(0))).unwrap();
    cite!(["701.26a", "701.26b"]; assert_eq!((g.obj(mine).tapped, g.obj(theirs).tapped), (false, true)));
}

#[test]
fn r603_3_a_triggered_tap_or_untap() {
    let mut g = setup();
    let bears = g.put(1, BEARS, Zone::Battlefield);
    let card = g.put(0, PESTERMITE, Zone::Hand);
    g.players[0].pool = mana_pool("CCU");
    g.act(0, paid("CCU", Move::Cast { card, targets: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["603.3d"]; assert!(matches!(g.decision, Some(Decision::Targets { player: 0, .. })), "{:?}", g.decision));
    g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    resolve(&mut g);
    cite!(["608.2d"]; assert_eq!(offered(&g), both(bears)));
    g.act(0, Move::Choose(Answer::Alternative(0))).unwrap();
    cite!(["701.26a"]; assert!(g.obj(bears).tapped));
}
