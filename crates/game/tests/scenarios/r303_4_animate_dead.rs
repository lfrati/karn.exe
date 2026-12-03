//! Animate Dead and Dance of the Dead: an Aura spell that targets a creature card in a
//! graveyard (303.4a) and enters attached to it. Its trigger has it lose "enchant creature
//! card in a graveyard" and gain "enchant creature put onto the battlefield with this Aura",
//! return the card, and attach the Aura to the new object (400.7); when the Aura leaves the
//! battlefield, that creature's controller sacrifices it (603.7). The card's rulings: it can't
//! be attached to anything else afterwards, and if it can't legally enchant the returned
//! creature it is put into the graveyard and the creature is sacrificed.
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::Part;

fn resolve(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

fn named(g: &Game, name: &str) -> Option<ObjId> {
    g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == name)
}

/// Player 0 casts `aura` at player 1's creature card in a graveyard; the game, then the Aura
/// and the returned creature, if they are on the battlefield.
fn animate(aura: &str, buried: CardDef) -> (Game, Option<ObjId>, Option<ObjId>) {
    let name = buried.name().to_string();
    let bear = CardDef::new("Bear", "{0}", "Creature — Bear", "", Some((2, 2))).expect("bear");
    let unmake = CardDef::new("Unmake", "{0}", "Instant", "Destroy target permanent.", None).expect("unmake");
    let mut g = Game::new(vec![oracle(aura), buried, bear, unmake], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    let card = g.put(1, 1, Zone::Graveyard);
    g.put(0, 2, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let spell = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("BB");
    g.act(0, paid("BB", Move::Cast { card: spell, targets: vec![vec![Target::Object(card)]] })).unwrap();
    resolve(&mut g);
    let aura = g.battlefield.iter().copied().find(|o| g.obj(*o).chars.name == g.obj(spell).chars.name && g.controller(*o) == 0);
    let creature = named(&g, &name);
    (g, aura, creature)
}

fn unmake(g: &mut Game, target: ObjId) {
    let card = g.put(0, 3, Zone::Hand);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(target)]] }).unwrap();
    resolve(g);
}

fn ogre() -> CardDef {
    CardDef::new("Ogre", "{2}{R}", "Creature — Ogre", "Trample", Some((3, 3))).expect("ogre")
}

#[test]
fn r303_4f_animate_dead_returns_the_card_under_your_control_enchanted() {
    let (g, aura, ogre) = animate("Animate Dead", ogre());
    let (aura, ogre) = (aura.expect("the Aura stays"), ogre.expect("the Ogre returned"));
    cite!(["303.4a", "400.7"]; assert_eq!(g.attached_to(aura), Some(Target::Object(ogre))));
    cite!(["110.2a"]; assert_eq!(g.controller(ogre), 0));
    cite!(["613.4c"]; assert_eq!((g.power(ogre), g.toughness(ogre)), (Some(2), Some(3))));
    cite!(["303.4c"]; assert!(g.has(ogre, "Trample")));
}

#[test]
fn r303_4j_animate_dead_cannot_be_moved_to_another_creature() {
    let (mut g, aura, _) = animate("Animate Dead", ogre());
    let aura = aura.expect("the Aura stays");
    let bear = named(&g, "Bear").expect("bear");
    cite!(["303.4j", "702.5a"]; assert!(!g.attach(aura, Target::Object(bear))));
}

#[test]
fn r603_7_the_creature_is_sacrificed_when_animate_dead_leaves() {
    let (mut g, aura, ogre) = animate("Animate Dead", ogre());
    let (aura, ogre) = (aura.expect("the Aura stays"), ogre.expect("the Ogre returned"));
    unmake(&mut g, aura);
    cite!(["603.7c", "701.21a"]; assert!(!g.battlefield.contains(&ogre) && named(&g, "Ogre").is_none()));
    cite!(["400.3"]; assert!(g.players[1].graveyard.iter().any(|c| g.obj(*c).chars.name == "Ogre")));
}

#[test]
fn r303_4c_animate_dead_goes_to_the_graveyard_when_its_creature_dies() {
    let (mut g, aura, ogre) = animate("Animate Dead", ogre());
    let (aura, ogre) = (aura.expect("the Aura stays"), ogre.expect("the Ogre returned"));
    unmake(&mut g, ogre);
    cite!(["303.4c", "704.5m"]; assert!(!g.battlefield.contains(&aura)));
    cite!(["704.5m"]; assert!(g.players[0].graveyard.iter().any(|c| g.obj(*c).chars.name == "Animate Dead")));
}

#[test]
fn r303_4c_a_creature_it_cannot_enchant_is_sacrificed() {
    let knight = CardDef::new("Knight", "{W}{W}", "Creature — Knight", "Protection from black", Some((2, 2))).expect("knight");
    let (g, aura, knight) = animate("Animate Dead", knight);
    cite!(["702.16c", "704.5m"]; assert!(aura.is_none()));
    cite!(["603.7c"]; assert!(knight.is_none()));
    cite!(["400.3"]; assert!(g.players[1].graveyard.iter().any(|c| g.obj(*c).chars.name == "Knight")));
}

#[test]
fn r303_4f_dance_of_the_dead_puts_the_card_onto_the_battlefield_tapped() {
    let (g, aura, ogre) = animate("Dance of the Dead", ogre());
    let (aura, ogre) = (aura.expect("the Aura stays"), ogre.expect("the Ogre returned"));
    cite!(["303.4a", "400.7"]; assert_eq!(g.attached_to(aura), Some(Target::Object(ogre))));
    cite!(["110.5b"]; assert!(g.obj(ogre).tapped));
    cite!(["613.4c"]; assert_eq!((g.power(ogre), g.toughness(ogre), g.controller(ogre)), (Some(4), Some(4), 0)));
}

/// Pass until a decision for player 0 to pay, declaring no attackers; whether one came this turn.
fn to_payment(g: &mut Game) -> bool {
    let turn = g.turn;
    loop {
        match &g.decision {
            Some(Decision::Choose { player: 0, choice: Choice::Pay { .. } }) => return true,
            Some(Decision::Attackers { .. }) => g.act(g.priority, Move::Attack(vec![])).unwrap(),
            _ if g.turn != turn && g.part == Part::PrecombatMain => return false,
            _ => g.act(g.priority, Move::Pass).unwrap(),
        }
    }
}

#[test]
fn r502_3_dance_of_the_dead_untaps_only_if_its_controller_pays() {
    let (mut g, _, ogre) = animate("Dance of the Dead", ogre());
    let ogre = ogre.expect("the Ogre returned");
    // the other player's turn: not the upkeep of the enchanted creature's controller
    cite!(["503.1a"]; case: "the opponent's upkeep"; assert!(!to_payment(&mut g)));
    cite!(["503.1a"]; case: "the controller's upkeep"; assert!(to_payment(&mut g)));
    cite!(["502.3"]; assert!(g.obj(ogre).tapped));
    g.players[0].pool = mana_pool("BB");
    g.act(0, Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("BB")), tapped: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["118.12"]; assert!(!g.obj(ogre).tapped));
}

#[test]
fn r502_3_dance_of_the_dead_stays_tapped_unpaid() {
    let (mut g, _, ogre) = animate("Dance of the Dead", ogre());
    let ogre = ogre.expect("the Ogre returned");
    to_payment(&mut g);
    assert!(to_payment(&mut g));
    g.act(0, Move::Choose(Answer::No)).unwrap();
    resolve(&mut g);
    cite!(["502.3", "118.12"]; assert!(g.obj(ogre).tapped));
}
