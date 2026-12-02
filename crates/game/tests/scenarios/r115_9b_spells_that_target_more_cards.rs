//! Ten more cards of "spells that target" (72c5963) that no test named: heroic triggers that
//! reach opponents and other creatures, cost changes by who casts a spell at the creature, a
//! counter of a spell by what it targets, an opponent's spell that targets you, and an Aura
//! spell against another spell. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Agent of the Fates", "Akroan Conscriptor", "Boreal Elemental", "Elderwood Scion", "Spellwild Ouphe", "Mistfolk", "Dawn Charm", "Reparations",
        "Druid of Horns", "Tormented Hero", "Rancor", "Giant Growth", "Shock", "Doom Blade", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Settles, answering a may with yes, a sacrifice or choice with the first offered, and an order
/// of cards or abilities as given; targets go to `targets`, which panics for none.
fn drive(t: &mut T, targets: &mut dyn FnMut(&mut T, usize)) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Question(p, Asked::Targets { .. }) => targets(t, p),
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
fn no_targets(_: &mut T, p: usize) { panic!("player {p} asked for targets") }
fn on_battlefield(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with(name) && t.g.controller(**o) == p).count() }

// Rules: 603.2, 701.21a
// Given: player 0 controls Agent of the Fates and Grizzly Bears; player 1 controls Hill Giant.
// When: player 0 casts Giant Growth at the Bears, then at the Agent.
// Expect: at the Bears, nothing; at the Agent, player 1 sacrifices the Giant, and player 0's
// creatures stay.
#[test]
fn r603_2_agent_of_the_fates_makes_each_opponent_sacrifice() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Agent of the Fates", "Grizzly Bears"]).battlefield(1, &["Hill Giant"])
        .hand(0, &["Giant Growth", "Giant Growth"]).build();
    let (agent, bears) = (t.find_in_battlefield("Agent of the Fates"), t.find_in_battlefield("Grizzly Bears"));
    for (on, giant) in [(bears, 1), (agent, 0)] {
        let card = *t.g.players[0].hand.first().unwrap();
        t.mana(0, "{G}");
        t.g.act(0, paid("G", Move::Cast { card, targets: vec![vec![Target::Object(on)]] })).unwrap();
        drive(&mut t, &mut no_targets);
        cite!(["603.2", "701.21a"]; case: giant; assert_eq!(on_battlefield(&t, 1, "Hill Giant"), giant));
    }
    assert_eq!((on_battlefield(&t, 0, "Agent of the Fates"), on_battlefield(&t, 0, "Grizzly Bears")), (1, 1));
}

// Rules: 603.2, 115.1, 702.10
// Given: player 0 controls Akroan Conscriptor; player 1 controls a tapped Hill Giant.
// When: player 0 casts Giant Growth at the Conscriptor; its trigger targets the Giant.
// Expect: the Conscriptor itself is not "another" target; player 0 controls the Giant, untapped and
// with haste, until the turn ends, when player 1 controls it again.
#[test]
fn r603_2_akroan_conscriptor_takes_another_creature_until_end_of_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Akroan Conscriptor"]).tapped(1, &["Hill Giant"]).hand(0, &["Giant Growth"]).build();
    let (conscriptor, giant) = (t.find_in_battlefield("Akroan Conscriptor"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(conscriptor)], mana_pool("G")).unwrap();
    drive(&mut t, &mut |t, p| {
        cite!(["115.1"]; refused("the target says \"another\""): t.g.clone().act(p, Move::ChooseTargets(vec![vec![Target::Object(conscriptor)]])));
        t.g.act(p, Move::ChooseTargets(vec![vec![Target::Object(giant)]])).unwrap();
    });
    cite!(["603.2"]; assert_eq!((t.g.controller(giant), t.g.obj(giant).tapped, t.g.has(giant, "Haste")), (0, false, true)));
    t.to_no_combat(1, Part::Upkeep);
    cite!(["514.2"]; assert_eq!(t.g.controller(giant), 1));
}

// Rules: 601.2f, 118.7
// Given: player 1 controls Boreal Elemental; player 0 controls Elderwood Scion and Spellwild
// Ouphe; player 0 holds two Shocks and Doom Blade, player 1 Giant Growth.
// When: player 0 casts Shock at the Boreal Elemental, Doom Blade at their own Scion, Shock at the
// Ouphe; player 1, on their turn, Giant Growth at the Boreal Elemental.
// Expect: costs by who casts: Shock at the opponent's Boreal Elemental costs {2}{R} ({R} alone is
// refused); Doom Blade at player 0's own Scion costs {B}, its {1} reduced; Shock at the Ouphe
// stays {R}, no generic mana to reduce; player 1's own Giant Growth costs {G}.
#[test]
fn r601_2f_costs_change_by_who_casts_a_spell_at_the_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Boreal Elemental"]).battlefield(0, &["Elderwood Scion", "Spellwild Ouphe"])
        .hand(0, &["Shock", "Doom Blade", "Shock"]).hand(1, &["Giant Growth"]).build();
    let (boreal, scion, ouphe) = (t.find_in_battlefield("Boreal Elemental"), t.find_in_battlefield("Elderwood Scion"), t.find_in_battlefield("Spellwild Ouphe"));
    let shocks: Vec<ObjId> = t.g.players[0].hand.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Shock").collect();
    t.mana(0, "{R}");
    cite!(["601.2f"]; refused("does not pay that cost"): t.g.clone().act(0, paid("R", Move::Cast { card: shocks[0], targets: vec![vec![Target::Object(boreal)]] })));
    t.mana(0, "{2}");
    cite!(["601.2f"]; ok: t.g.act(0, paid("CCR", Move::Cast { card: shocks[0], targets: vec![vec![Target::Object(boreal)]] })));
    t.resolve();
    assert_eq!(t.g.obj(boreal).damage, 2);
    t.mana(0, "{B}");
    let blade = t.find_in(0, Zone::Hand, "Doom Blade");
    cite!(["601.2f"]; ok: t.g.act(0, paid("B", Move::Cast { card: blade, targets: vec![vec![Target::Object(scion)]] })));
    t.resolve();
    cite!(["601.2f"]; assert!(!t.g.battlefield.contains(&scion)));
    // the Ouphe: any player's spell at it costs {2} less, and Shock has no generic mana to lose
    t.mana(0, "{R}");
    cite!(["601.2f"]; ok: t.g.act(0, paid("R", Move::Cast { card: shocks[1], targets: vec![vec![Target::Object(ouphe)]] })));
    t.resolve();
    // player 1's own spell at their Boreal Elemental costs no more
    t.to_no_combat(1, Part::PrecombatMain);
    t.mana(1, "{G}");
    cite!(["601.2f"]; ok: t.cast(1, "Giant Growth", vec![Tgt::Object(boreal)], mana_pool("G")));
}

// Rules: 115.1, 701.6
// Given: player 0 controls Mistfolk ("{U}: Counter target spell that targets this creature.") and
// holds Dawn Charm; player 1 holds two Shocks.
// When: player 1 Shocks player 0, then the Mistfolk.
// Expect: Mistfolk can't target the Shock at player 0, Dawn Charm's third mode ("Counter target
// spell that targets you") counters it; Mistfolk counters the Shock at itself. Player 0 at 20,
// the Mistfolk undamaged.
#[test]
fn r115_1_a_spell_is_countered_by_what_it_targets() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Mistfolk"]).hand(0, &["Dawn Charm"]).hand(1, &["Shock", "Shock"]).build();
    let mistfolk = t.find_in_battlefield("Mistfolk");
    let shocks: Vec<ObjId> = t.g.players[1].hand.clone();
    t.mana(1, "{R}");
    t.g.act(1, paid("R", Move::Cast { card: shocks[0], targets: vec![vec![Target::Player(0)]] })).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let spell = *t.g.stack.last().unwrap();
    t.mana(0, "{U}");
    cite!(["115.1"]; refused("doesn't match the target's description"): t.g.clone().act(0, paid("U", Move::Activate { source: mistfolk, ability: 0, targets: vec![vec![Target::Object(spell)]], paying: vec![] })));
    let charm = t.find_in(0, Zone::Hand, "Dawn Charm");
    t.mana(0, "{1}{W}");
    t.g.act(0, paid("CW", Move::Modes(vec![2], Box::new(Move::Cast { card: charm, targets: vec![vec![Target::Object(spell)]] })))).unwrap();
    drive(&mut t, &mut no_targets);
    cite!(["701.6"]; assert_eq!(t.g.players[0].life, 20));
    t.mana(1, "{R}");
    t.g.act(1, paid("R", Move::Cast { card: shocks[1], targets: vec![vec![Target::Object(mistfolk)]] })).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let spell = *t.g.stack.last().unwrap();
    t.mana(0, "{U}");
    t.g.act(0, paid("U", Move::Activate { source: mistfolk, ability: 0, targets: vec![vec![Target::Object(spell)]], paying: vec![] })).unwrap();
    drive(&mut t, &mut no_targets);
    cite!(["701.6"]; assert_eq!((t.g.obj(mistfolk).damage, t.g.battlefield.contains(&mistfolk)), (0, true)));
    t.expect().rules(["701.6"]).zone(1, Zone::Graveyard, &["Shock", "Shock"]).zone(0, Zone::Graveyard, &["Dawn Charm"]).check();
}

// Rules: 603.2
// Given: player 0 controls Reparations ("Whenever an opponent casts a spell that targets you or a
// creature you control, you may draw a card.") and Hill Giant; player 1 holds three Shocks;
// player 0 holds Giant Growth.
// When: player 1 Shocks player 0, themselves, and the Giant; player 0, on their turn, casts Giant
// Growth at the Giant.
// Expect: two draws, for the Shocks at player 0 and at the Giant; none for the Shock at player 1
// or for player 0's own spell.
#[test]
fn r603_2_reparations_draws_for_an_opponents_spell_at_you_or_your_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).active(1).battlefield(0, &["Reparations", "Hill Giant"]).hand(0, &["Giant Growth"])
        .hand(1, &["Shock", "Shock", "Shock"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    let hand = t.g.players[0].hand.len();
    for target in [Target::Player(0), Target::Player(1), Target::Object(giant)] {
        let card = *t.g.players[1].hand.first().unwrap();
        t.mana(1, "{R}");
        t.g.act(1, paid("R", Move::Cast { card, targets: vec![vec![target]] })).unwrap();
        drive(&mut t, &mut no_targets);
    }
    cite!(["603.2"]; assert_eq!(t.g.players[0].hand.len(), hand + 2));
    t.to_no_combat(0, Part::PrecombatMain);
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(giant)], mana_pool("G")).unwrap();
    drive(&mut t, &mut no_targets);
    cite!(["603.2"]; assert_eq!(t.g.players[0].hand.len(), hand - 1));
}

// Rules: 603.2, 303.4
// Given: player 0 controls Druid of Horns and Grizzly Bears, and holds Rancor and Giant Growth.
// When: player 0 casts Giant Growth at the Druid, Rancor at the Bears, then Rancor at the Druid.
// Expect: only the Aura spell at the Druid makes a 3/3 Beast: one Beast.
#[test]
fn r603_2_druid_of_horns_counts_only_an_aura_spell_at_it() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Druid of Horns", "Grizzly Bears"]).hand(0, &["Giant Growth", "Rancor"]).build();
    let (druid, bears) = (t.find_in_battlefield("Druid of Horns"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(druid)], mana_pool("G")).unwrap();
    drive(&mut t, &mut no_targets);
    t.mana(0, "{G}").cast(0, "Rancor", vec![Tgt::Object(bears)], mana_pool("G")).unwrap();
    drive(&mut t, &mut no_targets);
    cite!(["603.2"]; assert_eq!(on_battlefield(&t, 0, "Beast"), 0));
    t.expect().rules(["303.4"]).pt("Grizzly Bears", 4, 2).check();
    let mut t2 = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Druid of Horns"]).hand(0, &["Rancor"]).build();
    let druid = t2.find_in_battlefield("Druid of Horns");
    t2.mana(0, "{G}").cast(0, "Rancor", vec![Tgt::Object(druid)], mana_pool("G")).unwrap();
    drive(&mut t2, &mut no_targets);
    cite!(["603.2"]; assert_eq!(on_battlefield(&t2, 0, "Beast"), 1));
    t2.expect().rules(["303.4"]).pt("Beast Token", 3, 3).pt("Druid of Horns", 4, 3).check();
}

// Rules: 603.2, 119.3
// Given: three players; player 0 controls Tormented Hero.
// When: player 0 casts Giant Growth at it.
// Expect: each opponent loses 1, and player 0 gains the 2 lost: 22, 19, 19.
#[test]
fn r603_2_tormented_hero_gains_what_each_opponent_lost() {
    let mut t = Board::new(3).fill(5).at(Part::PrecombatMain).battlefield(0, &["Tormented Hero"]).hand(0, &["Giant Growth"]).build();
    let hero = t.find_in_battlefield("Tormented Hero");
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(hero)], mana_pool("G")).unwrap();
    drive(&mut t, &mut no_targets);
    t.expect().rules(["603.2", "119.3"]).life(0, 22).life(1, 19).life(2, 19).check();
}
