//! More of "if it was a creature" (2595345), past r608_2h_if_it_was_a_creature, on the cards'
//! rulings and the rules around the trigger:
//! - a stolen Fang returns under the control of the player who controlled him (603.3a), a
//!   stolen Infernal Vessel or Enduring Vitality under its owner's;
//! - Enduring Vitality returns without its creature types;
//! - a token copy of Enduring Curiosity doesn't return;
//! - a card exiled from the graveyard before the trigger resolves stays in exile (400.7);
//! - Avacyn's Collar asks what the creature was on the battlefield, not what the card is.
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use game::binding::{Kind, Value};
use ir::{CardType, Subtype};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Fang, Roku's Companion", "Infernal Vessel", "Enduring Vitality", "Enduring Curiosity", "Avacyn's Collar", "Act of Treason", "Murder",
        "Cackling Counterpart", "Tormod's Crypt", "Xenograft", "Raging Goblin"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass, answering what the cards ask (cards into a graveyard in the order offered, Human for
/// a creature type), until priority with an empty stack.
fn settle(t: &mut T) {
    loop {
        match t.settle() {
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Question(p, Asked::Value { kind: Kind::CreatureType, .. }) => {
                t.g.act(p, Move::Choose(Answer::Value(Value::CreatureType(Subtype::from_name("Human").unwrap())))).unwrap();
            }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

fn named(t: &T, zone_of: &[ObjId], name: &str) -> Vec<ObjId> {
    zone_of.iter().copied().filter(|o| t.g.obj(*o).chars.name == name).collect()
}

fn subtypes(t: &T, o: ObjId) -> Vec<String> {
    t.g.seen(o, None).subtypes.iter().map(|s| s.name().to_owned()).collect()
}

// Rules: 603.3a, 608.2h, 110.2
// Given: player 0 owns Fang, Roku's Companion ("When Fang dies, if he wasn't a Spirit, return
// this card to the battlefield under your control. He's a Spirit in addition to his other
// types."), Infernal Vessel ("... return it to the battlefield under its owner's control ...")
// and Enduring Vitality ("... return it to the battlefield under its owner's control. It's an
// enchantment. (It's not a creature.)"); player 1 holds Act of Treason and Murder.
// When: on player 1's turn, player 1 takes each with Act of Treason and destroys it with Murder.
// Expect: Fang's trigger is player 1's, so he returns under player 1's control, a Spirit; the
// Vessel and Vitality return under their owner's control, player 0's.
#[test]
fn r603_3a_a_stolen_permanent_returns_under_whose_control_its_text_says() {
    for (card, returns_to) in [("Fang, Roku's Companion", 1), ("Infernal Vessel", 0), ("Enduring Vitality", 0)] {
        let mut t = Board::new(2).fill(5).active(1).at(Part::PrecombatMain).battlefield(0, &[card]).hand(1, &["Act of Treason", "Murder"]).build();
        let it = t.find_in(0, Zone::Battlefield, card);
        t.mana(1, "{2}{R}").cast(1, "Act of Treason", vec![Tgt::Object(it)], mana_pool("{2}{R}")).unwrap();
        settle(&mut t);
        assert_eq!(t.g.controller(it), 1, "{card}: Act of Treason took it");
        t.mana(1, "{1}{B}{B}").cast(1, "Murder", vec![Tgt::Object(it)], mana_pool("{1}{B}{B}")).unwrap();
        settle(&mut t);
        let back = named(&t, &t.g.battlefield, card);
        cite!(["603.3a", "110.2"]; case: card; assert_eq!(back.iter().map(|o| t.g.controller(*o)).collect::<Vec<_>>(), [returns_to]));
        cite!(["400.7", "608.2h"]; case: card; assert_eq!(t.g.obj(back[0]).owner, 0));
    }
}

// Rules: 608.2h, 205.3d
// Given: player 0 controls Enduring Vitality (an Enchantment Creature — Elk Glimmer) and holds
// Murder.
// When: player 0 destroys it.
// Expect: it returns an enchantment with no creature types, Elk and Glimmer being creature
// types (its ruling).
#[test]
fn r205_3d_enduring_vitality_returns_without_its_creature_types() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Enduring Vitality"]).hand(0, &["Murder"]).build();
    let vitality = t.find_in(0, Zone::Battlefield, "Enduring Vitality");
    cite!(["205.3d"]; assert_eq!(subtypes(&t, vitality), ["Elk", "Glimmer"]));
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(vitality)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    let back = t.find_in(0, Zone::Battlefield, "Enduring Vitality");
    cite!(["608.2h"]; assert_eq!(t.g.seen(back, None).types, vec![CardType::Enchantment]));
    cite!(["205.3d"]; assert_eq!(subtypes(&t, back), Vec::<String>::new()));
}

// Rules: 111.7, 704.5d, 608.2h
// Given: player 0 controls Enduring Curiosity and holds Cackling Counterpart ("Create a token
// that's a copy of target creature you control.") and Murder.
// When: player 0 copies Curiosity and destroys the token.
// Expect: the token doesn't return (its ruling): player 0 controls only the original
// Curiosity, and no token is left in any zone.
#[test]
fn r111_7_a_token_copy_of_enduring_curiosity_doesnt_return() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Enduring Curiosity"]).hand(0, &["Cackling Counterpart", "Murder"]).build();
    let curiosity = t.find_in(0, Zone::Battlefield, "Enduring Curiosity");
    t.mana(0, "{1}{U}{U}").cast(0, "Cackling Counterpart", vec![Tgt::Object(curiosity)], mana_pool("{1}{U}{U}")).unwrap();
    settle(&mut t);
    let copies = named(&t, &t.g.battlefield, "Enduring Curiosity");
    let token = *copies.iter().find(|o| t.g.obj(**o).token()).expect("the token copy");
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(token)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    cite!(["111.7", "608.2h"]; assert_eq!(named(&t, &t.g.battlefield, "Enduring Curiosity"), [curiosity]));
    cite!(["704.5d"]; assert!(named(&t, &t.g.players[0].graveyard, "Enduring Curiosity").is_empty()));
}

// Rules: 400.7, 608.2b
// Given: player 0 controls Enduring Curiosity and Tormod's Crypt ("{T}, Sacrifice this
// artifact: Exile all cards from target player's graveyard.") and holds Murder.
// When: player 0 destroys Curiosity; with its trigger on the stack, player 0 exiles their own
// graveyard with the Crypt.
// Expect: the card in exile is a new object: the trigger returns nothing and Curiosity stays
// in exile.
#[test]
fn r400_7_enduring_curiosity_exiled_before_its_trigger_resolves_stays_exiled() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Enduring Curiosity", "Tormod's Crypt"]).hand(0, &["Murder"]).build();
    let (curiosity, crypt) = (t.find_in(0, Zone::Battlefield, "Enduring Curiosity"), t.find_in(0, Zone::Battlefield, "Tormod's Crypt"));
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(curiosity)], mana_pool("{1}{B}{B}")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    assert!(matches!(t.g.asked(), Some((0, Asked::Priority))) && t.g.stack.len() == 1, "Curiosity's trigger waits: {:?}", t.g.asked());
    t.g.act(0, Move::Activate { source: crypt, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    settle(&mut t);
    cite!(["400.7", "608.2b"]; assert!(named(&t, &t.g.battlefield, "Enduring Curiosity").is_empty()));
    cite!(["400.7"]; assert_eq!(named(&t, &t.g.exile, "Enduring Curiosity").len(), 1));
}

// Rules: 608.2h, 603.10a
// Given: player 0 controls Avacyn's Collar ("Whenever equipped creature dies, if it was a
// Human, create a 1/1 white Spirit creature token with flying.") attached to Raging Goblin (a
// Goblin Berserker), and casts Xenograft ("As this enchantment enters, choose a creature type.
// Each creature you control is the chosen type in addition to its other types."), choosing
// Human.
// When: player 0 destroys the Goblin with Murder.
// Expect: on the battlefield it was a Human, so a Spirit is made, though the card in the
// graveyard isn't one (its ruling).
#[test]
fn r608_2h_avacyns_collar_asks_what_the_creature_was_on_the_battlefield() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Avacyn's Collar", "Raging Goblin"]).hand(0, &["Xenograft", "Murder"]).build();
    let (collar, goblin) = (t.find_in(0, Zone::Battlefield, "Avacyn's Collar"), t.find_in(0, Zone::Battlefield, "Raging Goblin"));
    assert!(t.g.attach(collar, Target::Object(goblin)));
    t.mana(0, "{4}{U}").cast(0, "Xenograft", vec![], mana_pool("{4}{U}")).unwrap();
    settle(&mut t);
    cite!(["205.3d"]; assert!(subtypes(&t, goblin).contains(&"Human".to_owned())));
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(goblin)], mana_pool("{1}{B}{B}")).unwrap();
    settle(&mut t);
    let card = named(&t, &t.g.players[0].graveyard, "Raging Goblin");
    assert!(!subtypes(&t, card[0]).contains(&"Human".to_owned()), "the card in the graveyard isn't a Human");
    let spirits = t.g.battlefield.iter().filter(|o| t.g.obj(**o).token() && subtypes(&t, **o).contains(&"Spirit".to_owned())).count();
    cite!(["608.2h", "603.10a"]; assert_eq!(spirits, 1));
}
