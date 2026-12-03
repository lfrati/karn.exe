//! More of "damage dealt to one is dealt to another instead" (306faf7), past
//! r614_9_redirection_review, with the cards it runs that no test named, on their rulings:
//! - Protector of the Crown keeps its controller the monarch, the combat damage taken by it.
//! - Ward of Piety's damage redirected to a player is still combat damage by its source, and
//!   Slith Firewalker gets its counter.
//! - Pariah's Shield unattached redirects nothing.
//! - Nomads en-Kor may target itself and stacks its next 1s.
//! - Turn the Tables does nothing once its creature is gone.
//! - Weathered Bodyguards takes no noncombat damage.
//! - The shields of this creature or of the enchanted one (Ursine Fylgja, Fylgja, Ethereal
//!   Champion) prevent 1 per activation and cost what they say.
//! - Shimian Night Stalker targets only an attacking creature.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Protector of the Crown", "Ward of Piety", "Slith Firewalker", "Pariah's Shield", "Nomads en-Kor", "Turn the Tables", "Weathered Bodyguards",
        "Ursine Fylgja", "Fylgja", "Ethereal Champion", "Shimian Night Stalker", "Prodigal Sorcerer", "Grizzly Bears", "Hill Giant", "Craw Wurm", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn damage(t: &T, o: ObjId) -> i32 { t.g.obj(o).damage }

/// The index of the permanent's first activated ability: its keywords and other abilities
/// come first.
fn activated(t: &T, source: ObjId) -> usize {
    (0..8).find(|i| !matches!(t.g.clone().act(0, Move::Activate { source, ability: *i, targets: vec![], paying: vec![] }),
        Err(e) if e.contains("not an activated ability"))).expect("an activated ability")
}

/// Player `p` activates `source`'s first activated ability with this mana and these targets.
fn activate(t: &mut T, p: usize, source: ObjId, targets: Vec<Vec<Target>>, mana: &str) {
    let ability = activated(t, source);
    t.g.players[p].pool = mana_pool(mana);
    t.g.act(p, Move::Paying(mana_pool(mana), Box::new(Move::Activate { source, ability, targets, paying: vec![] }))).unwrap();
    t.resolve();
}

/// Player 1 attacks player 0 with `attackers`; once player 0 has priority in the declare
/// attackers step, `act` runs; player 0 then blocks with `blocks`; play passes to player 1's
/// postcombat main phase.
fn combat(t: &mut T, attackers: &[ObjId], blocks: Vec<(ObjId, ObjId)>, act: impl FnOnce(&mut T)) {
    let (mut act, mut blocks) = (Some(act), Some(blocks));
    for _ in 0..100 {
        match t.g.asked() {
            Some((1, Asked::Attackers(_))) => { t.g.act(1, Move::Attack(attackers.iter().map(|a| (*a, Target::Player(0))).collect())).unwrap(); }
            Some((0, Asked::Blockers { .. })) => { t.g.act(0, Move::Block(blocks.take().unwrap_or_default())).unwrap(); }
            Some((0, Asked::Priority)) if t.g.part == Part::DeclareAttackers && t.g.stack.is_empty() && act.is_some() => { (act.take().unwrap())(t); }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain && t.g.active == 1 => return,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("combat never ended");
}

// Rules: 614.9, 725.2
// Given: player 0 casts Protector of the Crown ("When this creature enters, you become the
// monarch. / All damage that would be dealt to you is dealt to this creature instead.").
// When: on player 1's turn, Grizzly Bears attacks player 0, unblocked.
// Expect: player 0 is the monarch; the 2 combat damage is dealt to the Protector, none to the
// monarch, so player 1 doesn't become the monarch.
#[test]
fn r725_2_protector_of_the_crown_keeps_the_monarchy() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Protector of the Crown"]).battlefield(1, &["Grizzly Bears"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{5}{W}").cast(0, "Protector of the Crown", vec![], mana_pool("CCCCCW")).unwrap();
    t.resolve();
    let protector = t.find_in_battlefield("Protector of the Crown");
    cite!(["725.2"]; assert_eq!(t.g.monarch, Some(0)));
    t.to_no_combat(1, Part::PrecombatMain);
    combat(&mut t, &[bears], vec![], |_| {});
    cite!(["614.9", "725.2"]; assert_eq!((t.g.players[0].life, damage(&t, protector), t.g.monarch), (20, 2, Some(0))));
}

// Rules: 614.9, 510.2, 603.2
// Given: player 0's Ward of Piety ("{1}{W}: The next 1 damage that would be dealt to enchanted
// creature this turn is dealt to any target instead.") enchants their Ornithopter (0/2); player
// 1 controls Slith Firewalker (1/1 haste; "Whenever this creature deals combat damage to a
// player, put a +1/+1 counter on it.").
// When: the Firewalker attacks; player 0 activates the Ward at player 1 and blocks with the
// Ornithopter.
// Expect: the 1 is dealt to player 1, still combat damage by the Firewalker (its ruling): it
// gets a +1/+1 counter; the Ornithopter is undamaged.
#[test]
fn r614_9_ward_of_piety_redirected_combat_damage_is_still_combat_damage() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Ornithopter"]).hand(0, &["Ward of Piety"]).battlefield(1, &["Slith Firewalker"]).build();
    let (thopter, slith) = (t.find_in_battlefield("Ornithopter"), t.find_in_battlefield("Slith Firewalker"));
    t.mana(0, "{1}{W}").cast(0, "Ward of Piety", vec![Tgt::Object(thopter)], mana_pool("CW")).unwrap();
    t.resolve();
    let ward = t.find_in_battlefield("Ward of Piety");
    t.to_no_combat(1, Part::PrecombatMain);
    combat(&mut t, &[slith], vec![(thopter, slith)], |t| activate(t, 0, ward, vec![vec![Target::Player(1)]], "CW"));
    cite!(["614.9", "510.2"]; assert_eq!((t.g.players[1].life, damage(&t, thopter)), (19, 0)));
    cite!(["603.2"]; assert_eq!(t.g.obj(slith).counters.get("+1/+1").copied(), Some(1)));
}

// Rules: 614.9, 301.5c
// Given: player 0 controls Pariah's Shield ("All damage that would be dealt to you is dealt to
// equipped creature instead. / Equip {3}") and Grizzly Bears.
// When: Hill Giant deals 1 damage to player 0; the Shield is equipped to the Bears; the Giant
// deals 1 more.
// Expect: unattached it redirects nothing (its ruling): player 0 at 19; then the Bears are dealt
// the 1.
#[test]
fn r614_9_pariahs_shield_unattached_redirects_nothing() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Pariah's Shield", "Grizzly Bears"]).battlefield(1, &["Hill Giant"]).build();
    let (shield, bears, giant) = (t.find_in_battlefield("Pariah's Shield"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.g.damage(giant, Target::Player(0), 1);
    cite!(["614.9"]; assert_eq!(t.g.players[0].life, 19));
    activate(&mut t, 0, shield, vec![vec![Target::Object(bears)]], "CCC");
    t.g.damage(giant, Target::Player(0), 1);
    cite!(["614.9", "301.5c"]; assert_eq!((t.g.players[0].life, damage(&t, bears)), (19, 1)));
}

// Rules: 614.9, 615.7, 616.1
// Given: player 0 controls Nomads en-Kor ("{0}: The next 1 damage that would be dealt to this
// creature this turn is dealt to target creature you control instead.") and Craw Wurm.
// When: player 0 targets the Nomads themselves; then activates it twice at the Wurm; Hill Giant
// deals 3 damage to the Nomads, player 0 ordering the two shields.
// Expect: the Nomads may be the target (its ruling); 2 is dealt to the Wurm, the third 1 to the
// Nomads.
#[test]
fn r615_7_nomads_en_kor_stacks_its_next_1s() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Nomads en-Kor", "Craw Wurm"]).battlefield(1, &["Hill Giant"]).build();
    let (nomads, wurm, giant) = (t.find_in_battlefield("Nomads en-Kor"), t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Hill Giant"));
    let ability = activated(&t, nomads);
    cite!(["115.1"]; ok: t.g.clone().act(0, Move::Activate { source: nomads, ability, targets: vec![vec![Target::Object(nomads)]], paying: vec![] }));
    activate(&mut t, 0, nomads, vec![vec![Target::Object(wurm)]], "");
    activate(&mut t, 0, nomads, vec![vec![Target::Object(wurm)]], "");
    t.g.damage(giant, Target::Object(nomads), 3);
    // The two shields apply one at a time, player 0 choosing which first, each time one applies.
    let mut asked = 0;
    while let Some(Decision::Choose { player: 0, choice: Choice::DamageOrder { among, .. } }) = t.g.decision.clone() {
        asked += 1;
        t.answer(0, Answer::DamageOrder(among[0].clone())).unwrap();
    }
    cite!(["616.1"]; assert!(asked >= 1, "{:?}", t.g.decision));
    cite!(["615.7", "614.9"]; assert_eq!((damage(&t, wurm), damage(&t, nomads)), (2, 1)));
}

// Rules: 614.9, 400.7
// Given: player 1 attacks player 0 with Grizzly Bears and Hill Giant; player 0 casts Turn the
// Tables ("All combat damage that would be dealt to you this turn is dealt to target attacking
// creature instead.") at the Bears; on a second board the Bears are then destroyed.
// When: combat damage is dealt.
// Expect: all 5 is dealt to the Bears and player 0 stays at 20; with the Bears gone it isn't
// redirected (its ruling): player 0 at 17.
#[test]
fn r614_9_turn_the_tables_does_nothing_once_its_creature_is_gone() {
    for gone in [false, true] {
        let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).hand(0, &["Turn the Tables"]).battlefield(1, &["Grizzly Bears", "Hill Giant"]).build();
        let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
        combat(&mut t, &[bears, giant], vec![], |t| {
            t.mana(0, "{3}{W}{W}").cast(0, "Turn the Tables", vec![Tgt::Object(bears)], mana_pool("CCCWW")).unwrap();
            t.resolve();
            if gone { t.g.destroy(bears); }
        });
        cite!(["614.9", "400.7"]; case: if gone { "the Bears gone" } else { "the Bears there" };
            assert_eq!((t.g.players[0].life, t.g.battlefield.contains(&bears)), if gone { (17, false) } else { (20, false) }));
    }
}

// Rules: 614.9, 120.2b
// Given: player 0 controls Weathered Bodyguards ("As long as this creature is untapped, all
// combat damage that would be dealt to you by unblocked creatures is dealt to this creature
// instead."); player 1 controls Prodigal Sorcerer and Grizzly Bears.
// When: the Sorcerer deals 1 damage to player 0; the Bears attack, unblocked.
// Expect: the Sorcerer's noncombat 1 is dealt to player 0 (its ruling); the Bears' 2 to the
// Bodyguards.
#[test]
fn r614_9_weathered_bodyguards_takes_only_combat_damage() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(0, &["Weathered Bodyguards"]).battlefield(1, &["Prodigal Sorcerer", "Grizzly Bears"]).build();
    let (guards, sorcerer, bears) = (t.find_in_battlefield("Weathered Bodyguards"), t.find_in_battlefield("Prodigal Sorcerer"), t.find_in_battlefield("Grizzly Bears"));
    t.g.act(1, Move::Activate { source: sorcerer, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    t.resolve();
    cite!(["120.2b"]; assert_eq!((t.g.players[0].life, damage(&t, guards)), (19, 0)));
    combat(&mut t, &[bears], vec![], |_| {});
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, guards)), (19, 2)));
}

// Rules: 615.7, 122.1
// Given: player 0 controls Ursine Fylgja ("This creature enters with four healing counters on
// it. / Remove a healing counter from this creature: Prevent the next 1 damage that would be
// dealt to this creature this turn. ...") and Ethereal Champion ("Pay 1 life: Prevent the next
// 1 damage that would be dealt to this creature this turn."), and casts Fylgja (the same, of
// "enchanted creature", on an Aura) on Grizzly Bears.
// When: each shield is activated once; Hill Giant deals 2 damage to each creature.
// Expect: each is dealt 1; the Fylgjas have three healing counters left and player 0 is at 19.
#[test]
fn r615_7_shields_of_this_and_the_enchanted_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Ursine Fylgja", "Fylgja"]).battlefield(0, &["Ethereal Champion", "Grizzly Bears"]).battlefield(1, &["Hill Giant"]).build();
    let (champion, bears, giant) = (t.find_in_battlefield("Ethereal Champion"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{4}{W}").cast(0, "Ursine Fylgja", vec![], mana_pool("CCCCW")).unwrap();
    t.resolve();
    t.mana(0, "{W}").cast(0, "Fylgja", vec![Tgt::Object(bears)], mana_pool("W")).unwrap();
    t.resolve();
    let (ursine, fylgja) = (t.find_in_battlefield("Ursine Fylgja"), t.find_in_battlefield("Fylgja"));
    cite!(["122.1"]; assert_eq!((t.g.obj(ursine).counters.get("healing").copied(), t.g.obj(fylgja).counters.get("healing").copied()), (Some(4), Some(4))));
    for source in [ursine, fylgja, champion] { activate(&mut t, 0, source, vec![], ""); }
    for creature in [ursine, bears, champion] { t.g.damage(giant, Target::Object(creature), 2); }
    cite!(["615.7"]; assert_eq!([ursine, bears, champion].map(|o| damage(&t, o)), [1, 1, 1]));
    cite!(["122.1", "118.3"]; assert_eq!((t.g.obj(ursine).counters.get("healing").copied(), t.g.obj(fylgja).counters.get("healing").copied(), t.g.players[0].life), (Some(3), Some(3), 19)));
}

// Rules: 115.1, 614.9
// Given: player 0 controls Shimian Night Stalker ("{B}, {T}: All damage that would be dealt to
// you this turn by target attacking creature is dealt to this creature instead."); player 1
// controls Grizzly Bears, not attacking.
// When: player 0 activates the Stalker at the Bears.
// Expect: refused: the Bears aren't attacking (its ruling).
#[test]
fn r115_1_shimian_night_stalker_targets_only_an_attacking_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Shimian Night Stalker"]).battlefield(1, &["Grizzly Bears"]).build();
    let (stalker, bears) = (t.find_in_battlefield("Shimian Night Stalker"), t.find_in_battlefield("Grizzly Bears"));
    t.g.players[0].pool = mana_pool("B");
    cite!(["115.1"]; refused("it isn't attacking"): t.g.clone().act(0, Move::Paying(mana_pool("B"), Box::new(Move::Activate { source: stalker, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }))));
}
