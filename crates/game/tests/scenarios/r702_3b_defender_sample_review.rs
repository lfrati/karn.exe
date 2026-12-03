//! Sample review of "can attack as though it didn't have defender" (128003f): ten of the
//! creatures newly running that no test named, each on the side that must not change: without
//! its condition or its activation, the creature can't attack (702.3b). Mobile Fort once each
//! turn, Bristlepack Sentry with a power-4 creature, Ogre Jailbreaker with a Gate, Skyclave
//! Squid after a land, Dark Maze exiled at the end step, Nivix Cyclops after a spell, Spire
//! Serpent with three artifacts, Novice Knight enchanted, Slithering Shade hellbent and Glade
//! Watcher formidable. Every card is read from its Oracle text.
use crate::support::*;

const CARDS: [&str; 10] = ["Mobile Fort", "Bristlepack Sentry", "Ogre Jailbreaker", "Skyclave Squid", "Dark Maze", "Nivix Cyclops", "Spire Serpent",
    "Novice Knight", "Slithering Shade", "Glade Watcher"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Craw Wurm", "Grizzly Bears", "Azorius Guildgate", "Island", "Lightning Bolt", "Ornithopter", "Holy Strength", "Savannah Lions"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Passes priority until player 0 declares attackers; false if combat goes on without it.
fn to_attackers(t: &mut T) -> bool {
    for _ in 0..50 {
        if matches!(t.g.part, Part::DeclareBlockers | Part::PostcombatMain | Part::End) { return false; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player: 0 }) => return true,
            _ => match t.g.asked() {
                Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
                other => panic!("{other:?}"),
            },
        }
    }
    panic!("player 0 never declared attackers");
}

fn attack(t: &mut T, attackers: &[ObjId]) -> Result<(), String> {
    t.g.act(0, Move::Attack(attackers.iter().map(|o| (*o, Target::Player(1))).collect())).map(|_| ())
}

/// Declares `attacker` and plays the combat out unblocked.
fn attacks(t: &mut T, attacker: ObjId) {
    assert!(to_attackers(t), "player 0 declares attackers");
    cite!(["702.3b"]; ok: attack(t, &[attacker]));
    t.to_no_combat(0, Part::PostcombatMain);
}

/// The attacker can't attack now.
fn cant_attack(t: &T, attacker: ObjId) {
    let mut t = t.clone();
    assert!(to_attackers(&mut t), "player 0 declares attackers");
    cite!(["702.3b"]; refused("can't attack that (508.1c)"): attack(&mut t, &[attacker]));
}

/// Player 0 also controls Savannah Lions (2/1), so that they have a creature able to attack and
/// declare attackers: with none, the declaration is skipped.
fn board(p0: &[&str], hand: &[&str]) -> T {
    Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &[p0, &["Savannah Lions"]].concat()).hand(0, hand).build()
}

// Rules: 702.3b, 602.5b
// Given: player 0 controls Mobile Fort (0/6, "{3}: This creature gets +3/-1 until end of turn
// and can attack this turn as though it didn't have defender. Activate only once each turn.").
// When: it attacks without the activation; then they activate it, activate it again, and attack.
// Expect: the first attack is refused; the second activation is refused; the Fort is 3/5 and
// deals 3.
#[test]
fn r602_5b_mobile_fort_once_each_turn() {
    let mut t = board(&["Mobile Fort"], &[]);
    let fort = t.find_in_battlefield("Mobile Fort");
    cant_attack(&t, fort);
    let activate = || paid("CCC", Move::Activate { source: fort, ability: 1, targets: vec![], paying: vec![] });
    t.mana(0, "{3}");
    t.g.act(0, activate()).unwrap();
    t.resolve();
    t.mana(0, "{3}");
    cite!(["602.5b"]; refused("that ability is activated only once each turn (602.1b)"): t.g.clone().act(0, activate()));
    t.g.players[0].pool = mana_pool("");
    cite!(["613.4c"]; assert_eq!((t.g.power(fort), t.g.toughness(fort)), (Some(3), Some(5))));
    attacks(&mut t, fort);
    t.expect().rules(["702.3b"]).life(1, 17).check();
}

// Rules: 702.3b, 611.3a
// Given: player 0 controls Bristlepack Sentry ("As long as you control a creature with power 4 or
// greater, this creature can attack as though it didn't have defender.") and Grizzly Bears; on
// another board, Craw Wurm instead of the Bears.
// When: the Sentry attacks.
// Expect: refused with the Bears; with the Wurm it attacks and deals 3.
#[test]
fn r611_3a_bristlepack_sentry_with_a_power_four_creature() {
    let t = board(&["Bristlepack Sentry", "Grizzly Bears"], &[]);
    cant_attack(&t, t.find_in_battlefield("Bristlepack Sentry"));
    let mut t = board(&["Bristlepack Sentry", "Craw Wurm"], &[]);
    let sentry = t.find_in_battlefield("Bristlepack Sentry");
    attacks(&mut t, sentry);
    t.expect().rules(["611.3a"]).life(1, 17).check();
}

// Rules: 702.3b, 611.3a
// Given: player 0 controls Ogre Jailbreaker ("can attack as though it didn't have defender as
// long as you control a Gate."); on another board, also Azorius Guildgate.
// When: the Ogre attacks.
// Expect: refused without the Gate; with it, the Ogre deals 4.
#[test]
fn r611_3a_ogre_jailbreaker_with_a_gate() {
    let t = board(&["Ogre Jailbreaker"], &[]);
    cant_attack(&t, t.find_in_battlefield("Ogre Jailbreaker"));
    let mut t = board(&["Ogre Jailbreaker", "Azorius Guildgate"], &[]);
    let ogre = t.find_in_battlefield("Ogre Jailbreaker");
    attacks(&mut t, ogre);
    t.expect().rules(["611.3a"]).life(1, 16).check();
}

// Rules: 702.3b, 611.2a
// Given: player 0 controls Skyclave Squid ("Landfall — Whenever a land you control enters, this
// creature can attack this turn as though it didn't have defender.") and holds an Island.
// When: the Squid attacks; then they play the Island and it attacks.
// Expect: refused before the land; after it, the Squid deals 3.
#[test]
fn r611_2a_skyclave_squid_after_a_land() {
    let mut t = board(&["Skyclave Squid"], &["Island"]);
    let (squid, island) = (t.find_in_battlefield("Skyclave Squid"), t.find_in(0, Zone::Hand, "Island"));
    cant_attack(&t, squid);
    t.g.act(0, Move::PlayLand(island)).unwrap();
    t.resolve();
    attacks(&mut t, squid);
    t.expect().rules(["611.2a"]).life(1, 17).check();
}

// Rules: 702.3b, 603.7a
// Given: player 0 controls Dark Maze (4/5, "{0}: This creature can attack this turn as though it
// didn't have defender. Exile it at the beginning of the next end step.").
// When: they activate it and it attacks; the turn goes on to player 1's.
// Expect: player 1 takes 4; Dark Maze is exiled at the end step.
#[test]
fn r603_7a_dark_maze_attacks_and_is_exiled() {
    let mut t = board(&["Dark Maze"], &[]);
    let maze = t.find_in_battlefield("Dark Maze");
    cant_attack(&t, maze);
    t.g.act(0, Move::Activate { source: maze, ability: 1, targets: vec![], paying: vec![] }).unwrap();
    t.resolve();
    attacks(&mut t, maze);
    cite!(["702.3b"]; assert_eq!(t.g.players[1].life, 16));
    cite!(["603.7a"]; assert!(t.g.battlefield.contains(&maze)));
    t.to_no_combat(1, Part::Upkeep);
    t.expect().rules(["603.7a"]).zone(0, Zone::Exile, &["Dark Maze"]).check();
}

// Rules: 702.3b, 603.2
// Given: player 0 controls Nivix Cyclops (1/4, "Whenever you cast an instant or sorcery spell,
// this creature gets +3/+0 until end of turn and can attack this turn as though it didn't have
// defender.") and holds Lightning Bolt.
// When: the Cyclops attacks; then they Bolt player 1 and it attacks.
// Expect: refused before the spell; after it, the Cyclops is 4/4 and player 1 is at 13.
#[test]
fn r603_2_nivix_cyclops_after_a_spell() {
    let mut t = board(&["Nivix Cyclops"], &["Lightning Bolt"]);
    let cyclops = t.find_in_battlefield("Nivix Cyclops");
    cant_attack(&t, cyclops);
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["603.2"]; assert_eq!(t.g.power(cyclops), Some(4)));
    attacks(&mut t, cyclops);
    t.expect().rules(["603.2"]).life(1, 13).check();
}

// Rules: 702.3b, 611.3a
// Given: player 0 controls Spire Serpent (3/5, "Metalcraft — As long as you control three or
// more artifacts, this creature gets +2/+2 and can attack as though it didn't have defender.")
// and two Ornithopters; on another board, three.
// When: the Serpent attacks.
// Expect: with two, it is 3/5 and refused; with three, it is 5/7 and deals 5.
#[test]
fn r611_3a_spire_serpent_with_three_artifacts() {
    let t = board(&["Spire Serpent", "Ornithopter", "Ornithopter"], &[]);
    let serpent = t.find_in_battlefield("Spire Serpent");
    cite!(["611.3a"]; assert_eq!((t.g.power(serpent), t.g.toughness(serpent)), (Some(3), Some(5))));
    cant_attack(&t, serpent);
    let mut t = board(&["Spire Serpent", "Ornithopter", "Ornithopter", "Ornithopter"], &[]);
    let serpent = t.find_in_battlefield("Spire Serpent");
    cite!(["611.3a"]; assert_eq!((t.g.power(serpent), t.g.toughness(serpent)), (Some(5), Some(7))));
    attacks(&mut t, serpent);
    t.expect().rules(["611.3a"]).life(1, 15).check();
}

// Rules: 702.3b, 611.3a
// Given: player 0 controls Novice Knight (2/3, "As long as this creature is enchanted or
// equipped, it can attack as though it didn't have defender."); on another board, it is
// enchanted by Holy Strength (+1/+2).
// When: the Knight attacks.
// Expect: unenchanted, refused; enchanted, it is 3/5 and deals 3.
#[test]
fn r611_3a_novice_knight_enchanted() {
    let t = board(&["Novice Knight"], &[]);
    cant_attack(&t, t.find_in_battlefield("Novice Knight"));
    let mut t = board(&["Novice Knight", "Holy Strength"], &[]);
    let (knight, aura) = (t.find_in_battlefield("Novice Knight"), t.find_in_battlefield("Holy Strength"));
    t.g.attach(aura, Target::Object(knight));
    cite!(["613.4c"]; assert_eq!((t.g.power(knight), t.g.toughness(knight)), (Some(3), Some(5))));
    attacks(&mut t, knight);
    t.expect().rules(["611.3a"]).life(1, 17).check();
}

// Rules: 702.3b, 611.3a
// Given: player 0 controls Slithering Shade (0/1, "{B}: This creature gets +1/+1 until end of
// turn. / Hellbent — This creature can attack as though it didn't have defender as long as you
// have no cards in hand.") and holds Grizzly Bears; on another board, nothing in hand.
// When: they pump it twice and it attacks.
// Expect: with a card in hand, refused; with none, it deals 2.
#[test]
fn r611_3a_slithering_shade_hellbent() {
    let t = board(&["Slithering Shade"], &["Grizzly Bears"]);
    cant_attack(&t, t.find_in_battlefield("Slithering Shade"));
    let mut t = board(&["Slithering Shade"], &[]);
    let shade = t.find_in_battlefield("Slithering Shade");
    for _ in 0..2 {
        t.mana(0, "{B}");
        t.g.act(0, paid("B", Move::Activate { source: shade, ability: 1, targets: vec![], paying: vec![] })).unwrap();
        t.resolve();
    }
    attacks(&mut t, shade);
    t.expect().rules(["611.3a"]).life(1, 18).check();
}

// Rules: 602.5b, 702.3b
// Given: player 0 controls Glade Watcher (3/3, "Formidable — {G}: This creature can attack this
// turn as though it didn't have defender. Activate only if creatures you control have total
// power 8 or greater.") and Grizzly Bears; on another board, Craw Wurm.
// When: they activate it.
// Expect: with the Bears (power 7 in all, with the Lions), refused; with the Wurm (11), it
// attacks and deals 3.
#[test]
fn r602_5b_glade_watcher_formidable() {
    let activate = |watcher: ObjId| paid("G", Move::Activate { source: watcher, ability: 1, targets: vec![], paying: vec![] });
    let mut t = board(&["Glade Watcher", "Grizzly Bears"], &[]);
    let watcher = t.find_in_battlefield("Glade Watcher");
    t.mana(0, "{G}");
    cite!(["602.5b"]; refused("the activation condition does not hold (602.5)"): t.g.clone().act(0, activate(watcher)));
    let mut t = board(&["Glade Watcher", "Craw Wurm"], &[]);
    let watcher = t.find_in_battlefield("Glade Watcher");
    cant_attack(&t, watcher);
    t.mana(0, "{G}");
    t.g.act(0, activate(watcher)).unwrap();
    t.resolve();
    attacks(&mut t, watcher);
    t.expect().rules(["702.3b"]).life(1, 17).check();
}
