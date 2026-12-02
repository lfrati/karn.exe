//! Review of "defending player" in descriptions (e9fb3de) with two players, where the source is
//! not the attacking creature: an Equipment's or Aura's trigger reads the player the equipped or
//! enchanted creature is attacking or is blocked by (506.2, 508.5), the Equipment itself being
//! the source of what it deals (Heart-Piercer Bow's ruling); and Harvest Fear, which runs with the
//! defending-player face of its card. Every card is read from its Oracle text.
use crate::support::*;
use game::card::CastAs;
use game::legal::Asked;
use ir::Ability;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Heart-Piercer Bow", "Lothlórien Blade", "Pretender's Claim", "Kusari-Gama", "Ancient Hellkite", "Silumgar, the Drifting Death",
        "Shivan Dragon", "Vampire Nighthawk", "Zombie Outlander", "Tel-Jilad Chosen", "Reaper of Night // Harvest Fear", "Grizzly Bears", "Hill Giant", "Ornithopter", "Forest", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn activated(t: &T, o: ObjId) -> Vec<usize> {
    t.g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).map(|(i, _)| i).collect()
}
/// Activates `source`'s `nth` activated ability at `to`, paying `mana` ("{1}") from a pool of it.
fn activate(t: &mut T, p: usize, source: ObjId, nth: usize, to: Target, mana: &str, units: &str) -> Result<(), String> {
    let ability = activated(t, source)[nth];
    t.mana(p, mana);
    t.g.act(p, paid(units, Move::Activate { source, ability, targets: vec![vec![to]], paying: vec![] }))
}
/// Passes priority until `done`; any question but priority fails.
fn until(t: &mut T, done: impl Fn(&T) -> bool) {
    for _ in 0..400 {
        if done(t) { return; }
        match t.g.asked() {
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("never reached");
}
fn attackers(t: &T) -> bool { matches!(t.g.decision, Some(Decision::Attackers { .. })) }
fn blockers(t: &T) -> bool { matches!(t.g.decision, Some(Decision::Blockers { .. })) }
fn mine(t: &T, p: usize, name: &str) -> ObjId {
    *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == name && t.g.controller(**o) == p).unwrap_or_else(|| panic!("player {p}'s {name}"))
}
fn offered(t: &mut T) -> Vec<Target> {
    let Some((_, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("expected targets: {:?}", t.g.asked()) };
    slots[0].among.clone()
}

// Rules: 508.5, 702.16b
// Given: player 0 controls Heart-Piercer Bow ("Whenever equipped creature attacks, this Equipment
// deals 1 damage to target creature defending player controls.") on Grizzly Bears (green), and
// Ornithopter; player 1 controls Zombie Outlander (protection from green), Tel-Jilad Chosen
// (protection from artifacts) and Hill Giant.
// When: the Bears attack player 1.
// Expect: the Bow, not the Bears, is the source (its ruling): the Outlander and the Giant are
// offered, not the Chosen nor player 0's Ornithopter; the Outlander is dealt 1.
#[test]
fn r508_5_heart_piercer_bow_is_the_source_and_targets_the_defending_players_creature() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Heart-Piercer Bow", "Grizzly Bears", "Ornithopter"])
        .battlefield(1, &["Zombie Outlander", "Tel-Jilad Chosen", "Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (bow, bears) = (t.find_in_battlefield("Heart-Piercer Bow"), t.find_in_battlefield("Grizzly Bears"));
    let (outlander, giant) = (t.find_in_battlefield("Zombie Outlander"), t.find_in_battlefield("Hill Giant"));
    activate(&mut t, 0, bow, 0, Target::Object(bears), "{1}", "C").unwrap();
    t.resolve();
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(bears, Target::Player(1))])).unwrap();
    let among = offered(&mut t);
    cite!(["508.5", "702.16b"]; assert!(among.len() == 2 && among.contains(&Target::Object(outlander)) && among.contains(&Target::Object(giant)), "{among:?}"));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(outlander)]])).unwrap();
    t.resolve();
    cite!(["508.5", "702.16b"]; assert_eq!(t.g.obj(outlander).damage, 1));
}

// Rules: 508.5, 702.15b, 702.2b
// Given: player 0 controls Lothlórien Blade ("Whenever equipped creature attacks, it deals damage
// equal to its power to target creature defending player controls.") on Vampire Nighthawk (2/3,
// deathtouch, lifelink); player 1 controls Hill Giant.
// When: the Nighthawk attacks player 1; the trigger targets the Giant.
// Expect: the Nighthawk deals the 2: with deathtouch the Giant dies; with lifelink player 0 gains 2.
#[test]
fn r508_5_lothlorien_blade_has_the_equipped_creature_deal_the_damage() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Lothlórien Blade", "Vampire Nighthawk"]).battlefield(1, &["Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (blade, nighthawk, giant) = (t.find_in_battlefield("Lothlórien Blade"), t.find_in_battlefield("Vampire Nighthawk"), t.find_in_battlefield("Hill Giant"));
    // Equip Elf {2} is the first; the Nighthawk is no Elf: Equip {5}
    activate(&mut t, 0, blade, 1, Target::Object(nighthawk), "{5}", "CCCCC").unwrap();
    t.resolve();
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(nighthawk, Target::Player(1))])).unwrap();
    assert_eq!(offered(&mut t), vec![Target::Object(giant)]);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(giant)]])).unwrap();
    t.resolve();
    t.expect().rules(["508.5", "702.2b"]).contains(1, Zone::Graveyard, "Hill Giant").life(0, 22).check();
}

// Rules: 508.5, 509.1h
// Given: player 0 controls two Forests and Hill Giant and holds Pretender's Claim ("Enchant
// creature / Whenever enchanted creature becomes blocked, tap all lands defending player
// controls."); player 1 controls two Forests and Grizzly Bears.
// When: player 0 enchants player 1's Bears; on player 1's turn the Bears attack player 0 and
// player 0 blocks with the Giant.
// Expect: the trigger is player 0's, but the defending player is the one the Bears attack, player
// 0: player 0's Forests are tapped, player 1's are not.
#[test]
fn r508_5_pretenders_claim_on_an_opponents_creature_taps_its_controllers_own_lands() {
    let mut t = Board::new(2).fill(10).hand(0, &["Pretender's Claim"]).battlefield(0, &["Forest", "Forest", "Hill Giant"])
        .battlefield(1, &["Forest", "Forest", "Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (giant, bears) = (t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{1}{B}").cast(0, "Pretender's Claim", vec![Tgt::Object(bears)], mana_pool("CB")).unwrap();
    t.resolve();
    t.to_no_combat(1, Part::PrecombatMain);
    until(&mut t, attackers);
    t.g.act(1, Move::Attack(vec![(bears, Target::Player(0))])).unwrap();
    until(&mut t, blockers);
    t.g.act(0, Move::Block(vec![(giant, bears)])).unwrap();
    until(&mut t, |t| t.g.stack.is_empty() && t.g.part != Part::DeclareBlockers || t.g.part == Part::CombatDamage);
    let tapped = |p: usize| t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Forest" && t.g.controller(**o) == p && t.g.obj(**o).tapped).count();
    cite!(["508.5", "509.1h"]; assert_eq!((tapped(0), tapped(1)), (2, 0)));
}

// Rules: 508.5, 510.2
// Given: player 0 controls Kusari-Gama ("Whenever equipped creature deals damage to a blocking
// creature, this Equipment deals that much damage to each other creature defending player
// controls.") on Hill Giant (3/3), and Ornithopter; player 1 controls two Grizzly Bears.
// When: the Giant attacks; one Bears blocks it.
// Expect: the Giant deals 3 to the blocker, the Kusari-Gama 3 to the other Bears: both die;
// player 0's Ornithopter is not dealt damage.
#[test]
fn r508_5_kusari_gama_deals_to_each_other_creature_of_the_defending_player() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Kusari-Gama", "Hill Giant", "Ornithopter"]).battlefield(1, &["Grizzly Bears", "Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (gama, giant, thopter) = (t.find_in_battlefield("Kusari-Gama"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Ornithopter"));
    let blocker = mine(&t, 1, "Grizzly Bears");
    activate(&mut t, 0, gama, 0, Target::Object(giant), "{3}", "CCC").unwrap();
    t.resolve();
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(giant, Target::Player(1))])).unwrap();
    until(&mut t, blockers);
    t.g.act(1, Move::Block(vec![(blocker, giant)])).unwrap();
    until(&mut t, |t| t.g.part == Part::PostcombatMain);
    t.expect().rules(["508.5", "510.2"]).zone(1, Zone::Graveyard, &["Grizzly Bears", "Grizzly Bears"]).check();
    cite!(["508.5"]; assert_eq!(t.g.obj(thopter).damage, 0));
}

// Rules: 508.5, 602.5b
// Given: player 0 controls Ancient Hellkite ("{R}: This creature deals 1 damage to target creature
// defending player controls. Activate only if this creature is attacking.") and Ornithopter;
// player 1 controls Grizzly Bears.
// When: player 0 activates it before combat; then once it attacks, at the Ornithopter and at the
// Bears.
// Expect: refused before combat and at player 0's own Ornithopter; the Bears are dealt 1.
#[test]
fn r508_5_ancient_hellkite_pings_only_while_attacking_and_only_the_defending_players_creature() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Ancient Hellkite", "Ornithopter"]).battlefield(1, &["Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (hellkite, thopter, bears) = (t.find_in_battlefield("Ancient Hellkite"), t.find_in_battlefield("Ornithopter"), t.find_in_battlefield("Grizzly Bears"));
    let before = t.g.clone();
    cite!(["602.5b"]; refused("the activation condition does not hold (602.5)"): activate(&mut t, 0, hellkite, 0, Target::Object(bears), "{R}", "R"));
    t.g = before;
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(hellkite, Target::Player(1))])).unwrap();
    until(&mut t, |t| t.g.part == Part::DeclareAttackers && t.g.stack.is_empty());
    let before = t.g.clone();
    cite!(["508.5", "115.1"]; refused("an illegal target"): activate(&mut t, 0, hellkite, 0, Target::Object(thopter), "{R}", "R"));
    t.g = before;
    activate(&mut t, 0, hellkite, 0, Target::Object(bears), "{R}", "R").unwrap();
    t.resolve();
    cite!(["508.5"]; assert_eq!(t.g.obj(bears).damage, 1));
}

// Rules: 508.5, 603.2
// Given: player 0 controls Silumgar, the Drifting Death ("Whenever a Dragon you control attacks,
// creatures defending player controls get -1/-1 until end of turn."), Shivan Dragon and Grizzly
// Bears; player 1 controls Grizzly Bears.
// When: the Shivan Dragon attacks alone.
// Expect: the defending player is the Dragon's: player 1's Bears are 1/1, player 0's are 2/2.
#[test]
fn r508_5_silumgar_reads_the_attacking_dragons_defending_player() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Silumgar, the Drifting Death", "Shivan Dragon", "Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let dragon = t.find_in_battlefield("Shivan Dragon");
    let (own, theirs) = (mine(&t, 0, "Grizzly Bears"), mine(&t, 1, "Grizzly Bears"));
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(dragon, Target::Player(1))])).unwrap();
    t.resolve();
    cite!(["508.5", "603.2"]; assert_eq!((t.g.power(own), t.g.power(theirs)), (Some(2), Some(1))));
}

// Rules: 715.3d, 715.4
// Given: player 0 holds Reaper of Night // Harvest Fear ("Target opponent discards two cards.");
// player 1 holds an Island, a Forest and a Swamp.
// When: player 0 casts Harvest Fear at player 1, then the Reaper from exile.
// Expect: player 1 discards two; the card is exiled, and the Reaper is cast from exile.
#[test]
fn r715_3d_harvest_fear_then_the_reaper_from_exile() {
    let mut t = Board::new(2).fill(10).hand(0, &["Reaper of Night // Harvest Fear"]).hand(1, &["Island", "Forest", "Swamp"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let card = t.g.players[0].hand[0];
    t.mana(0, "{3}{B}");
    t.g.act(0, paid("CCCB", Move::CastAs(CastAs::Adventure, Box::new(Move::Cast { card, targets: vec![vec![Target::Player(1)]] })))).unwrap();
    t.pass_all();
    let Some((1, Asked::Objects { among, count, .. } | Asked::Discard { among, count } | Asked::Select { among, max: count, .. })) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
    t.g.act(1, Move::Choose(Answer::Objects(among[..count].to_vec()))).unwrap();
    if let Some((1, Asked::OrderCards { cards, .. })) = t.g.asked() { t.g.act(1, Move::Choose(Answer::Objects(cards))).unwrap(); }
    t.resolve();
    cite!(["715.3d"]; assert_eq!((t.g.players[1].hand.len(), t.g.players[1].graveyard.len()), (1, 2)));
    let exiled = t.g.exile.iter().copied().find(|o| t.g.obj(*o).card == t.g.obj(card).card);
    cite!(["715.3d"]; assert!(exiled.is_some_and(|o| t.g.obj(o).card == t.g.obj(card).card), "the card is exiled"));
    t.mana(0, "{5}{B}{B}");
    cite!(["715.4"]; ok: t.g.act(0, paid("CCCCCBB", Move::Cast { card: exiled.unwrap(), targets: vec![] })));
    t.resolve();
    t.expect().rules(["715.4"]).contains(0, Zone::Battlefield, "Reaper of Night").check();
}
