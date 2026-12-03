//! Review of "Any player may activate this ability." (6588d4c) past the r602_2 check, with ten
//! cards it runs that no test named. Player 1 activates player 0's permanent each time; the
//! ability is player 1's (113.8), so a token it creates is theirs (Saproling Cluster), a card
//! it discards is from their hand (Oona's Prowler, Land's Edge), life or mana it costs is
//! theirs (Tidal Control, Ifh-Bíff Efreet), and what it does to the permanent is done to player
//! 0's permanent (Feral Hydra, Vintara Elephant, Nullhide Ferox, which then can't be activated
//! again, as its ruling says). Sailmonger and Samite Sanctuary target for player 1. Every card
//! is read from its Oracle text.
use crate::support::*;
use ir::Ability;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Saproling Cluster", "Oona's Prowler", "Land's Edge", "Tidal Control", "Ifh-Bíff Efreet", "Feral Hydra", "Vintara Elephant",
        "Nullhide Ferox", "Sailmonger", "Samite Sanctuary", "Grizzly Bears", "Lightning Bolt", "Shock", "Forest", "Serra Angel", "Craw Wurm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The `n`th activated ability of that object, as an index among its abilities.
fn nth(t: &T, o: ObjId, n: usize) -> usize {
    t.g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).nth(n).unwrap().0
}

/// Player 1 activates the `n`th activated ability of `source`, with `pool` in their pool.
fn activate(t: &mut T, source: ObjId, n: usize, targets: Vec<Vec<Target>>, paying: Vec<Vec<ObjId>>, pool: &str) -> Result<(), String> {
    let ability = nth(t, source, n);
    t.g.players[1].pool = mana_pool(pool);
    t.g.act(1, Move::Paying(mana_pool(pool), Box::new(Move::Activate { source, ability, targets, paying }))).map(|_| ())
}

/// Player 0 passes in their precombat main phase with the stack empty: player 1 has priority.
fn to_player_1(t: &mut T) {
    t.g.act(0, Move::Pass).unwrap();
    assert_eq!(t.g.priority, 1);
}

fn board() -> Board { Board::new(2).fill(10).at(Part::PrecombatMain) }

// Rules: 602.2, 113.8, 111.2
// Given: player 0 controls Saproling Cluster ("{1}, Discard a card: Create a 1/1 green Saproling
// creature token. Any player may activate this ability."); player 1 holds Shock.
// When: player 1 activates it, discarding Shock.
// Expect: Shock is in player 1's graveyard; the Saproling is player 1's.
#[test]
fn r111_2_saproling_cluster_the_token_is_the_activators() {
    let mut t = board().battlefield(0, &["Saproling Cluster"]).hand(1, &["Shock"]).build();
    let (cluster, shock) = (t.find_in_battlefield("Saproling Cluster"), t.find_in(1, Zone::Hand, "Shock"));
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, cluster, 0, vec![], vec![vec![shock]], "C"));
    t.resolve();
    let token = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name.starts_with("Saproling") && **o != cluster).expect("a Saproling");
    cite!(["111.2", "113.8"]; assert_eq!(t.g.controller(token), 1));
    t.expect().rules(["701.9a"]).zone(1, Zone::Graveyard, &["Shock"]).check();
}

// Rules: 602.2, 118.3
// Given: player 0 controls Oona's Prowler (3/1 flying; "Discard a card: This creature gets -2/-0
// until end of turn. Any player may activate this ability.") and holds Grizzly Bears; player 1
// holds Shock.
// When: player 1 tries to discard player 0's Bears; then discards their Shock.
// Expect: the Bears are refused; the Prowler is 1/1 and Shock is in player 1's graveyard.
#[test]
fn r118_3_oonas_prowler_the_activator_discards_their_own_card() {
    let mut t = board().battlefield(0, &["Oona's Prowler"]).hand(0, &["Grizzly Bears"]).hand(1, &["Shock"]).build();
    let (prowler, bears, shock) = (t.find_in_battlefield("Oona's Prowler"), t.find_in(0, Zone::Hand, "Grizzly Bears"), t.find_in(1, Zone::Hand, "Shock"));
    to_player_1(&mut t);
    cite!(["118.3"]; refused("Grizzly Bears is not what that cost asks for or cannot pay it"): activate(&mut t.clone(), prowler, 0, vec![], vec![vec![bears]], ""));
    cite!(["602.2"]; ok: activate(&mut t, prowler, 0, vec![], vec![vec![shock]], ""));
    t.resolve();
    cite!(["602.2"]; assert_eq!((t.g.power(prowler), t.g.toughness(prowler)), (Some(1), Some(1))));
    t.expect().rules(["701.9a"]).zone(1, Zone::Graveyard, &["Shock"]).zone(0, Zone::Hand, &["Grizzly Bears"]).check();
}

// Rules: 602.2, 608.2c
// Given: player 0 controls Land's Edge ("Discard a card: If the discarded card was a land card,
// this enchantment deals 2 damage to target player or planeswalker. Any player may activate
// this ability."); player 1 holds Shock and a Forest.
// When: player 1 discards Shock targeting player 0; then the Forest targeting player 0.
// Expect: Shock does nothing; the Forest deals 2 to player 0.
#[test]
fn r608_2c_lands_edge_only_a_discarded_land_deals_damage() {
    let mut t = board().battlefield(0, &["Land's Edge"]).hand(1, &["Shock", "Forest"]).build();
    let (edge, shock, forest) = (t.find_in_battlefield("Land's Edge"), t.find_in(1, Zone::Hand, "Shock"), t.find_in(1, Zone::Hand, "Forest"));
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, edge, 0, vec![vec![Target::Player(0)]], vec![vec![shock]], ""));
    t.resolve();
    cite!(["608.2c"]; assert_eq!(t.g.players[0].life, 20));
    if t.g.priority != 1 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    cite!(["602.2"]; ok: activate(&mut t, edge, 0, vec![vec![Target::Player(0)]], vec![vec![forest]], ""));
    t.resolve();
    t.expect().rules(["608.2c", "120.3"]).life(0, 18).life(1, 20).zone(1, Zone::Graveyard, &["Shock", "Forest"]).check();
}

// Rules: 602.2, 119.4, 701.6a
// Given: player 1 controls Tidal Control ("Pay 2 life or {2}: Counter target red or green
// spell. Any player may activate this ability."); player 0 holds Lightning Bolt.
// When: player 0 casts Bolt at player 1; player 0 itself activates Tidal Control, paying 2 life.
// Expect: player 0 may; they pay 2 life, the Bolt is countered, and player 1 keeps 20.
#[test]
fn r119_4_tidal_control_the_activator_pays_the_life() {
    let mut t = board().battlefield(1, &["Tidal Control"]).hand(0, &["Lightning Bolt"]).build();
    let control = t.find_in_battlefield("Tidal Control");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    let bolt = *t.g.stack.last().unwrap();
    let ability = nth(&t, control, 0);
    cite!(["602.2"]; ok: t.g.act(0, Move::WithCostChoice(vec![0], Box::new(Move::Activate { source: control, ability, targets: vec![vec![Target::Object(bolt)]], paying: vec![] }))));
    cite!(["119.4"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (18, 20)));
    t.resolve();
    t.expect().rules(["701.6a"]).life(1, 20).zone(0, Zone::Graveyard, &["Lightning Bolt"]).check();
}

// Rules: 602.2, 120.3
// Given: player 0 controls Ifh-Bíff Efreet (3/3 flying; "{G}: This creature deals 1 damage to
// each creature with flying and each player. Any player may activate this ability.") and
// player 1 controls Serra Angel and Grizzly Bears.
// When: player 1 activates it, paying {G}.
// Expect: both players lose 1; the Efreet and the Angel have 1 damage, the Bears none.
#[test]
fn r602_2_ifh_biff_efreet_the_opponent_pays_and_everyone_is_hit() {
    let mut t = board().battlefield(0, &["Ifh-Bíff Efreet"]).battlefield(1, &["Serra Angel", "Grizzly Bears"]).build();
    let (efreet, angel, bears) = (t.find_in_battlefield("Ifh-Bíff Efreet"), t.find_in_battlefield("Serra Angel"), t.find_in_battlefield("Grizzly Bears"));
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, efreet, 0, vec![], vec![], "G"));
    t.resolve();
    cite!(["120.3"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (19, 19)));
    cite!(["120.3"]; assert_eq!((t.g.obj(efreet).damage, t.g.obj(angel).damage, t.g.obj(bears).damage), (1, 1, 0)));
}

// Rules: 602.2, 122.1
// Given: player 0 controls Feral Hydra with two +1/+1 counters ("{3}: Put a +1/+1 counter on
// this creature. Any player may activate this ability.").
// When: player 1 activates it.
// Expect: the Hydra, still player 0's, has three counters and is 3/3.
#[test]
fn r602_2_feral_hydra_an_opponent_grows_it() {
    let mut t = board().battlefield(0, &["Feral Hydra"]).counters("Feral Hydra", "+1/+1", 2).build();
    let hydra = t.find_in_battlefield("Feral Hydra");
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, hydra, 0, vec![], vec![], "CCC"));
    t.resolve();
    cite!(["122.1"]; assert_eq!(t.g.counters(hydra).get("+1/+1"), Some(&3)));
    cite!(["602.2"]; assert_eq!((t.g.controller(hydra), t.g.power(hydra)), (0, Some(3))));
}

// Rules: 602.2, 702.19c
// Given: player 0 controls Vintara Elephant (4/3 trample; "{3}: This creature loses trample until
// end of turn. Any player may activate this ability.").
// When: player 1 activates it; the turn ends.
// Expect: it has no trample this turn, and has it in player 1's turn.
#[test]
fn r602_2_vintara_elephant_loses_trample_until_end_of_turn() {
    let mut t = board().battlefield(0, &["Vintara Elephant"]).build();
    let elephant = t.find_in_battlefield("Vintara Elephant");
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, elephant, 0, vec![], vec![], "CCC"));
    t.resolve();
    cite!(["602.2"]; assert!(!t.g.has(elephant, "Trample")));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["514.2"]; assert!(t.g.has(elephant, "Trample")));
}

// Rules: 602.2, 613.1f, 702.11b
// Given: player 0 controls Nullhide Ferox (6/6 hexproof; "{2}: This creature loses all abilities
// until end of turn. Any player may activate this ability."); player 1 holds Lightning Bolt.
// When: player 1 Bolts it, refused; activates the ability; activates it again; then Bolts it.
// Expect: the first Bolt is refused (hexproof); then it has no abilities, so the ability can't be
// activated again (its ruling), by player 1 or by player 0; the Bolt is cast and deals 3.
#[test]
fn r613_1f_nullhide_ferox_loses_its_abilities_to_an_opponent() {
    let mut t = board().battlefield(0, &["Nullhide Ferox"]).hand(1, &["Lightning Bolt"]).build();
    let (ferox, bolt) = (t.find_in_battlefield("Nullhide Ferox"), t.find_in(1, Zone::Hand, "Lightning Bolt"));
    let ability = nth(&t, ferox, 0);
    to_player_1(&mut t);
    t.mana(1, "{R}");
    cite!(["702.11b"]; refused("it has hexproof"): t.g.clone().act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Object(ferox)]] })));
    cite!(["602.2"]; ok: activate(&mut t, ferox, 0, vec![], vec![], "CC"));
    t.resolve();
    cite!(["613.1f"]; assert!(!t.g.has(ferox, "Hexproof")));
    if t.g.priority != 1 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.g.players[1].pool = mana_pool("CC");
    cite!(["613.1f", "602.2"]; refused("only an object's controller can activate its ability"): t.g.clone().act(1, Move::Paying(mana_pool("CC"), Box::new(Move::Activate { source: ferox, ability, targets: vec![], paying: vec![] }))));
    t.mana(1, "{R}");
    cite!(["613.1f"]; ok: t.g.act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Object(ferox)]] })));
    t.resolve();
    cite!(["120.3"]; assert_eq!(t.g.obj(ferox).damage, 3));
    // nor can its controller, now that it has no abilities
    cite!(["613.1f"]; assert_eq!(t.g.priority, 0));
    t.g.players[0].pool = mana_pool("CC");
    cite!(["613.1f"]; refused("that is not an activated ability of that permanent"): t.g.act(0, Move::Paying(mana_pool("CC"), Box::new(Move::Activate { source: ferox, ability, targets: vec![], paying: vec![] }))));
}

// Rules: 602.2, 615.1
// Given: player 0 controls Sailmonger ("{2}: Target creature gains flying until end of turn. Any
// player may activate this ability.") and Samite Sanctuary ("{2}: Prevent the next 1 damage that
// would be dealt to target creature this turn. Any player may activate this ability."); player
// 1 controls Craw Wurm and holds Lightning Bolt.
// When: player 1 gives their own Wurm flying, then a shield, then Bolts it.
// Expect: the Wurm flies; it has 2 damage, not 3.
#[test]
fn r615_1_sailmonger_and_samite_sanctuary_for_the_opponent() {
    let mut t = board().battlefield(0, &["Sailmonger", "Samite Sanctuary"]).battlefield(1, &["Craw Wurm"]).hand(1, &["Lightning Bolt"]).build();
    let (sail, sanctuary, wurm) = (t.find_in_battlefield("Sailmonger"), t.find_in_battlefield("Samite Sanctuary"), t.find_in_battlefield("Craw Wurm"));
    to_player_1(&mut t);
    cite!(["602.2"]; ok: activate(&mut t, sail, 0, vec![vec![Target::Object(wurm)]], vec![], "CC"));
    t.resolve();
    cite!(["602.2"]; assert!(t.g.has(wurm, "Flying")));
    if t.g.priority != 1 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    cite!(["602.2"]; ok: activate(&mut t, sanctuary, 0, vec![vec![Target::Object(wurm)]], vec![], "CC"));
    t.resolve();
    if t.g.priority != 1 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(wurm)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["615.1"]; assert_eq!(t.g.obj(wurm).damage, 2));
}
