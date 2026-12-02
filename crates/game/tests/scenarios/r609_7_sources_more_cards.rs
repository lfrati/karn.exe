//! Ten more cards of "sources" (de45f2b) that no test named: preventions by a source's type,
//! color, controller and creature type, and triggers on a source dealing damage, read by who
//! controls the source and what it damaged. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Argothian Treefolk", "Energy Field", "Belltower Sphinx", "Nested Ghoul", "Niv-Mizzet, Visionary", "Chandra's Pyreling", "Repel the Abominable",
        "Lithomancer's Focus", "Prismatic Ward", "Rod of Ruin", "Shock", "Prey Upon", "Elite Vanguard", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
/// Player `p` casts Shock at `target`; everything resolves.
fn shock(t: &mut T, p: usize, target: Target) {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == "Shock").expect("a Shock");
    t.mana(p, "{R}");
    t.g.act(p, paid("R", Move::Cast { card, targets: vec![vec![target]] })).unwrap();
    drive(t);
}
/// Player `p` deals 1 damage to `target` with their Rod of Ruin, an artifact; it resolves.
fn rod(t: &mut T, p: usize, target: Target) {
    let rod = t.g.battlefield.iter().copied().find(|o| t.g.obj(*o).chars.name == "Rod of Ruin" && t.g.controller(*o) == p).expect("a Rod of Ruin");
    t.mana(p, "{3}");
    t.g.act(p, paid("CCC", Move::Activate { source: rod, ability: 0, targets: vec![vec![target]], paying: vec![] })).unwrap();
    drive(t);
}
fn named(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.contains(name) && t.g.controller(**o) == p).count() }

// Rules: 615.1, 609.7
// Given: player 0 controls Argothian Treefolk ("Prevent all damage that would be dealt to this
// creature by artifact sources."), and on another board Grizzly Bears given Lithomancer's Focus
// ("Prevent all damage ... this turn by colorless sources."); each player 0's Rod of Ruin.
// When: the Rod deals 1, then Shock deals 2.
// Expect: the Rod's 1 is prevented, the Shock's 2 dealt, on each.
#[test]
fn r609_7_damage_from_an_artifact_or_colorless_source_is_prevented() {
    for (creature, focus) in [("Argothian Treefolk", false), ("Grizzly Bears", true)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &[creature, "Rod of Ruin"]).hand(0, &["Shock", "Lithomancer's Focus"]).build();
        let c = t.find_in_battlefield(creature);
        if focus { t.mana(0, "{W}").cast(0, "Lithomancer's Focus", vec![Tgt::Object(c)], mana_pool("W")).unwrap(); drive(&mut t); }
        rod(&mut t, 0, Target::Object(c));
        cite!(["615.1", "609.7"]; case: creature; assert_eq!(t.g.obj(c).damage, 0));
        shock(&mut t, 0, Target::Object(c));
        cite!(["615.1"]; case: creature; assert_eq!(t.g.obj(c).damage, 2));
    }
}

// Rules: 615.1, 609.7, 603.2
// Given: player 0 controls Energy Field ("Prevent all damage that would be dealt to you by sources
// you don't control. When a card is put into your graveyard from anywhere, sacrifice this
// enchantment."); each player holds Shock.
// When: player 1 Shocks player 0; then player 0 Shocks themselves.
// Expect: player 1's 2 is prevented, and their Shock going to their own graveyard is not player
// 0's: the Field stays. Player 0's own source is dealt (18), and their Shock going to their
// graveyard sacrifices the Field.
#[test]
fn r609_7_energy_field_prevents_only_sources_you_dont_control() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Energy Field"]).hand(0, &["Shock"]).hand(1, &["Shock"]).build();
    t.g.act(0, Move::Pass).unwrap();
    shock(&mut t, 1, Target::Player(0));
    cite!(["615.1"]; assert_eq!((t.g.players[0].life, named(&t, 0, "Energy Field")), (20, 1)));
    shock(&mut t, 0, Target::Player(0));
    cite!(["609.7", "603.2"]; assert_eq!((t.g.players[0].life, named(&t, 0, "Energy Field")), (18, 0)));
}

// Rules: 609.7, 603.2
// Given: player 0 controls Belltower Sphinx ("Whenever a source deals damage to this creature,
// that source's controller mills that many cards.") and Rod of Ruin; player 1 holds Shock.
// When: player 1 Shocks the Sphinx; player 0's Rod deals it 1.
// Expect: player 1 mills two, then player 0 mills one.
#[test]
fn r609_7_belltower_sphinx_mills_the_sources_controller() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Belltower Sphinx", "Rod of Ruin"]).hand(1, &["Shock"]).build();
    let sphinx = t.find_in_battlefield("Belltower Sphinx");
    t.g.act(0, Move::Pass).unwrap();
    shock(&mut t, 1, Target::Object(sphinx));
    cite!(["609.7"]; assert_eq!((t.g.players[0].library.len(), t.g.players[1].library.len()), (5, 3)));
    rod(&mut t, 0, Target::Object(sphinx));
    cite!(["609.7"]; assert_eq!((t.g.players[0].library.len(), t.g.players[1].library.len()), (4, 3)));
}

// Rules: 603.2, 603.10a
// Given: player 0 controls Nested Ghoul (4/2; "Whenever a source deals damage to this creature,
// create a 2/2 black Phyrexian Zombie creature token.") and Rod of Ruin, and holds Shock.
// When: the Rod deals it 1, then Shock deals it 2.
// Expect: a Zombie for each; the Shock is lethal, and the Ghoul's trigger still fires: two Zombies.
#[test]
fn r603_10a_nested_ghoul_makes_a_zombie_for_each_damage_even_lethal() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Nested Ghoul", "Rod of Ruin"]).hand(0, &["Shock"]).build();
    let ghoul = t.find_in_battlefield("Nested Ghoul");
    rod(&mut t, 0, Target::Object(ghoul));
    cite!(["603.2"]; assert_eq!(named(&t, 0, "Phyrexian Zombie"), 1));
    shock(&mut t, 0, Target::Object(ghoul));
    cite!(["603.10a"]; assert_eq!((named(&t, 0, "Phyrexian Zombie"), named(&t, 0, "Nested Ghoul")), (2, 0)));
}

// Rules: 609.7, 603.2, 120.2b
// Given: player 0 controls Niv-Mizzet, Visionary, Chandra's Pyreling and Rod of Ruin, and holds
// two Shocks; player 1 controls Grizzly Bears.
// When: player 0 Shocks the Bears, then player 1, then the Rod deals player 1 1.
// Expect: noncombat damage to an opponent: two cards, then one; nothing for the Bears. The
// Pyreling gets +1/+0 and double strike from each hit on player 1: 3/3 with double strike.
#[test]
fn r120_2b_noncombat_damage_to_an_opponent_draws_and_pumps() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Niv-Mizzet, Visionary", "Chandra's Pyreling", "Rod of Ruin"])
        .battlefield(1, &["Grizzly Bears"]).hand(0, &["Shock", "Shock"]).build();
    let (bears, pyreling) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Chandra's Pyreling"));
    let hand = t.g.players[0].hand.len();
    shock(&mut t, 0, Target::Object(bears));
    cite!(["603.2"]; assert_eq!((t.g.players[0].hand.len(), t.g.power(pyreling)), (hand - 1, Some(1))));
    shock(&mut t, 0, Target::Player(1));
    cite!(["120.2b"]; assert_eq!(t.g.players[0].hand.len(), hand - 2 + 2));
    rod(&mut t, 0, Target::Player(1));
    cite!(["120.2b"]; assert_eq!(t.g.players[0].hand.len(), hand + 1));
    cite!(["603.2"]; assert_eq!((t.g.power(pyreling), t.g.has(pyreling, "Double strike")), (Some(3), true)));
    t.expect().rules(["120.2b"]).life(1, 17).check();
}

// Rules: 615.1, 609.7, 701.14
// Given: player 0 controls Elite Vanguard (a Human, 2/1) and holds Repel the Abominable ("Prevent
// all damage that would be dealt this turn by non-Human sources.") and Prey Upon; player 1
// controls Grizzly Bears (a Bear).
// When: player 0 casts Repel, then Prey Upon: the Vanguard fights the Bears.
// Expect: the Bears' damage is prevented, the Vanguard's dealt: the Bears die, the Vanguard is
// undamaged.
#[test]
fn r609_7_repel_the_abominable_prevents_only_non_human_sources() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Elite Vanguard"]).battlefield(1, &["Grizzly Bears"])
        .hand(0, &["Repel the Abominable", "Prey Upon"]).build();
    let (vanguard, bears) = (t.find_in_battlefield("Elite Vanguard"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{1}{W}").cast(0, "Repel the Abominable", vec![], mana_pool("CW")).unwrap();
    drive(&mut t);
    t.mana(0, "{G}").cast(0, "Prey Upon", vec![Tgt::Object(vanguard), Tgt::Object(bears)], mana_pool("G")).unwrap();
    drive(&mut t);
    cite!(["615.1", "609.7"]; assert_eq!((t.g.obj(vanguard).damage, t.g.battlefield.contains(&vanguard), t.g.battlefield.contains(&bears)), (0, true, false)));
}

// Rules: 615.1, 105.2
// Given: player 0 controls Grizzly Bears and Rod of Ruin, and holds Prismatic Ward and Shock.
// When: player 0 casts Prismatic Ward on the Bears, choosing red; then Shock and the Rod each hit
// the Bears.
// Expect: the red Shock is prevented; the colorless Rod's 1 is dealt.
#[test]
fn r105_2_prismatic_ward_prevents_sources_of_the_chosen_color() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Rod of Ruin"]).hand(0, &["Prismatic Ward", "Shock"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{1}{W}").cast(0, "Prismatic Ward", vec![Tgt::Object(bears)], mana_pool("CW")).unwrap();
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(p, Asked::Value { options, .. }) => {
                let red = options.iter().find(|c| format!("{c:?}").contains("Red")).expect("red is offered").clone();
                t.answer(p, Answer::Value(red)).unwrap();
            }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    shock(&mut t, 0, Target::Object(bears));
    cite!(["615.1", "105.2"]; assert_eq!(t.g.obj(bears).damage, 0));
    rod(&mut t, 0, Target::Object(bears));
    cite!(["615.1"]; assert_eq!(t.g.obj(bears).damage, 1));
}
