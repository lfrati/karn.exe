//! Review of "damage dealt to one is dealt to another instead" (306faf7) past the r614_9 check,
//! with the cards it runs that no test named, on their rulings. These tests check:
//! - Saving Grace's creature is fixed as its trigger resolves, and is kept after the Aura leaves.
//! - Gideon's Sacrifice does nothing once its creature is gone.
//! - Razia's 3 may come in parts, and the two targets are different creatures.
//! - Two Pariahs: the player picks one, and the damage isn't split.
//! - Treacherous Link and Pariah on one Giant each apply once to the same damage (614.5).
//! - A shield, or protection, on the creature that takes the damage prevents it, but not damage
//!   that can't be prevented.
//! - Deathtouch and lifelink stay with the damage's source.
//! - Veteran Bodyguard takes an unblocked creature's damage, not a blocked trampler's.
//! - Reverberation deals a sorcery's damage to its controller.
//! - Empyrial Archangel and Zhalfirin Crusader redirect as their text says.
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use game::operation::DamageOption;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Saving Grace", "Gideon's Sacrifice", "Razia, Boros Archangel", "Pariah", "Treacherous Link", "Mending Hands", "Silver Knight", "Raging Goblin",
        "Flaring Pain", "Vampire Nighthawk", "Veteran Bodyguard", "Colossal Dreadmaw", "Reverberation", "Lava Axe", "Empyrial Archangel", "Zhalfirin Crusader",
        "Grizzly Bears", "Craw Wurm", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn damage(t: &T, o: ObjId) -> i32 { t.g.obj(o).damage }

/// The index of the permanent's activated ability: its keywords come first.
fn activated(t: &T, source: ObjId) -> usize {
    (0..8).find(|i| !matches!(t.g.clone().act(0, Move::Activate { source, ability: *i, targets: vec![], paying: vec![] }),
        Err(e) if e.contains("not an activated ability"))).expect("an activated ability")
}

/// That player casts a spell from their hand, and it resolves.
fn cast(t: &mut T, p: usize, name: &str, cost: &str, pool: &str, targets: Vec<Tgt<'_>>) {
    t.mana(p, cost).cast(p, name, targets, mana_pool(pool)).unwrap();
    t.resolve();
}

// Rules: 614.9, 611.2c
// Given: player 0 controls Craw Wurm and Grizzly Bears and holds Saving Grace ("Flash / Enchant
// creature you control / When this Aura enters, all damage that would be dealt this turn to you
// and permanents you control is dealt to enchanted creature instead. / Enchanted creature gets
// +0/+3.").
// When: player 0 enchants the Wurm; the Aura is destroyed; Hill Giant deals 2 damage to player 0,
// then 1 to the Bears.
// Expect: both are dealt to the Wurm, the Aura gone (its ruling).
#[test]
fn r614_9_saving_grace_keeps_its_creature_after_the_aura_leaves() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Craw Wurm", "Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Saving Grace"]).build();
    let (wurm, bears, giant) = (t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    cast(&mut t, 0, "Saving Grace", "{1}{W}", "CW", vec![Tgt::Object(wurm)]);
    t.resolve();
    let grace = t.find_in_battlefield("Saving Grace");
    t.g.destroy(grace);
    t.g.damage(giant, Target::Player(0), 2);
    t.g.damage(giant, Target::Object(bears), 1);
    cite!(["614.9", "611.2c"]; assert_eq!((t.g.players[0].life, damage(&t, bears), damage(&t, wurm)), (20, 0, 3)));
}

// Rules: 614.9
// Given: player 0 controls Grizzly Bears and Craw Wurm and casts Gideon's Sacrifice ("Choose a
// creature or planeswalker you control. All damage that would be dealt this turn to you and
// permanents you control is dealt to the chosen permanent instead (if it's still on the
// battlefield).") choosing the Bears.
// When: Hill Giant deals 1 damage to player 0; the Bears are destroyed; it deals 2 to the Wurm.
// Expect: the 1 is dealt to the Bears; the 2, the Bears gone, to the Wurm (its ruling).
#[test]
fn r614_9_gideons_sacrifice_does_nothing_once_the_chosen_one_is_gone() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Craw Wurm"]).battlefield(1, &["Hill Giant"]).hand(0, &["Gideon's Sacrifice"]).build();
    let (bears, wurm, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{W}").cast(0, "Gideon's Sacrifice", vec![], mana_pool("W")).unwrap();
    if let Boundary::Question(0, _) = t.settle() { t.answer(0, Answer::Objects(vec![bears])).unwrap(); }
    t.resolve();
    t.g.damage(giant, Target::Player(0), 1);
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, bears)), (20, 1)));
    t.g.destroy(bears);
    t.g.damage(giant, Target::Object(wurm), 2);
    cite!(["614.9"]; assert_eq!(damage(&t, wurm), 2));
}

// Rules: 614.9, 615.7, 601.2c
// Given: player 0 controls Razia, Boros Archangel ("{T}: The next 3 damage that would be dealt to
// target creature you control this turn is dealt to another target creature instead.") and
// Craw Wurm; player 1 controls Hill Giant.
// When: Razia targets the Wurm twice, refused; then the Wurm and the Giant; Raging Goblin deals
// 2 to the Wurm, then 2 more.
// Expect: the first 2 and then 1 are dealt to the Giant, the last 1 to the Wurm (its ruling: the
// 3 need not be dealt at once).
#[test]
fn r615_7_razias_next_3_may_come_in_parts() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Razia, Boros Archangel", "Craw Wurm"]).battlefield(1, &["Hill Giant", "Raging Goblin"]).build();
    let (razia, wurm, giant, goblin) = (t.find_in_battlefield("Razia, Boros Archangel"), t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Raging Goblin"));
    let ability = activated(&t, razia);
    let activate = |targets: Vec<Vec<Target>>| Move::Activate { source: razia, ability, targets, paying: vec![] };
    cite!(["601.2c"]; refused("another target must differ from the preceding targets"): t.g.clone().act(0, activate(vec![vec![Target::Object(wurm)], vec![Target::Object(wurm)]])));
    t.g.act(0, activate(vec![vec![Target::Object(wurm)], vec![Target::Object(giant)]])).unwrap();
    t.resolve();
    t.g.damage(goblin, Target::Object(wurm), 2);
    cite!(["615.7"]; assert_eq!((damage(&t, wurm), damage(&t, giant)), (0, 2)));
    t.g.damage(goblin, Target::Object(wurm), 2);
    cite!(["615.7"]; assert_eq!((damage(&t, wurm), damage(&t, giant)), (1, 3)));
}

// Rules: 616.1, 614.9
// Given: player 0's two Pariahs ("All damage that would be dealt to you is dealt to enchanted
// creature instead.") enchant their Grizzly Bears and their Craw Wurm.
// When: Hill Giant deals 3 damage to player 0; player 0 chooses the Wurm's Pariah.
// Expect: player 0 is offered both; all 3 are dealt to the Wurm, none to the Bears (its ruling:
// not divided).
#[test]
fn r616_1_two_pariahs_the_player_picks_one() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Craw Wurm"]).battlefield(1, &["Hill Giant"]).hand(0, &["Pariah", "Pariah"]).build();
    let (bears, wurm, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Hill Giant"));
    for on_ in [bears, wurm] {
        let pariah = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == "Pariah").unwrap();
        t.mana(0, "{2}{W}");
        t.g.act(0, paid("CCW", Move::Cast { card: pariah, targets: vec![vec![Target::Object(on_)]] })).unwrap();
        t.resolve();
    }
    t.g.damage(giant, Target::Player(0), 3);
    let Some(Decision::Choose { player: 0, choice: Choice::DamageOrder { among, .. } }) = t.g.decision.clone() else { panic!("{:?}", t.g.decision) };
    cite!(["616.1"]; assert_eq!(among.iter().filter(|o| matches!(o, DamageOption::Redirect { .. })).count(), 2));
    let to_wurm = among.iter().find(|o| matches!(o, DamageOption::Redirect { onto: Target::Object(w), .. } if *w == wurm)).expect("the Wurm's Pariah").clone();
    t.answer(0, Answer::DamageOrder(to_wurm)).unwrap();
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, bears), damage(&t, wurm)), (20, 0, 3)));
}

// Rules: 614.5, 614.9
// Given: player 1's Pariah and player 0's Treacherous Link ("All damage that would be dealt to
// enchanted creature is dealt to its controller instead.") both enchant player 1's Hill Giant.
// When: Raging Goblin deals 2 damage to player 1; then 1 to the Giant.
// Expect: the 2 goes to the Giant, then back to player 1 by the Link, and Pariah has applied:
// player 1 loses 2; the 1 goes to player 1, then to the Giant by Pariah, and the Link has
// applied: the Giant is dealt 1.
#[test]
fn r614_5_pariah_and_treacherous_link_pointing_at_each_other() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(1, &["Hill Giant"]).hand(1, &["Pariah"]).battlefield(0, &["Raging Goblin"]).hand(0, &["Treacherous Link"]).build();
    let (giant, goblin) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Raging Goblin"));
    cast(&mut t, 1, "Pariah", "{2}{W}", "CCW", vec![Tgt::Object(giant)]);
    t.to_no_combat(0, Part::PrecombatMain);
    cast(&mut t, 0, "Treacherous Link", "{1}{B}", "CB", vec![Tgt::Object(giant)]);
    t.g.damage(goblin, Target::Player(1), 2);
    cite!(["614.5"]; assert_eq!((t.g.players[1].life, damage(&t, giant)), (18, 0)));
    t.g.damage(goblin, Target::Object(giant), 1);
    cite!(["614.5"]; assert_eq!((t.g.players[1].life, damage(&t, giant)), (18, 1)));
}

// Rules: 615.7, 702.16e, 615.12
// Given: player 0's Pariah enchants their Grizzly Bears, which a Mending Hands shield ("Prevent
// the next 4 damage that would be dealt to any target this turn.") protects; on a second board
// it enchants their Silver Knight (protection from red), and on a third Flaring Pain ("Damage
// can't be prevented this turn.") was cast too.
// When: Raging Goblin (red) deals 2 damage to player 0.
// Expect: it is redirected, then prevented by the shield, then by protection: player 0 at 20 and
// no damage; with Flaring Pain the Knight is dealt 2.
#[test]
fn r615_7_the_new_recipient_prevents_what_it_would() {
    for (case, knight, flaring) in [("a shield", false, false), ("protection", true, false), ("can't be prevented", true, true)] {
        let creature = if knight { "Silver Knight" } else { "Grizzly Bears" };
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &[creature]).battlefield(1, &["Raging Goblin"]).hand(0, &["Pariah", "Mending Hands", "Flaring Pain"]).build();
        let (on_, goblin) = (t.find_in_battlefield(creature), t.find_in_battlefield("Raging Goblin"));
        cast(&mut t, 0, "Pariah", "{2}{W}", "CCW", vec![Tgt::Object(on_)]);
        if !knight { cast(&mut t, 0, "Mending Hands", "{W}", "W", vec![Tgt::Object(on_)]); }
        if flaring { cast(&mut t, 0, "Flaring Pain", "{1}{R}", "CR", vec![]); }
        t.g.damage(goblin, Target::Player(0), 2);
        cite!(["615.7", "702.16e", "615.12"]; case: case; assert_eq!((t.g.players[0].life, damage(&t, on_)), (20, if flaring { 2 } else { 0 })));
    }
}

// Rules: 614.9, 702.2b, 702.15b
// Given: player 0's Pariah enchants their Craw Wurm; player 1 controls Vampire Nighthawk
// (2/3 flying, deathtouch, lifelink).
// When: the Nighthawk attacks player 0, unblocked.
// Expect: its combat damage is dealt to the Wurm from the Nighthawk (Pariah's ruling: still
// combat damage): deathtouch destroys the Wurm, player 0 stays at 20 and player 1 gains 2.
#[test]
fn r702_2b_deathtouch_and_lifelink_go_with_the_redirected_damage() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Craw Wurm"]).battlefield(1, &["Vampire Nighthawk"]).hand(0, &["Pariah"]).build();
    let (wurm, hawk) = (t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Vampire Nighthawk"));
    cast(&mut t, 0, "Pariah", "{2}{W}", "CCW", vec![Tgt::Object(wurm)]);
    t.to_no_combat(1, Part::PrecombatMain);
    for _ in 0..80 {
        match t.g.asked() {
            Some((1, Asked::Attackers(_))) => { t.g.act(1, Move::Attack(vec![(hawk, Target::Player(0))])).unwrap(); }
            Some((0, Asked::Blockers { .. })) => { t.g.act(0, Move::Block(vec![])).unwrap(); }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["702.2b"]; assert!(!t.g.battlefield.contains(&wurm)));
    cite!(["702.15b"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 22)));
}

// Rules: 614.9, 702.19c, 510.1c
// Given: it is player 1's turn; player 1 attacks player 0 with Colossal Dreadmaw (6/6 trample)
// and Grizzly Bears; player 0 controls Veteran Bodyguard ("As long as this creature is untapped,
// all damage that would be dealt to you by unblocked creatures is dealt to this creature
// instead.") and Hill Giant.
// When: the Giant blocks the Dreadmaw, which assigns 3 to it and 3 to player 0; the Bears are
// unblocked.
// Expect: the Bears' 2 is dealt to the Bodyguard; the Dreadmaw's trample 3 to player 0 (its
// ruling: it is blocked).
#[test]
fn r702_19c_veteran_bodyguard_takes_the_unblocked_not_the_trampler() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(1, &["Colossal Dreadmaw", "Grizzly Bears"]).battlefield(0, &["Veteran Bodyguard", "Hill Giant"]).build();
    let (maw, bears, guard, giant) = (t.find_in_battlefield("Colossal Dreadmaw"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Veteran Bodyguard"), t.find_in_battlefield("Hill Giant"));
    for _ in 0..80 {
        match t.g.asked() {
            Some((1, Asked::Attackers(_))) => { t.g.act(1, Move::Attack(vec![(maw, Target::Player(0)), (bears, Target::Player(0))])).unwrap(); }
            Some((0, Asked::Blockers { .. })) => { t.g.act(0, Move::Block(vec![(giant, maw)])).unwrap(); }
            Some((1, Asked::Divide { .. })) => { t.g.act(1, Move::Divide(vec![(Target::Object(giant), 3), (Target::Player(0), 3)])).unwrap(); }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["702.19c", "614.9"]; assert_eq!((t.g.players[0].life, damage(&t, guard)), (17, 2)));
}

// Rules: 614.9, 120.3
// Given: it is player 1's turn; player 1 casts Lava Axe ("Lava Axe deals 5 damage to target player
// or planeswalker.") at player 0; player 0 holds Reverberation ("All damage that would be dealt
// this turn by target sorcery spell is dealt to that spell's controller instead.").
// When: player 0 casts Reverberation on the Axe.
// Expect: player 1 is dealt the 5; player 0 at 20.
#[test]
fn r614_9_reverberation_deals_the_sorcerys_damage_to_its_controller() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).hand(1, &["Lava Axe"]).hand(0, &["Reverberation"]).build();
    t.mana(1, "{4}{R}").cast(1, "Lava Axe", vec![player(0)], mana_pool("CCCCR")).unwrap();
    let axe = *t.g.stack.last().unwrap();
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{2}{U}{U}").cast(0, "Reverberation", vec![Tgt::Object(axe)], mana_pool("CCUU")).unwrap();
    t.resolve();
    cite!(["614.9", "120.3"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 15)));
}

// Rules: 614.9, 615.7
// Given: player 0 controls Empyrial Archangel ("All damage that would be dealt to you is dealt
// to this creature instead.") and Zhalfirin Crusader ("{1}{W}: The next 1 damage that would be
// dealt to this creature this turn is dealt to any target instead.").
// When: Hill Giant deals 3 damage to player 0; the Crusader is activated at player 1 and the
// Giant deals 2 to it.
// Expect: the Archangel is dealt the 3; of the 2, 1 is dealt to player 1 and 1 to the Crusader.
#[test]
fn r614_9_empyrial_archangel_and_zhalfirin_crusader() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Empyrial Archangel", "Zhalfirin Crusader"]).battlefield(1, &["Hill Giant"]).build();
    let (angel, crusader, giant) = (t.find_in_battlefield("Empyrial Archangel"), t.find_in_battlefield("Zhalfirin Crusader"), t.find_in_battlefield("Hill Giant"));
    t.g.damage(giant, Target::Player(0), 3);
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, angel)), (20, 3)));
    let ability = activated(&t, crusader);
    t.mana(0, "{1}{W}").activate(0, "Zhalfirin Crusader", ability, vec![player(1)], mana_pool("CW")).unwrap();
    t.resolve();
    t.g.damage(giant, Target::Object(crusader), 2);
    cite!(["615.7"]; assert_eq!((t.g.players[1].life, damage(&t, crusader)), (19, 1)));
}
