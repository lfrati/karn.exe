//! Review of "this creature, named by an intervening if" (3976c22) past the r603_4 checks: after
//! "if this creature …" (or "if this spell was kicked"), "it" is the ability's own object; where
//! a target was named before, "it" stays the target. Each test also asserts what must not
//! change. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Cactuar", "Riders of the Mark", "Wall of Resistance", "Inferno Hellion", "Fight with Fire", "Breath of Darigaaz", "Unstable Footing",
        "Delayed Blast Fireball", "Jet's Brainwashing", "Shock", "Grizzly Bears", "Hill Giant", "Serra Angel"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn count(t: &T, zone: &[ObjId], name: &str) -> usize { zone.iter().filter(|o| t.g.obj(**o).chars.name.starts_with(name)).count() }
fn on_battlefield(t: &T, name: &str) -> usize { count(t, &t.g.battlefield, name) }
/// Player 0's `attacker` attacks player 1, unblocked; the turn goes on to its end step.
fn attack_to_end(t: &mut T, attacker: ObjId) {
    t.pass_all();
    for _ in 0..200 {
        if let Some(Decision::Attackers { .. }) = t.g.decision { break; }
        let p = t.g.decision_maker(t.g.priority);
        t.g.act(p, Move::Pass).unwrap();
    }
    t.g.act(0, Move::Attack(vec![(attacker, Target::Player(1))])).unwrap();
    t.to_no_combat(0, Part::End);
}
fn cast_kicked(t: &mut T, name: &str, kicked: bool, mana: &str, units: &str, targets: Vec<Vec<Target>>, division: Option<Vec<Vec<u32>>>) {
    let card = t.find_in(0, Zone::Hand, name);
    t.mana(0, mana);
    let mut mv = Move::Cast { card, targets };
    if let Some(d) = division { mv = Move::WithDivision(d, Box::new(mv)); }
    if kicked { mv = Move::WithKicks(1, Box::new(mv)); }
    t.g.act(0, paid(units, mv)).unwrap();
    t.resolve();
}

// Rules: 603.4, 400.7
// Given: player 0 controls Cactuar ("At the beginning of your end step, if this creature didn't
// enter the battlefield this turn, return it to its owner's hand.") and Grizzly Bears since the
// turn began; on another board, Cactuar cast this turn.
// When: the turn reaches its end step.
// Expect: the Cactuar that was there returns to the hand; the one cast this turn stays; the Bears
// stay either way.
#[test]
fn r603_4_cactuar_returns_only_itself_and_only_when_it_did_not_enter_this_turn() {
    for cast in [false, true] {
        let mut t = if cast {
            Board::new(2).hand(0, &["Cactuar"]).battlefield(0, &["Grizzly Bears"]).fill(10).build()
        } else {
            Board::new(2).battlefield(0, &["Cactuar", "Grizzly Bears"]).fill(10).build()
        };
        t.to_no_combat(0, Part::PrecombatMain);
        if cast { cast_kicked(&mut t, "Cactuar", false, "{G}", "G", vec![], None); }
        t.to_no_combat(0, Part::End);
        cite!(["603.4"]; case: cast; assert_eq!(on_battlefield(&t, "Cactuar"), usize::from(cast)));
        cite!(["603.4"]; case: cast; assert_eq!(count(&t, &t.g.players[0].hand, "Cactuar"), usize::from(!cast)));
        assert_eq!(on_battlefield(&t, "Grizzly Bears"), 1, "the Bears stay");
    }
}

// Rules: 603.4, 608.2h
// Given: player 0 controls Riders of the Mark (7/4; "At the beginning of your end step, if this
// creature attacked this turn, return it to its owner's hand. If you do, create a number of 1/1
// white Human Soldier creature tokens equal to its toughness.") and Grizzly Bears.
// When: the Riders attack player 1 unblocked, and the turn reaches its end step.
// Expect: player 1 is at 13; the Riders return to the hand and four Soldiers are created, its
// toughness as it last existed; the Bears, which didn't attack, stay.
#[test]
fn r603_4_riders_of_the_mark_return_and_count_their_own_toughness() {
    let mut t = Board::new(2).battlefield(0, &["Riders of the Mark", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let riders = t.find_in_battlefield("Riders of the Mark");
    attack_to_end(&mut t, riders);
    cite!(["510.2"]; assert_eq!(t.g.players[1].life, 13));
    cite!(["603.4"]; assert_eq!(count(&t, &t.g.players[0].hand, "Riders of the Mark"), 1));
    cite!(["608.2h"]; assert_eq!(on_battlefield(&t, "Human Soldier"), 4));
    assert_eq!(on_battlefield(&t, "Grizzly Bears"), 1, "the Bears stay");
}

// Rules: 603.4, 122.1
// Given: player 0 controls Wall of Resistance (0/3; "At the beginning of each end step, if this
// creature was dealt damage this turn, put a +0/+1 counter on it.") and Grizzly Bears, and holds
// two Shocks.
// When: player 0 Shocks the Wall and Shocks player 1.
// Expect: at the end step the Wall gets the counter (0/4); player 1 gets nothing, at 18.
#[test]
fn r603_4_wall_of_resistance_puts_the_counter_on_itself() {
    let mut t = Board::new(2).battlefield(0, &["Wall of Resistance", "Grizzly Bears"]).hand(0, &["Shock", "Shock"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let wall = t.find_in_battlefield("Wall of Resistance");
    let shocks = t.g.players[0].hand.clone();
    for (shock, at) in shocks.into_iter().zip([Target::Object(wall), Target::Player(1)]) {
        t.mana(0, "{R}");
        t.g.act(0, paid("R", Move::Cast { card: shock, targets: vec![vec![at]] })).unwrap();
        t.resolve();
    }
    t.to_no_combat(0, Part::End);
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["603.4", "122.1"]; assert_eq!(t.g.counters(Target::Object(wall)).get("+0/+1").copied(), Some(1)));
    t.expect().rules(["603.4"]).pt("Wall of Resistance", 0, 4).pt("Grizzly Bears", 2, 2).life(1, 18).check();
    assert!(t.g.counters(Target::Object(bears)).is_empty(), "the Bears get nothing");
}

// Rules: 603.4, 401.3
// Given: player 0 controls Inferno Hellion ("At the beginning of each end step, if this creature
// attacked or blocked this turn, its owner shuffles it into their library.") and Grizzly Bears.
// When: the Hellion attacks player 1 unblocked, and the turn reaches its end step.
// Expect: the Hellion is shuffled into player 0's library; the Bears stay.
#[test]
fn r603_4_inferno_hellion_shuffles_only_itself_away() {
    let mut t = Board::new(2).battlefield(0, &["Inferno Hellion", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let hellion = t.find_in_battlefield("Inferno Hellion");
    let library = t.g.players[0].library.len();
    attack_to_end(&mut t, hellion);
    cite!(["510.2"]; assert_eq!(t.g.players[1].life, 13));
    cite!(["603.4", "401.3"]; assert_eq!((on_battlefield(&t, "Inferno Hellion"), count(&t, &t.g.players[0].library, "Inferno Hellion")), (0, 1)));
    assert_eq!(t.g.players[0].library.len(), library + 1);
    assert_eq!(on_battlefield(&t, "Grizzly Bears"), 1, "the Bears stay");
}

// Rules: 608.2c, 702.33d, 601.2d
// Given: player 1 controls Hill Giant and Grizzly Bears; player 0 holds Fight with Fire ("deals 5
// damage to target creature. If this spell was kicked, it deals 10 damage divided as you choose
// among any number of targets instead.").
// When: unkicked at the Giant; on another board, kicked: 7 to player 1 and 3 to the Bears.
// Expect: unkicked, the Giant dies and the Bears and both players are untouched; kicked, "it" is
// the spell: player 1 at 13 and the Bears die, the Giant and player 0 untouched.
#[test]
fn r608_2c_fight_with_fire_kicked_is_dealt_by_the_spell_among_its_targets() {
    for kicked in [false, true] {
        let mut t = Board::new(2).battlefield(1, &["Hill Giant", "Grizzly Bears"]).hand(0, &["Fight with Fire"]).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let (giant, bears) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Grizzly Bears"));
        if kicked {
            // two target groups: the unkicked one's and the kicked one's
            cast_kicked(&mut t, "Fight with Fire", true, "{7}{R}{R}", "CCCCCCCRR", vec![vec![], vec![Target::Player(1), Target::Object(bears)]], Some(vec![vec![], vec![7, 3]]));
        } else {
            cast_kicked(&mut t, "Fight with Fire", false, "{2}{R}", "CCR", vec![vec![Target::Object(giant)], vec![]], None);
        }
        cite!(["608.2c"]; case: kicked; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, if kicked { 13 } else { 20 })));
        cite!(["608.2c"]; case: kicked; assert_eq!((on_battlefield(&t, "Hill Giant"), on_battlefield(&t, "Grizzly Bears")), if kicked { (1, 0) } else { (0, 1) }));
        if kicked { assert_eq!(t.g.obj(giant).damage, 0, "the Giant untouched"); } else { assert_eq!(t.g.obj(bears).damage, 0, "the Bears untouched"); }
    }
}

// Rules: 608.2c, 702.33d
// Given: player 0 controls Serra Angel (flying) and player 1 Hill Giant; player 0 holds Breath of
// Darigaaz ("deals 1 damage to each creature without flying and each player. If this spell was
// kicked, it deals 4 damage … instead.").
// When: player 0 casts it unkicked; on another board, kicked.
// Expect: 1 to each player and the Giant (alive); kicked, 4 to each player and the Giant (dead);
// the Angel is dealt nothing either way.
#[test]
fn r608_2c_breath_of_darigaaz_kicked_deals_four_instead() {
    for kicked in [false, true] {
        let mut t = Board::new(2).battlefield(0, &["Serra Angel"]).battlefield(1, &["Hill Giant"]).hand(0, &["Breath of Darigaaz"]).fill(10).build();
        t.to_no_combat(0, Part::PrecombatMain);
        let (angel, giant) = (t.find_in_battlefield("Serra Angel"), t.find_in_battlefield("Hill Giant"));
        if kicked { cast_kicked(&mut t, "Breath of Darigaaz", true, "{3}{R}", "CCCR", vec![], None); }
        else { cast_kicked(&mut t, "Breath of Darigaaz", false, "{1}{R}", "CR", vec![], None); }
        let n = if kicked { 4 } else { 1 };
        cite!(["608.2c"]; case: kicked; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20 - n, 20 - n)));
        cite!(["608.2c"]; case: kicked; assert_eq!(on_battlefield(&t, "Hill Giant"), usize::from(!kicked)));
        if !kicked { assert_eq!(t.g.obj(giant).damage, 1); }
        cite!(["608.2c"]; case: kicked; assert_eq!(t.g.obj(angel).damage, 0));
    }
}

// Rules: 608.2c, 702.33d
// Given: player 0 holds Unstable Footing ("Damage can't be prevented this turn. If this spell was
// kicked, it deals 5 damage to target player or planeswalker.").
// When: player 0 casts it kicked at player 1.
// Expect: the spell deals the 5: player 1 at 15, player 0 at 20.
#[test]
fn r608_2c_unstable_footing_kicked_deals_its_five_to_its_target() {
    let mut t = Board::new(2).hand(0, &["Unstable Footing"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    cast_kicked(&mut t, "Unstable Footing", true, "{3}{R}{R}", "CCCRR", vec![vec![Target::Player(1)]], None);
    cite!(["608.2c"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 15)));
}

// Rules: 608.2c, 702.143a
// Given: player 0 controls Grizzly Bears, player 1 Hill Giant and Grizzly Bears; player 0 holds
// Delayed Blast Fireball ("deals 2 damage to each opponent and each creature they control. If this
// spell was cast from exile, it deals 5 damage … instead.").
// When: player 0 casts it from the hand.
// Expect: 2: player 1 at 18, their Bears die and their Giant is dealt 2; player 0 and their Bears
// are dealt nothing.
#[test]
fn r608_2c_delayed_blast_fireball_from_the_hand_deals_two_to_the_opponents_side_only() {
    let mut t = Board::new(2).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant", "Grizzly Bears"]).hand(0, &["Delayed Blast Fireball"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let own = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Grizzly Bears" && t.g.controller(**o) == 0).unwrap();
    let giant = t.find_in_battlefield("Hill Giant");
    cast_kicked(&mut t, "Delayed Blast Fireball", false, "{1}{R}{R}", "CRR", vec![], None);
    cite!(["608.2c"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 18)));
    cite!(["608.2c"]; assert_eq!((t.g.obj(giant).damage, t.g.obj(own).damage, t.g.obj(own).zone), (2, 0, Zone::Battlefield)));
    assert_eq!(on_battlefield(&t, "Grizzly Bears"), 1, "only player 0's Bears are left");
}

// Rules: 608.2c, 702.33d
// Given: player 1 controls a tapped Hill Giant and Grizzly Bears; player 0 holds Jet's
// Brainwashing ("Target creature can't block this turn. If this spell was kicked, gain control of
// that creature until end of turn, untap it, and it gains haste until end of turn. Create a Clue
// token.").
// When: player 0 casts it kicked at the Giant.
// Expect: "it" stays the target: player 0 controls the Giant, untapped, with haste; the Bears stay
// player 1's; player 0 gets a Clue.
#[test]
fn r608_2c_jets_brainwashing_kicked_untaps_its_target() {
    let mut t = Board::new(2).tapped(1, &["Hill Giant"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Jet's Brainwashing"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (giant, bears) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Grizzly Bears"));
    cast_kicked(&mut t, "Jet's Brainwashing", true, "{3}{R}", "CCCR", vec![vec![Target::Object(giant)]], None);
    cite!(["608.2c"]; assert_eq!((t.g.controller(giant), t.g.obj(giant).tapped, t.g.has(giant, "Haste")), (0, false, true)));
    cite!(["608.2c"]; assert_eq!((t.g.controller(bears), t.g.has(bears, "Haste")), (1, false)));
    assert_eq!(count(&t, &t.g.battlefield, "Clue"), 1);
}
