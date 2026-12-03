//! Sample review of "tap or untap" (c09c0e4): ten of the cards newly running that no test
//! named, each on the rest of its text: Jolt's draw at the next upkeep only, Mind Over Matter's
//! discard cost, Captain of the Mists untapping only for another Human, Tideforce Elemental's
//! "another target creature" and its landfall, Retreat to Coralhelm's modes, Telekinetic Bonds'
//! payment on a discard, Tolarian Kraken's reflexive trigger on each draw, Tidal Bore's
//! alternative cost, Rimewind Taskmage's snow count and Janjeet Sentry's energy. Every card is
//! read from its Oracle text.
use crate::support::*;
use game::announcement::CastCost;
use game::state::Answer;

const CARDS: [&str; 10] = ["Jolt", "Mind Over Matter", "Captain of the Mists", "Tideforce Elemental", "Retreat to Coralhelm", "Telekinetic Bonds",
    "Tolarian Kraken", "Tidal Bore", "Rimewind Taskmage", "Janjeet Sentry"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Island", "Snow-Covered Island", "Grizzly Bears", "Elite Vanguard", "Memnite", "Divination", "Craw Wurm"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

const TAP: usize = 0;
const UNTAP: usize = 1;

/// One answer of player 0, in the order they are asked.
#[derive(Debug)]
enum Step { May(bool), Pay(&'static str), NoPay, TapOrUntap(usize, Vec<ObjId>), Targets(Vec<Vec<Target>>), Mode(usize, Vec<Vec<Target>>) }

/// Resolves the stack, answering player 0's questions with `steps` in order; each must be the
/// kind asked. Triggers put on the stack together go in the order listed. A choice to tap or untap checks it offers `objects` for either action.
fn drive(t: &mut T, steps: Vec<Step>) {
    let mut steps = steps.into_iter();
    for _ in 0..40 {
        let boundary = t.settle();
        let Boundary::Question(0, asked) = boundary else { break };
        if let Asked::Order(abilities) = asked { t.g.act(0, Move::Order((0..abilities.len()).collect())).unwrap(); continue; }
        let step = steps.next().unwrap_or_else(|| panic!("an unexpected question: {asked:?}"));
        match (asked, step) {
            (Asked::May, Step::May(yes)) => { t.answer(0, if yes { Answer::Yes } else { Answer::No }).unwrap(); }
            (Asked::Pay { .. }, Step::Pay(mana)) => {
                t.g.players[0].pool = mana_pool(mana);
                t.answer(0, Answer::Pay { plan: vec![], with: Some(mana_pool(mana)), tapped: vec![] }).unwrap();
            }
            (Asked::Pay { .. }, Step::NoPay) => { t.answer(0, Answer::No).unwrap(); }
            (Asked::Alternative { among, .. }, Step::TapOrUntap(which, objects)) => {
                let offered: Vec<Vec<ObjId>> = among.iter().map(|o| match &o.body {
                    game::state::ActionOptionBody::Objects { among, .. } => among.clone(),
                    other => panic!("{other:?}"),
                }).collect();
                cite!(["701.26a"]; assert_eq!(offered, vec![objects.clone(), objects]));
                t.answer(0, Answer::Alternative(which)).unwrap();
            }
            (Asked::Targets { .. }, Step::Targets(targets)) => { t.g.act(0, Move::ChooseTargets(targets)).unwrap(); }
            (Asked::Modes { .. }, Step::Mode(mode, targets)) => { t.g.act(0, Move::Modes(vec![mode], Box::new(Move::ChooseTargets(targets)))).unwrap(); }
            (asked, step) => panic!("asked {asked:?}, but the next answer is {step:?}"),
        }
    }
    let rest: Vec<Step> = steps.collect();
    assert!(rest.is_empty(), "not asked: {rest:?}");
}

fn energy(t: &T) -> u32 { t.g.counters(Target::Player(0)).get("energy").copied().unwrap_or(0) }

fn on(t: &T, name: &str, p: usize) -> ObjId {
    t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == name && t.g.controller(*o) == p).unwrap()
}

// Rules: 701.26b, 603.7a
// Given: player 0 has a tapped Island and holds Jolt ("You may tap or untap target artifact,
// creature, or land. / Draw a card at the beginning of the next turn's upkeep.").
// When: they cast it at the Island and untap it; then the game passes to player 1's turn and
// back to player 0's.
// Expect: the Island is untapped; player 0 draws one card in player 1's upkeep and none in
// their own upkeep after it (their draw step's card only).
#[test]
fn r603_7a_jolt_draws_at_the_next_upkeep_only() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).tapped(0, &["Island"]).hand(0, &["Jolt"]).build();
    let island = t.find_in_battlefield("Island");
    t.mana(0, "{2}{U}").cast(0, "Jolt", vec![Tgt::Object(island)], mana_pool("CCU")).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(UNTAP, vec![island])]);
    cite!(["701.26b"]; assert!(!t.g.obj(island).tapped));
    cite!(["603.7a"]; assert_eq!(t.g.players[0].hand.len(), 0));
    t.to_no_combat(1, Part::Draw);
    cite!(["603.7a"]; assert_eq!(t.g.players[0].hand.len(), 1));
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["603.7a"]; assert_eq!(t.g.players[0].hand.len(), 2));
}

// Rules: 602.2b, 601.2h, 701.26a
// Given: player 0 controls Mind Over Matter ("Discard a card: You may tap or untap target
// artifact, creature, or land.") and holds Memnite; player 1 controls Grizzly Bears.
// When: they discard Memnite to tap the Bears; then try again with an empty hand.
// Expect: Memnite is in the graveyard and the Bears tapped; the second activation is refused.
#[test]
fn r602_2b_mind_over_matter_discards_to_tap() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Mind Over Matter"]).hand(0, &["Memnite"]).battlefield(1, &["Grizzly Bears"]).build();
    let (mom, bears, memnite) = (t.find_in_battlefield("Mind Over Matter"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Memnite"));
    let activate = |paying: Vec<Vec<ObjId>>| Move::Activate { source: mom, ability: 0, targets: vec![vec![Target::Object(bears)]], paying };
    t.g.act(0, activate(vec![vec![memnite]])).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped));
    t.expect().rules(["602.2b"]).zone(0, Zone::Graveyard, &["Memnite"]).zone(0, Zone::Hand, &[]).check();
    cite!(["601.2h"]; refused("that selection does not satisfy the cost, which asks for exactly 1 card(s): 0 chosen (601.2h, 701.9a)"): t.g.clone().act(0, activate(vec![vec![]])));
}

// Rules: 603.2, 701.26a
// Given: player 0 controls Captain of the Mists ("Whenever another Human you control enters,
// untap this creature. / {1}{U}, {T}: You may tap or untap target permanent.") and holds
// Grizzly Bears and Elite Vanguard (a Human); player 1 controls Grizzly Bears.
// When: they tap player 1's Bears with the Captain, cast their Bears, then Elite Vanguard.
// Expect: the Captain stays tapped after the Bears enter and untaps after the Vanguard enters.
#[test]
fn r603_2_captain_of_the_mists_untaps_for_another_human() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Captain of the Mists"]).hand(0, &["Grizzly Bears", "Elite Vanguard"])
        .battlefield(1, &["Grizzly Bears"]).build();
    let (captain, theirs) = (t.find_in_battlefield("Captain of the Mists"), on(&t, "Grizzly Bears", 1));
    t.mana(0, "{1}{U}");
    t.g.act(0, paid("CU", Move::Activate { source: captain, ability: 1, targets: vec![vec![Target::Object(theirs)]], paying: vec![] })).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![theirs])]);
    cite!(["701.26a"]; assert!(t.g.obj(theirs).tapped && t.g.obj(captain).tapped));
    t.mana(0, "{1}{G}").cast(0, "Grizzly Bears", vec![], mana_pool("CG")).unwrap();
    drive(&mut t, vec![]);
    cite!(["603.2"]; assert!(t.g.obj(captain).tapped));
    t.mana(0, "{W}").cast(0, "Elite Vanguard", vec![], mana_pool("W")).unwrap();
    drive(&mut t, vec![]);
    cite!(["603.2"]; assert!(!t.g.obj(captain).tapped));
}

// Rules: 115.1, 603.2
// Given: player 0 controls Tideforce Elemental ("{U}, {T}: You may tap or untap another target
// creature. / Landfall — Whenever a land you control enters, you may untap this creature.") and
// holds an Island; player 1 controls Grizzly Bears.
// When: they target the Elemental itself; then tap the Bears with it and play the Island,
// untapping it.
// Expect: the Elemental as its own target is refused; the Bears are tapped and the Elemental
// is untapped again.
#[test]
fn r115_1_tideforce_elemental_targets_another_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Tideforce Elemental"]).hand(0, &["Island"]).battlefield(1, &["Grizzly Bears"]).build();
    let (elemental, bears, island) = (t.find_in_battlefield("Tideforce Elemental"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Island"));
    let activate = |on: ObjId| paid("U", Move::Activate { source: elemental, ability: 0, targets: vec![vec![Target::Object(on)]], paying: vec![] });
    t.mana(0, "{U}");
    cite!(["115.1"]; refused("an illegal target, Tideforce Elemental: it is the object whose ability this is, and the target says \"another\" (115.1)"): t.g.clone().act(0, activate(elemental)));
    t.g.act(0, activate(bears)).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped && t.g.obj(elemental).tapped));
    t.g.act(0, Move::PlayLand(island)).unwrap();
    drive(&mut t, vec![Step::May(true)]);
    cite!(["603.2"]; assert!(!t.g.obj(elemental).tapped));
}

// Rules: 603.3c, 700.2
// Given: player 0 controls Retreat to Coralhelm ("Landfall — Whenever a land you control
// enters, choose one — • You may tap or untap target creature. • Scry 1.") and a tapped Grizzly
// Bears, and holds an Island.
// When: they play the Island, choose the first mode at their Bears and untap it.
// Expect: the Bears are untapped.
#[test]
fn r603_3c_retreat_to_coralhelm_untaps_by_its_first_mode() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Retreat to Coralhelm"]).tapped(0, &["Grizzly Bears"]).hand(0, &["Island"]).build();
    let (bears, island) = (t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Island"));
    t.g.act(0, Move::PlayLand(island)).unwrap();
    drive(&mut t, vec![Step::Mode(0, vec![vec![Target::Object(bears)]]), Step::TapOrUntap(UNTAP, vec![bears])]);
    cite!(["603.3c", "701.26b"]; assert!(!t.g.obj(bears).tapped));
}

// Rules: 603.2, 118.12
// Given: player 0 controls Telekinetic Bonds ("Whenever a player discards a card, you may pay
// {1}{U}. If you do, you may tap or untap target permanent.") and Mind Over Matter, and holds
// Memnite and Elite Vanguard; player 1 controls Grizzly Bears and Craw Wurm.
// When: they discard Memnite to Mind Over Matter at the Bears, the Bonds trigger targeting the
// Wurm, and they pay {1}{U}; then they discard the Vanguard and don't pay.
// Expect: both Bears and Wurm are tapped after the first; after the second, the Bonds' target
// is left alone.
#[test]
fn r603_2_telekinetic_bonds_pays_on_a_discard() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Telekinetic Bonds", "Mind Over Matter"]).hand(0, &["Memnite", "Elite Vanguard"])
        .battlefield(1, &["Grizzly Bears", "Craw Wurm"]).build();
    let (mom, bears, wurm) = (t.find_in_battlefield("Mind Over Matter"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"));
    let (memnite, vanguard) = (t.find_in(0, Zone::Hand, "Memnite"), t.find_in(0, Zone::Hand, "Elite Vanguard"));
    t.g.act(0, Move::Activate { source: mom, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![vec![memnite]] }).unwrap();
    drive(&mut t, vec![Step::Targets(vec![vec![Target::Object(wurm)]]), Step::Pay("CU"), Step::TapOrUntap(TAP, vec![wurm]),
        Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["603.2"]; assert!(t.g.obj(bears).tapped && t.g.obj(wurm).tapped));
    t.g.act(0, Move::Activate { source: mom, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![vec![vanguard]] }).unwrap();
    drive(&mut t, vec![Step::Targets(vec![vec![Target::Object(wurm)]]), Step::NoPay, Step::TapOrUntap(UNTAP, vec![bears])]);
    cite!(["118.12"]; assert!(!t.g.obj(bears).tapped && t.g.obj(wurm).tapped));
}

// Rules: 603.12, 121.2
// Given: player 0 controls Tolarian Kraken ("Whenever you draw a card, you may pay {1}. When you
// do, you may tap or untap target creature.") and holds Divination; player 1 controls Grizzly
// Bears.
// When: they cast Divination; for the first draw they pay {1} and tap the Bears, for the second
// they don't pay.
// Expect: the Bears are tapped and nothing more is asked.
#[test]
fn r603_12_tolarian_kraken_reflexively_taps_on_a_draw() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Tolarian Kraken"]).hand(0, &["Divination"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{U}").cast(0, "Divination", vec![], mana_pool("CCU")).unwrap();
    drive(&mut t, vec![Step::Pay("C"), Step::Targets(vec![vec![Target::Object(bears)]]), Step::TapOrUntap(TAP, vec![bears]), Step::NoPay]);
    cite!(["603.12"]; assert!(t.g.obj(bears).tapped));
    cite!(["121.2"]; assert_eq!(t.g.players[0].hand.len(), 2));
}

// Rules: 118.9, 701.26a
// Given: player 0 controls an Island and holds Tidal Bore ("You may return an Island you
// control to its owner's hand rather than pay this spell's mana cost. / You may tap or untap
// target creature."); player 1 controls Grizzly Bears.
// When: they cast it for its alternative cost, returning the Island, at the Bears.
// Expect: the Island is in their hand and the Bears are tapped, with no mana spent.
#[test]
fn r118_9_tidal_bore_returns_an_island_instead_of_mana() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Island"]).hand(0, &["Tidal Bore"]).battlefield(1, &["Grizzly Bears"]).build();
    let (island, bears, bore) = (t.find_in_battlefield("Island"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Tidal Bore"));
    t.g.act(0, Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(vec![vec![island]],
        Box::new(Move::Cast { card: bore, targets: vec![vec![Target::Object(bears)]] }))))).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped));
    t.expect().rules(["118.9"]).zone(0, Zone::Hand, &["Island"]).zone(0, Zone::Graveyard, &["Tidal Bore"]).check();
}

// Rules: 602.5b
// Given: player 0 controls Rimewind Taskmage ("{1}, {T}: You may tap or untap target permanent.
// Activate only if you control four or more snow permanents.") and three Snow-Covered Islands;
// player 1 controls Grizzly Bears.
// When: they activate it at the Bears; then a fourth Snow-Covered Island enters and they
// activate it again.
// Expect: the first activation is refused; the second taps the Bears.
#[test]
fn r602_5b_rimewind_taskmage_needs_four_snow_permanents() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Rimewind Taskmage", "Snow-Covered Island", "Snow-Covered Island", "Snow-Covered Island"])
        .hand(0, &["Snow-Covered Island"]).battlefield(1, &["Grizzly Bears"]).build();
    let (mage, bears, land) = (t.find_in_battlefield("Rimewind Taskmage"), t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Hand, "Snow-Covered Island"));
    let activate = || paid("C", Move::Activate { source: mage, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] });
    t.mana(0, "{1}");
    cite!(["602.5b"]; refused("the activation condition does not hold (602.5)"): t.g.clone().act(0, activate()));
    t.g.act(0, Move::PlayLand(land)).unwrap();
    t.mana(0, "{1}");
    cite!(["602.5b"]; ok: t.g.act(0, activate()));
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped));
}

// Rules: 122.1, 115.1
// Given: player 0 holds Janjeet Sentry ("When this creature enters, you get {E}{E} (two energy
// counters). / {T}, Pay {E}{E}: You may tap or untap target artifact or creature."); player 1
// controls Grizzly Bears and an Island.
// When: they cast the Sentry; on their next turn they activate it at the Island, then at the
// Bears.
// Expect: player 0 has two energy; the land is refused as a target; at the Bears, both energy
// are paid and the Bears are tapped.
#[test]
fn r122_1_janjeet_sentry_pays_energy_to_tap() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Janjeet Sentry"]).battlefield(1, &["Grizzly Bears", "Island"]).build();
    let (bears, island) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Island"));
    t.mana(0, "{2}{U}").cast(0, "Janjeet Sentry", vec![], mana_pool("CCU")).unwrap();
    drive(&mut t, vec![]);
    cite!(["122.1"]; assert_eq!(energy(&t), 2));
    let sentry = t.find_in_battlefield("Janjeet Sentry");
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    let activate = |on: ObjId| Move::Activate { source: sentry, ability: 1, targets: vec![vec![Target::Object(on)]], paying: vec![] };
    cite!(["115.1"]; refused("an illegal target, Island: it is neither an artifact nor a creature (115.1)"): t.g.clone().act(0, activate(island)));
    t.g.act(0, activate(bears)).unwrap();
    drive(&mut t, vec![Step::TapOrUntap(TAP, vec![bears])]);
    cite!(["701.26a"]; assert!(t.g.obj(bears).tapped));
    cite!(["122.1"]; assert_eq!(energy(&t), 0));
}
