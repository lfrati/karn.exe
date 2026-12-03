//! Sample review of "a source of your choice" (06ca34a): ten of the shields newly running that
//! no test named, each on what it protects and what it costs: Circle of Protection: Artifacts
//! only an artifact source, Pentagram of the Ages tapping, Invulnerability with buyback,
//! Kithkin Armor the creature it enchanted, Prahv, Spires of Order a creature too, Righteous
//! Aura paying life, Pay No Heed only the source chosen, Pilgrim of Justice a creature from a red
//! source, Auriok Replica only damage to its controller, and Consulate Surveillance's energy.
//! Every card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

const CARDS: [&str; 10] = ["Circle of Protection: Artifacts", "Pentagram of the Ages", "Invulnerability", "Kithkin Armor", "Prahv, Spires of Order",
    "Righteous Aura", "Pay No Heed", "Pilgrim of Justice", "Auriok Replica", "Consulate Surveillance"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Lightning Bolt", "Rod of Ruin", "Raging Goblin", "Grizzly Bears"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn board(p0: &[&str], hand0: &[&str], p1: &[&str]) -> T {
    Board::new(2).battlefield(0, p0).hand(0, hand0).battlefield(1, p1).hand(1, &["Lightning Bolt", "Lightning Bolt"]).fill(10).build()
}

/// Player 1 casts a Lightning Bolt at `target` and passes priority to player 0.
fn bolt(t: &mut T, target: Target) {
    t.mana(1, "{R}");
    let bolt = *t.g.players[1].hand.iter().find(|o| t.g.obj(**o).chars.name == "Lightning Bolt").expect("a Bolt in hand");
    if t.g.priority == 0 { t.g.act(0, Move::Pass).unwrap(); }
    t.g.act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![target]] })).unwrap();
    t.g.act(1, Move::Pass).unwrap();
}

/// Player 0 takes `mv` and everything resolves, player 0 choosing `choose` when asked for a
/// source; returns what was offered.
fn protect(t: &mut T, mv: Move, choose: Option<ObjId>) -> Option<Vec<ObjId>> {
    t.g.act(0, mv).unwrap();
    let mut offered = None;
    for _ in 0..20 {
        match t.asked() {
            Some((0, Asked::Objects { among, .. })) => {
                offered = Some(among.clone());
                t.answer(0, Answer::Objects(vec![choose.expect("a choice was expected")])).unwrap();
            }
            _ if t.g.stack.is_empty() => return offered,
            _ => { t.pass_all(); }
        }
    }
    panic!("the stack never emptied: {:?}", t.asked());
}

fn activate(source: ObjId, ability: usize, mana: &str, paying: Vec<Vec<ObjId>>) -> Move {
    let mv = Move::Activate { source, ability, targets: vec![], paying };
    if mana.is_empty() { mv } else { paid(mana, mv) }
}

// Rules: 609.7a, 615.7
// Given: player 0 controls Circle of Protection: Artifacts ("{2}: The next time an artifact
// source of your choice would deal damage to you this turn, prevent that damage."); player 1
// controls Rod of Ruin ("{3}, {T}: This artifact deals 1 damage to any target.") and holds
// Lightning Bolt.
// When: player 1 activates the Rod at player 0 and casts the Bolt at player 0 above it; player
// 0 activates the Circle.
// Expect: only the Rod is offered (not the Bolt), and player 0 takes the Bolt's 3 only: 17.
#[test]
fn r609_7a_circle_of_protection_artifacts_only_an_artifact_source() {
    let mut t = board(&["Circle of Protection: Artifacts"], &[], &["Rod of Ruin"]);
    let (circle, rod) = (t.find_in_battlefield("Circle of Protection: Artifacts"), t.find_in_battlefield("Rod of Ruin"));
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{3}");
    t.g.act(1, paid("CCC", Move::Activate { source: rod, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] })).unwrap();
    bolt(&mut t, Target::Player(0));
    t.mana(0, "{2}");
    let offered = protect(&mut t, activate(circle, 0, "CC", vec![]), Some(rod));
    cite!(["609.7a"]; assert!(offered.as_ref().is_none_or(|o| o == &vec![rod]), "{offered:?}"));
    t.expect().rules(["609.7a", "615.7"]).life(0, 17).check();
}

// Rules: 609.7a, 602.2
// Given: player 0 controls Pentagram of the Ages ("{4}, {T}: The next time a source of your
// choice would deal damage to you this turn, prevent that damage."); player 1 holds two Bolts.
// When: player 1 Bolts player 0 and player 0 activates the Pentagram; then player 1 Bolts again.
// Expect: the first Bolt is prevented; the Pentagram is tapped, so a second activation is
// refused, and the second Bolt deals 3: 17.
#[test]
fn r609_7a_pentagram_of_the_ages_once_while_tapped() {
    let mut t = board(&["Pentagram of the Ages"], &[], &[]);
    let pentagram = t.find_in_battlefield("Pentagram of the Ages");
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    t.mana(0, "{4}");
    protect(&mut t, activate(pentagram, 0, "CCCC", vec![]), Some(spell));
    cite!(["609.7a"]; assert_eq!(t.g.players[0].life, 20));
    bolt(&mut t, Target::Player(0));
    t.mana(0, "{4}");
    cite!(["602.2"]; refused("Pentagram of the Ages can't pay {T} as it is (107.5, 118.3)"): t.g.clone().act(0, activate(pentagram, 0, "CCCC", vec![])));
    t.g.act(0, Move::Pass).unwrap();
    t.expect().rules(["615.7"]).life(0, 17).check();
}

// Rules: 702.27a, 609.7a
// Given: player 0 holds Invulnerability ("Buyback {3} / The next time a source of your choice
// would deal damage to you this turn, prevent that damage."); player 1 holds two Bolts.
// When: player 1 Bolts player 0; player 0 casts Invulnerability with buyback.
// Expect: no damage, and Invulnerability is back in player 0's hand.
#[test]
fn r702_27a_invulnerability_with_buyback() {
    let mut t = board(&[], &["Invulnerability"], &[]);
    let card = t.find_in(0, Zone::Hand, "Invulnerability");
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    t.mana(0, "{4}{W}");
    protect(&mut t, paid("CCCCW", Move::WithBuyback(true, Box::new(Move::Cast { card, targets: vec![] }))), Some(spell));
    t.expect().rules(["609.7a", "702.27a"]).life(0, 20).zone(0, Zone::Hand, &["Invulnerability"]).check();
}

// Rules: 609.7a, 608.2h
// Given: player 0 controls Grizzly Bears enchanted by Kithkin Armor ("Sacrifice this Aura: The
// next time a source of your choice would deal damage to enchanted creature this turn, prevent
// that damage.").
// When: player 1 Bolts the Bears and player 0 sacrifices the Armor.
// Expect: the Bears survive with no damage; the Armor is in the graveyard.
#[test]
fn r608_2h_kithkin_armor_protects_the_creature_it_enchanted() {
    let mut t = board(&["Grizzly Bears", "Kithkin Armor"], &[], &[]);
    let (bears, armor) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Kithkin Armor"));
    t.g.attach(armor, Target::Object(bears));
    bolt(&mut t, Target::Object(bears));
    let spell = t.g.stack[0];
    protect(&mut t, activate(armor, 2, "", vec![]), Some(spell));
    cite!(["608.2h", "609.7a"]; assert_eq!(t.g.obj(bears).damage, 0));
    t.expect().rules(["609.7a"]).contains(0, Zone::Battlefield, "Grizzly Bears").zone(0, Zone::Graveyard, &["Kithkin Armor"]).check();
}

// Rules: 609.7a
// Given: player 0 controls Grizzly Bears and Prahv, Spires of Order ("{4}{W}{U}, {T}: Prevent
// all damage a source of your choice would deal this turn.").
// When: player 1 Bolts the Bears and player 0 activates Prahv.
// Expect: the Bears survive with no damage.
#[test]
fn r609_7a_prahv_protects_a_creature_too() {
    let mut t = board(&["Grizzly Bears", "Prahv, Spires of Order"], &[], &[]);
    let (bears, prahv) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Prahv, Spires of Order"));
    bolt(&mut t, Target::Object(bears));
    let spell = t.g.stack[0];
    t.mana(0, "{4}{W}{U}");
    protect(&mut t, activate(prahv, 1, "CCCCWU", vec![]), Some(spell));
    cite!(["609.7a"]; assert_eq!(t.g.obj(bears).damage, 0));
    cite!(["609.7a"]; assert!(t.g.battlefield.contains(&bears)));
}

// Rules: 118.3, 609.7a
// Given: player 0 controls Righteous Aura ("{W}, Pay 2 life: The next time a source of your
// choice would deal damage to you this turn, prevent that damage.").
// When: player 1 Bolts player 0 and player 0 activates the Aura.
// Expect: player 0 is at 18: the 2 life paid, no damage.
#[test]
fn r118_3_righteous_aura_pays_two_life() {
    let mut t = board(&["Righteous Aura"], &[], &[]);
    let aura = t.find_in_battlefield("Righteous Aura");
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    t.mana(0, "{W}");
    protect(&mut t, activate(aura, 0, "W", vec![]), Some(spell));
    t.expect().rules(["118.3", "609.7a"]).life(0, 18).check();
}

// Rules: 609.7a, 609.7b
// Given: player 1 controls Raging Goblin; player 0 holds Pay No Heed ("Prevent all damage a
// source of your choice would deal this turn.").
// When: player 1 Bolts player 0 and player 0 casts Pay No Heed, choosing the Goblin.
// Expect: both the Bolt and the Goblin are offered; the Bolt deals its 3: 17.
#[test]
fn r609_7b_pay_no_heed_only_the_source_chosen() {
    let mut t = board(&[], &["Pay No Heed"], &["Raging Goblin"]);
    let (goblin, card) = (t.find_in_battlefield("Raging Goblin"), t.find_in(0, Zone::Hand, "Pay No Heed"));
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    t.mana(0, "{W}");
    let offered = protect(&mut t, paid("W", Move::Cast { card, targets: vec![] }), Some(goblin)).expect("a choice of source");
    cite!(["609.7a"]; assert!(offered.contains(&goblin) && offered.contains(&spell), "{offered:?}"));
    t.expect().rules(["609.7b"]).life(0, 17).check();
}

// Rules: 609.7a, 602.2
// Given: player 0 controls Grizzly Bears and Pilgrim of Justice ("{W}, Sacrifice this
// creature: The next time a red source of your choice would deal damage this turn, prevent that
// damage.").
// When: player 1 Bolts the Bears and player 0 activates the Pilgrim.
// Expect: the Bears have no damage; the Pilgrim is in the graveyard.
#[test]
fn r609_7a_pilgrim_of_justice_protects_a_creature_from_red() {
    let mut t = board(&["Grizzly Bears", "Pilgrim of Justice"], &[], &[]);
    let (bears, pilgrim) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Pilgrim of Justice"));
    bolt(&mut t, Target::Object(bears));
    t.mana(0, "{W}");
    protect(&mut t, activate(pilgrim, 1, "W", vec![]), None);
    cite!(["609.7a"]; assert_eq!(t.g.obj(bears).damage, 0));
    t.expect().rules(["602.2"]).zone(0, Zone::Graveyard, &["Pilgrim of Justice"]).check();
}

// Rules: 609.7a, 615.1
// Given: player 0 controls Grizzly Bears and two Auriok Replicas ("{W}, Sacrifice this
// creature: Prevent all damage a source of your choice would deal to you this turn.").
// When: player 1 Bolts the Bears and player 0 sacrifices a Replica; then player 1 Bolts player
// 0 and player 0 sacrifices the other.
// Expect: the Bears die (the shield is only for damage to its controller); player 0 takes
// nothing from the second Bolt.
#[test]
fn r615_1_auriok_replica_only_damage_to_you() {
    let mut t = board(&["Grizzly Bears", "Auriok Replica", "Auriok Replica"], &[], &[]);
    let bears = t.find_in_battlefield("Grizzly Bears");
    let replicas: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Auriok Replica").collect();
    bolt(&mut t, Target::Object(bears));
    let spell = t.g.stack[0];
    t.mana(0, "{W}");
    protect(&mut t, activate(replicas[0], 0, "W", vec![]), Some(spell));
    cite!(["615.1"]; assert!(!t.g.battlefield.contains(&bears)));
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    t.mana(0, "{W}");
    protect(&mut t, activate(replicas[1], 0, "W", vec![]), Some(spell));
    t.expect().rules(["609.7a"]).life(0, 20).zone(0, Zone::Graveyard, &["Auriok Replica", "Auriok Replica", "Grizzly Bears"]).check();
}

// Rules: 122.1, 609.7a
// Given: player 0 holds Consulate Surveillance ("When this enchantment enters, you get
// {E}{E}{E}{E}. / Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a
// source of your choice.").
// When: they cast it; player 1 Bolts player 0 twice, and player 0 pays two energy each time.
// Expect: four energy, then two, then none; player 0 takes no damage; a third activation is
// refused.
#[test]
fn r122_1_consulate_surveillance_pays_energy() {
    let mut t = board(&[], &["Consulate Surveillance"], &[]);
    let card = t.find_in(0, Zone::Hand, "Consulate Surveillance");
    t.mana(0, "{3}{W}");
    t.g.act(0, paid("CCCW", Move::Cast { card, targets: vec![] })).unwrap();
    t.resolve();
    let energy = |t: &T| t.g.counters(Target::Player(0)).get("energy").copied().unwrap_or(0);
    cite!(["122.1"]; assert_eq!(energy(&t), 4));
    let surveillance = t.find_in_battlefield("Consulate Surveillance");
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    protect(&mut t, activate(surveillance, 1, "", vec![]), Some(spell));
    cite!(["122.1"]; assert_eq!(energy(&t), 2));
    bolt(&mut t, Target::Player(0));
    let spell = t.g.stack[0];
    protect(&mut t, activate(surveillance, 1, "", vec![]), Some(spell));
    cite!(["122.1"]; assert_eq!(energy(&t), 0));
    cite!(["122.1"]; refused("player 0 can't have 2 energy counters removed to pay this cost (118.3, 118.10)"): t.g.clone().act(0, activate(surveillance, 1, "", vec![])));
    t.expect().rules(["609.7a"]).life(0, 20).check();
}
