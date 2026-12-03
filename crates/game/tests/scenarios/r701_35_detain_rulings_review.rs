//! More of detain (65482cf) past r701_35_detain_review, with the cards it runs that no test
//! named, on their rulings: a detained artifact that becomes a creature later can't attack,
//! and a land can't be targeted (Lyev Skyknight); its static abilities still apply;
//! an ability already on the stack resolves (Isperia's Skywatch); an attacking creature
//! detained stays in combat (New Prahv Guildmage); an attack trigger detains before blockers
//! (Archon of the Triumvirate); Martial Law detains anew each upkeep, the old one ending; "up to
//! two" detains each target and only an opponent's (Lyev Decree, Azorius Justiciar), and a
//! detained creature that leaves and returns is a new object (400.7). Every card is read from
//! its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Lyev Skyknight", "Isperia's Skywatch", "New Prahv Guildmage", "Archon of the Triumvirate", "Martial Law", "Lyev Decree", "Azorius Justiciar",
        "Mind Stone", "Ensoul Artifact", "Glorious Anthem", "Prodigal Sorcerer", "Giant Spider", "Grizzly Bears", "Craw Wurm", "Cloudshift", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// May it block player 0's Craw Wurm (509.1b)?
fn can_block(t: &T, o: ObjId) -> bool {
    let wurm = t.find_in(0, Zone::Battlefield, "Craw Wurm");
    !t.g.cant_block(o, wurm, &[o])
}

/// Player `p` activates the first ability of `source`, on a copy of the game.
fn activate(t: &T, p: usize, source: ObjId, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let mut g = t.g.clone();
    g.priority = p;
    g.act(p, Move::Activate { source, ability: 0, targets, paying: vec![] }).map(|_| ()).map_err(|e| e.to_string())
}

/// Player 0 casts a creature whose enters trigger targets; the trigger waits for its targets.
fn enters(t: &mut T, name: &str, mana: &str) {
    t.g.players[0].pool = mana_pool(mana);
    t.cast(0, name, vec![], mana_pool(mana)).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
}

// Rules: 701.35a, 115.1, 301.7
// Given: player 1 controls Mind Stone ("{T}: Add {C}. ...") and an Island and holds Ensoul
// Artifact ("Enchanted artifact is a creature with base power and toughness 5/5 in addition to
// its other types."); player 0 casts Lyev Skyknight ("When this creature enters, detain target
// nonland permanent an opponent controls.").
// When: its trigger targets the Island, refused; then the Mind Stone; on player 1's turn they
// Ensoul it.
// Expect: the Stone, now a 5/5 creature, can't attack (its ruling).
#[test]
fn r701_35a_lyev_skyknight_detains_a_noncreature_that_becomes_one() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Lyev Skyknight"]).battlefield(1, &["Mind Stone", "Island"]).hand(1, &["Ensoul Artifact"]).build();
    let (stone, island) = (t.find_in_battlefield("Mind Stone"), t.find_in(1, Zone::Battlefield, "Island"));
    enters(&mut t, "Lyev Skyknight", "CWU");
    cite!(["115.1"]; refused("it is a land"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(island)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(stone)]])).unwrap();
    t.resolve();
    t.to_no_combat(1, Part::PrecombatMain);
    t.g.players[1].pool = mana_pool("CU");
    t.cast(1, "Ensoul Artifact", vec![Tgt::Object(stone)], mana_pool("CU")).unwrap();
    t.resolve();
    cite!(["301.7"]; assert!(t.g.seen(stone, None).types.contains(&ir::CardType::Creature)));
    cite!(["701.35a"]; assert!(t.g.cant_attack(stone, Target::Player(0))));
}

// Rules: 701.35a, 604.1
// Given: player 1 controls Glorious Anthem ("Creatures you control get +1/+1.") and Grizzly
// Bears; player 0 casts Lyev Skyknight.
// When: it detains the Anthem.
// Expect: the Anthem's static ability still applies (its ruling): the Bears are 3/3.
#[test]
fn r604_1_a_detained_permanents_static_ability_still_applies() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Lyev Skyknight"]).battlefield(1, &["Glorious Anthem", "Grizzly Bears"]).build();
    let anthem = t.find_in_battlefield("Glorious Anthem");
    enters(&mut t, "Lyev Skyknight", "CWU");
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(anthem)]])).unwrap();
    t.resolve();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["604.1"]; assert_eq!((t.g.power(bears), t.g.toughness(bears)), (Some(3), Some(3))));
}

// Rules: 701.35a, 113.7a
// Given: player 1 controls Prodigal Sorcerer ("{T}: This creature deals 1 damage to any
// target."); player 0 casts Isperia's Skywatch ("When this creature enters, detain target
// creature an opponent controls.").
// When: it targets the Sorcerer; player 1 activates it at player 0 in response.
// Expect: the ability already on the stack resolves (its ruling): player 0 at 19; afterwards
// the Sorcerer can't be activated.
#[test]
fn r113_7a_an_ability_on_the_stack_survives_the_detain() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Isperia's Skywatch"]).battlefield(1, &["Prodigal Sorcerer"]).build();
    let sorcerer = t.find_in_battlefield("Prodigal Sorcerer");
    enters(&mut t, "Isperia's Skywatch", "CCCCCU");
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(sorcerer)]])).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Activate { source: sorcerer, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    t.resolve();
    cite!(["113.7a"]; assert_eq!(t.g.players[0].life, 19));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["701.35a"]; refused("prohibits activating that ability"): activate(&t, 1, sorcerer, vec![vec![Target::Player(0)]]));
}

// Rules: 701.35a, 506.4
// Given: it is player 1's turn; player 1 controls Grizzly Bears; player 0 controls New Prahv
// Guildmage ("... {3}{W}{U}: Detain target nonland permanent an opponent controls.").
// When: the Bears attack player 0; player 0 detains them in the declare attackers step and
// doesn't block.
// Expect: the Bears stay attacking (its ruling) and deal 2: player 0 at 18.
#[test]
fn r506_4_an_attacking_creature_detained_stays_in_combat() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears"]).battlefield(0, &["New Prahv Guildmage"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let mut detained = false;
    for _ in 0..60 {
        match t.g.asked() {
            Some((1, Asked::Attackers(_))) => { t.g.act(1, Move::Attack(vec![(bears, Target::Player(0))])).unwrap(); }
            Some((0, Asked::Priority)) if t.g.part == Part::DeclareAttackers && !detained && t.g.stack.is_empty() => {
                t.g.players[0].pool = mana_pool("CCCWU");
                t.activate(0, "New Prahv Guildmage", 1, vec![Tgt::Object(bears)], mana_pool("CCCWU")).unwrap();
                detained = true;
            }
            Some((p, Asked::Priority)) if t.g.part == Part::PostcombatMain => { let _ = p; break; }
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            Some((0, Asked::Blockers { .. })) => { t.g.act(0, Move::Block(vec![])).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    assert!(detained, "the Bears were never detained");
    cite!(["506.4", "701.35a"]; assert_eq!(t.g.players[0].life, 18));
}

// Rules: 701.35a, 508.1m
// Given: player 0 controls Archon of the Triumvirate (4/5 flying; "Whenever this creature
// attacks, detain up to two target nonland permanents your opponents control."); player 1
// controls Giant Spider (2/4 reach) and Mind Stone.
// When: the Archon attacks and detains the Spider and the Stone.
// Expect: the Spider can't block it (its ruling: detained before blockers are chosen); player 1
// at 16; the Stone can't be tapped for mana.
#[test]
fn r508_1m_archon_detains_before_blockers() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Archon of the Triumvirate"]).battlefield(1, &["Giant Spider", "Mind Stone"]).build();
    let (archon, spider, stone) = (t.find_in_battlefield("Archon of the Triumvirate"), t.find_in_battlefield("Giant Spider"), t.find_in_battlefield("Mind Stone"));
    let mut stone_checked = false;
    for _ in 0..60 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => { t.g.act(0, Move::Attack(vec![(archon, Target::Player(1))])).unwrap(); }
            Some((0, Asked::Targets { .. })) => { t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(spider), Target::Object(stone)]])).unwrap(); }
            Some((p, Asked::Priority)) if t.g.part == Part::PostcombatMain => { let _ = p; break; }
            Some((p, Asked::Priority)) => {
                if t.g.part == Part::DeclareAttackers && t.g.stack.is_empty() && !stone_checked {
                    cite!(["508.1m", "701.35a"]; assert!(t.g.cant_block(spider, archon, &[spider])));
                    cite!(["701.35a"]; refused("prohibits activating that ability"): activate(&t, 1, stone, vec![]));
                    stone_checked = true;
                }
                t.g.act(p, Move::Pass).unwrap();
            }
            // the Spider, player 1's only creature, can't block: no blockers are asked for
            Some((1, Asked::Blockers { .. })) => panic!("player 1 was asked to block with the detained Spider"),
            other => panic!("{other:?}"),
        }
    }
    assert!(stone_checked);
    cite!(["510.2"]; assert_eq!(t.g.players[1].life, 16));
}

/// Passes, attacking and blocking with nothing, until player 0 is asked for Martial Law's targets.
fn to_martial_law(t: &mut T) {
    for _ in 0..2000 {
        match t.g.asked() {
            Some((0, Asked::Targets { .. })) => return,
            _ => match t.g.decision.clone() {
                Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
                Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
                _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
            },
        }
    }
    panic!("Martial Law never triggered");
}

// Rules: 701.35a, 611.2b
// Given: player 0 controls Martial Law ("At the beginning of your upkeep, detain target creature
// an opponent controls.") and Craw Wurm; player 1 controls Grizzly Bears and Prodigal Sorcerer.
// When: at player 0's upkeep it detains the Bears; at the next one, the Sorcerer.
// Expect: the Bears can't attack on player 1's turn; at player 0's next turn the Bears are free
// and the Sorcerer detained.
#[test]
fn r611_2b_martial_law_detains_anew_each_upkeep() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Martial Law", "Craw Wurm"]).battlefield(1, &["Grizzly Bears", "Prodigal Sorcerer"]).build();
    let (bears, sorcerer) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Prodigal Sorcerer"));
    to_martial_law(&mut t);
    cite!(["701.35a"]; assert_eq!((t.g.active, t.g.part), (0, Part::Upkeep)));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.resolve();
    cite!(["701.35a"]; assert!(!can_block(&t, bears)));
    t.to_no_combat(1, Part::PrecombatMain);
    cite!(["701.35a"]; assert!(t.g.cant_attack(bears, Target::Player(0))));
    to_martial_law(&mut t);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(sorcerer)]])).unwrap();
    t.resolve();
    cite!(["611.2b"]; assert_eq!((can_block(&t, bears), can_block(&t, sorcerer)), (true, false)));
}

// Rules: 701.35a, 115.1, 400.7
// Given: player 0 controls Craw Wurm and holds Lyev Decree ("Detain up to two target creatures
// your opponents control."); player 1 controls two Grizzly Bears and holds Cloudshift ("Exile
// target creature you control, then return that card to the battlefield under your control.").
// When: player 0 targets their own Wurm, refused; then both Bears; player 1 Cloudshifts one.
// Expect: both are detained; the one that returned is a new object, free to block.
#[test]
fn r400_7_lyev_decree_detains_two_and_a_returned_one_is_new() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Craw Wurm"]).hand(0, &["Lyev Decree"]).battlefield(1, &["Grizzly Bears", "Grizzly Bears"]).hand(1, &["Cloudshift"]).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    let decree = t.find_in(0, Zone::Hand, "Lyev Decree");
    t.g.players[0].pool = mana_pool("CW");
    cite!(["115.1"]; refused("the target is one an opponent controls, and you control it"): t.g.clone().act(0, paid("CW", Move::Cast { card: decree, targets: vec![vec![Target::Object(wurm)]] })));
    t.g.act(0, paid("CW", Move::Cast { card: decree, targets: vec![vec![Target::Object(bears[0]), Target::Object(bears[1])]] })).unwrap();
    t.resolve();
    cite!(["701.35a"]; assert_eq!((can_block(&t, bears[0]), can_block(&t, bears[1])), (false, false)));
    t.g.act(0, Move::Pass).unwrap();
    t.g.players[1].pool = mana_pool("W");
    t.cast(1, "Cloudshift", vec![Tgt::Object(bears[0])], mana_pool("W")).unwrap();
    t.resolve();
    let back = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Grizzly Bears" && **o != bears[1]).unwrap();
    cite!(["400.7"]; assert_eq!((can_block(&t, back), can_block(&t, bears[1])), (true, false)));
}

// Rules: 701.35a, 115.1
// Given: player 0 controls Craw Wurm; player 1 controls two Grizzly Bears; player 0 casts Azorius
// Justiciar ("When this creature enters, detain up to two target creatures your opponents
// control.").
// When: its trigger targets one Bears.
// Expect: that one can't block; the other can.
#[test]
fn r115_1_azorius_justiciar_detains_only_what_it_targets() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Craw Wurm"]).hand(0, &["Azorius Justiciar"]).battlefield(1, &["Grizzly Bears", "Grizzly Bears"]).build();
    let bears: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    enters(&mut t, "Azorius Justiciar", "CCWW");
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears[1])]])).unwrap();
    t.resolve();
    cite!(["701.35a", "115.1"]; assert_eq!((can_block(&t, bears[0]), can_block(&t, bears[1])), (true, false)));
}
