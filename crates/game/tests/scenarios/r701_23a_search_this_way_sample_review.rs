//! Sample review of "If you search your library this way, shuffle" (1ea59bd): ten of the cards
//! of that shape no test named, each on the rest of its text and on the search: Delivery
//! Moogle finds only an artifact of mana value 2 or less, Tale of Momo costs less only after a
//! creature left and finds only an Ally, Elspeth, Undaunted Hero's −2 puts Sunlit Hoplite onto
//! the battlefield and shuffles, Liliana's Influence counters only creatures its caster doesn't
//! control, Chandra's Flame Wave damages only the target player's creatures, Vraska's Stoneglare
//! gains the toughness, Oko's Hospitality sets base power and toughness under a pump, Dovin's
//! Dismissal takes only a tapped creature, Angrath's Fury hits both targets and Ral's Dispersal
//! returns its target. Every card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;
use game::Event;

const CARDS: [&str; 10] = ["Delivery Moogle", "Tale of Momo", "Elspeth, Undaunted Hero", "Liliana's Influence", "Chandra's Flame Wave",
    "Vraska's Stoneglare", "Oko's Hospitality", "Dovin's Dismissal", "Angrath's Fury", "Ral's Dispersal"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Sunlit Hoplite", "Kazandu Blademaster", "Ornithopter", "Coalition Relic", "Grizzly Bears", "Memnite",
        "Craw Wurm", "Giant Growth", "Lightning Bolt"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn shuffles(t: &T, from: usize) -> usize { t.g.log[from..].iter().filter(|e| matches!(e, Event::Shuffled { player: 0, .. })).count() }

/// Resolves everything, answering player 0's questions in turn: each "may" with the next of
/// `mays`, a search with `pick` (and returning what it offered).
fn run(t: &mut T, mays: &[bool], pick: Option<ObjId>) -> Vec<ObjId> {
    let (mut mays, mut offered) = (mays.iter(), vec![]);
    for _ in 0..20 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { let yes = *mays.next().expect("an unexpected may"); t.answer(0, if yes { Answer::Yes } else { Answer::No }).unwrap(); }
            Boundary::Question(0, Asked::Search { among, .. }) => { offered = among; t.answer(0, Answer::Objects(pick.into_iter().collect())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    assert!(mays.next().is_none(), "a may was not asked");
    offered
}

fn cast(t: &mut T, p: usize, name: &str, mana: &str, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let card = t.find_in(p, Zone::Hand, name);
    t.g.players[p].pool = mana_pool(mana);
    t.g.act(p, paid(mana, Move::Cast { card, targets })).map(|_| ())
}

// Rules: 701.23a, 701.24a
// Given: player 0 holds Delivery Moogle ("When this creature enters, search your library and/or
// graveyard for an artifact card with mana value 2 or less, reveal it, and put it into your
// hand. If you search your library this way, shuffle."), with Ornithopter, Coalition Relic
// (mana value 3) and Grizzly Bears in their graveyard.
// When: it enters and they search only the graveyard.
// Expect: only the Ornithopter is offered; it goes to their hand, and nothing is shuffled.
#[test]
fn r701_23a_delivery_moogle_finds_an_artifact_of_mana_value_two_or_less() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Delivery Moogle"]).graveyard(0, &["Ornithopter", "Coalition Relic", "Grizzly Bears"]).build();
    let thopter = t.find_in(0, Zone::Graveyard, "Ornithopter");
    let from = t.g.log.len();
    cast(&mut t, 0, "Delivery Moogle", "CCCW", vec![]).unwrap();
    let offered = run(&mut t, &[false], Some(thopter));
    cite!(["701.23a"]; assert_eq!(offered, vec![thopter]));
    cite!(["701.24a"]; assert_eq!(shuffles(&t, from), 0));
    t.expect().rules(["701.23a"]).zone(0, Zone::Hand, &["Ornithopter"]).zone(0, Zone::Graveyard, &["Coalition Relic", "Grizzly Bears"]).check();
}

// Rules: 601.2f, 701.23a
// Given: player 0 controls Memnite and holds Tale of Momo ({2}{W}: "This spell costs {2} less to
// cast if a creature left the battlefield under your control this turn. / Search your library
// and/or graveyard for an Ally creature card, reveal it, and put it into your hand.") and
// Lightning Bolt, with Kazandu Blademaster (an Ally) and Grizzly Bears in their graveyard.
// When: they cast Tale of Momo for {W}; then Bolt their Memnite, and cast it for {W}, searching
// only the graveyard.
// Expect: {W} alone is refused at first; after Memnite died it is enough; only the Blademaster
// is offered, and it goes to their hand.
#[test]
fn r601_2f_tale_of_momo_costs_less_after_a_creature_left() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Memnite"]).hand(0, &["Tale of Momo", "Lightning Bolt"])
        .graveyard(0, &["Kazandu Blademaster", "Grizzly Bears"]).build();
    let (memnite, ally) = (t.find_in_battlefield("Memnite"), t.find_in(0, Zone::Graveyard, "Kazandu Blademaster"));
    cite!(["601.2f"]; refused("the supplied mana does not pay that cost, all of it and no more (601.2h, 118.3a)"): cast(&mut t.clone(), 0, "Tale of Momo", "W", vec![]));
    cast(&mut t, 0, "Lightning Bolt", "R", vec![vec![Target::Object(memnite)]]).unwrap();
    t.resolve();
    cite!(["601.2f"]; ok: cast(&mut t, 0, "Tale of Momo", "W", vec![]));
    let offered = run(&mut t, &[false], Some(ally));
    cite!(["701.23a"]; assert_eq!(offered, vec![ally]));
    t.expect().rules(["701.23a"]).zone(0, Zone::Hand, &["Kazandu Blademaster"]).check();
}

// Rules: 701.23a, 701.24a, 606.4
// Given: player 0 controls Elspeth, Undaunted Hero with 5 loyalty ("−2: Search your library
// and/or graveyard for a card named Sunlit Hoplite and put it onto the battlefield. If you
// search your library this way, shuffle."), with Sunlit Hoplite in their library.
// When: they activate the −2 and search the library.
// Expect: the Hoplite enters, the library is shuffled once, and Elspeth has 3 loyalty.
#[test]
fn r701_23a_elspeth_puts_sunlit_hoplite_onto_the_battlefield() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Elspeth, Undaunted Hero"]).library(0, &["Sunlit Hoplite"]).build();
    let elspeth = t.find_in_battlefield("Elspeth, Undaunted Hero");
    t.g.set_initial_counters(elspeth, "loyalty", 5);
    let hoplite = t.find_in(0, Zone::Library, "Sunlit Hoplite");
    let from = t.g.log.len();
    t.g.act(0, Move::Activate { source: elspeth, ability: 1, targets: vec![], paying: vec![] }).unwrap();
    run(&mut t, &[true], Some(hoplite));
    cite!(["701.24a"]; assert_eq!(shuffles(&t, from), 1));
    cite!(["606.4"]; assert_eq!(t.g.obj(elspeth).counters.get("loyalty"), Some(&3)));
    t.expect().rules(["701.23a"]).contains(0, Zone::Battlefield, "Sunlit Hoplite").check();
}

// Rules: 608.2c, 704.5f
// Given: player 0 controls Grizzly Bears and holds Liliana's Influence ("Put a -1/-1 counter on
// each creature you don't control. You may search ..."); player 1 controls Grizzly Bears and
// Memnite.
// When: they cast it and decline the search.
// Expect: player 1's Memnite dies and their Bears are 1/1; player 0's Bears are untouched.
#[test]
fn r608_2c_lilianas_influence_counters_only_creatures_you_dont_control() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears", "Memnite"])
        .hand(0, &["Liliana's Influence"]).build();
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    let (mine, theirs) = if t.g.controller(bears[0]) == 0 { (bears[0], bears[1]) } else { (bears[1], bears[0]) };
    cast(&mut t, 0, "Liliana's Influence", "CCCCBB", vec![]).unwrap();
    run(&mut t, &[false], None);
    cite!(["608.2c"]; assert_eq!((t.g.power(mine), t.g.power(theirs)), (Some(2), Some(1))));
    t.expect().rules(["704.5f"]).zone(1, Zone::Graveyard, &["Memnite"]).check();
}

// Rules: 608.2c, 120.3
// Given: player 0 controls Memnite and holds Chandra's Flame Wave ("deals 2 damage to target
// player and each creature that player controls. Search your library and/or graveyard for a
// card named Chandra, Flame's Fury ..."); player 1 controls Grizzly Bears and Craw Wurm.
// When: they cast it at player 1 and don't search the library.
// Expect: player 1 is at 18, the Bears die, the Wurm has 2 damage, and Memnite has none.
#[test]
fn r608_2c_chandras_flame_wave_damages_only_that_players_creatures() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Memnite"]).battlefield(1, &["Grizzly Bears", "Craw Wurm"])
        .hand(0, &["Chandra's Flame Wave"]).build();
    let (memnite, wurm) = (t.find_in_battlefield("Memnite"), t.find_in_battlefield("Craw Wurm"));
    cast(&mut t, 0, "Chandra's Flame Wave", "CCCRR", vec![vec![Target::Player(1)]]).unwrap();
    run(&mut t, &[false], None);
    cite!(["120.3"]; assert_eq!((t.g.obj(wurm).damage, t.g.obj(memnite).damage), (2, 0)));
    t.expect().rules(["608.2c", "120.3"]).life(1, 18).life(0, 20).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 608.2h
// Given: player 1 controls Craw Wurm (6/4); player 0 holds Vraska's Stoneglare ("Destroy target
// creature. You gain life equal to its toughness. You may search ...").
// When: they cast it at the Wurm and decline the search.
// Expect: the Wurm is destroyed and player 0 gains 4.
#[test]
fn r608_2h_vraskas_stoneglare_gains_the_toughness() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Craw Wurm"]).hand(0, &["Vraska's Stoneglare"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    cast(&mut t, 0, "Vraska's Stoneglare", "CCCCBG", vec![vec![Target::Object(wurm)]]).unwrap();
    run(&mut t, &[false], None);
    t.expect().rules(["608.2h"]).life(0, 24).zone(1, Zone::Graveyard, &["Craw Wurm"]).check();
}

// Rules: 613.4b, 613.4c
// Given: player 0 controls Memnite (1/1) and Grizzly Bears, and holds Giant Growth and Oko's
// Hospitality ("Creatures you control have base power and toughness 3/3 until end of turn. You
// may search ..."); player 1 controls Grizzly Bears.
// When: they cast Giant Growth on their Bears, then Oko's Hospitality, declining the search.
// Expect: Memnite is 3/3, their Bears 6/6 (the pump applies after the base is set), and player
// 1's Bears 2/2.
#[test]
fn r613_4b_okos_hospitality_sets_base_power_under_a_pump() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Memnite", "Grizzly Bears"]).battlefield(1, &["Grizzly Bears"])
        .hand(0, &["Giant Growth", "Oko's Hospitality"]).build();
    let memnite = t.find_in_battlefield("Memnite");
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    let (mine, theirs) = if t.g.controller(bears[0]) == 0 { (bears[0], bears[1]) } else { (bears[1], bears[0]) };
    cast(&mut t, 0, "Giant Growth", "G", vec![vec![Target::Object(mine)]]).unwrap();
    t.resolve();
    cast(&mut t, 0, "Oko's Hospitality", "CCCGU", vec![]).unwrap();
    run(&mut t, &[false], None);
    cite!(["613.4b"]; assert_eq!((t.g.power(memnite), t.g.toughness(memnite)), (Some(3), Some(3))));
    cite!(["613.4c"]; assert_eq!((t.g.power(mine), t.g.toughness(mine)), (Some(6), Some(6))));
    cite!(["613.4b"]; assert_eq!((t.g.power(theirs), t.g.toughness(theirs)), (Some(2), Some(2))));
}

// Rules: 115.1, 401.4
// Given: player 1 controls Grizzly Bears, untapped, and Craw Wurm, tapped; player 0 holds
// Dovin's Dismissal ("Put up to one target tapped creature on top of its owner's library. You
// may search ...").
// When: they cast it at the Bears; then at the Wurm.
// Expect: the untapped Bears is refused; the Wurm goes on top of player 1's library.
#[test]
fn r115_1_dovins_dismissal_takes_only_a_tapped_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).tapped(1, &["Craw Wurm"])
        .hand(0, &["Dovin's Dismissal"]).build();
    let (bears, wurm) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"));
    cite!(["115.1"]; refused("an illegal target, Grizzly Bears: it isn't tapped (115.1)"): cast(&mut t.clone(), 0, "Dovin's Dismissal", "CCWU", vec![vec![Target::Object(bears)]]));
    cast(&mut t, 0, "Dovin's Dismissal", "CCWU", vec![vec![Target::Object(wurm)]]).unwrap();
    run(&mut t, &[false], None);
    let top = *t.g.players[1].library.last().unwrap();
    cite!(["401.4"]; assert_eq!(t.g.obj(top).chars.name, "Craw Wurm"));
}

// Rules: 608.2c, 608.2b
// Given: player 1 controls Craw Wurm and Grizzly Bears; player 0 holds Angrath's Fury ("Destroy
// target creature. Angrath's Fury deals 3 damage to target player or planeswalker. You may
// search ...") and Ral's Dispersal ("Return target creature to its owner's hand. You may
// search ...").
// When: they cast the Fury at the Wurm and player 1, then the Dispersal at the Bears.
// Expect: the Wurm is destroyed, player 1 is at 17, and the Bears are in player 1's hand.
#[test]
fn r608_2c_angraths_fury_and_rals_dispersal() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Craw Wurm", "Grizzly Bears"])
        .hand(0, &["Angrath's Fury", "Ral's Dispersal"]).build();
    let (wurm, bears) = (t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Grizzly Bears"));
    cast(&mut t, 0, "Angrath's Fury", "CCCBR", vec![vec![Target::Object(wurm)], vec![Target::Player(1)]]).unwrap();
    run(&mut t, &[false], None);
    cast(&mut t, 0, "Ral's Dispersal", "CCCUU", vec![vec![Target::Object(bears)]]).unwrap();
    run(&mut t, &[false], None);
    t.expect().rules(["608.2c"]).life(1, 17).zone(1, Zone::Graveyard, &["Craw Wurm"]).zone(1, Zone::Hand, &["Grizzly Bears"]).check();
}
