//! Umbra armor (702.89a): "If enchanted permanent would be destroyed, instead remove all damage
//! marked on it and destroy this Aura." Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::operation::{ReplacementEffect, ReplacementId};
use game::state::{Answer, Choice, Decision};
use game::{Game, Move, ObjId, Target, Zone};

const BEARS: usize = 0;
const BOAR: usize = 1;
const HYENA: usize = 2;
const MURDER: usize = 3;
const WRATH: usize = 4;
const SHOCK: usize = 5;
const PLANAR: usize = 6;
const PLAINS: usize = 7;

/// Grizzly Bears; Boar Umbra and Hyena Umbra (Enchant creature, +3/+3 and +1/+1 with first
/// strike, umbra armor); Murder ("Destroy target creature."); Wrath of God ("Destroy all
/// creatures. They can't be regenerated."); Shock; Planar Cleansing ("Destroy all nonland
/// permanents."); Plains.
fn setup() -> Game {
    let defs: Vec<_> = ["Grizzly Bears", "Boar Umbra", "Hyena Umbra", "Murder", "Wrath of God", "Shock", "Planar Cleansing", "Plains"]
        .into_iter().map(oracle).collect();
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, PLAINS, Zone::Library); } }
    while g.part != ir::Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    g
}
/// Player 0's Bears, enchanted with each of these Auras of theirs.
fn enchanted(g: &mut Game, auras: &[usize]) -> (ObjId, Vec<ObjId>) {
    let bears = g.put(0, BEARS, Zone::Battlefield);
    let auras = auras.iter().map(|def| {
        let aura = g.put(0, *def, Zone::Battlefield);
        assert!(g.attach(aura, Target::Object(bears)));
        aura
    }).collect();
    (bears, auras)
}
/// Player 0 casts this spell, targeting `target` if any, and both players pass.
fn cast(g: &mut Game, def: usize, cost: &str, target: Option<ObjId>) {
    let card = g.put(0, def, Zone::Hand);
    g.players[0].pool = mana_pool(cost);
    let targets = target.map(|t| vec![vec![Target::Object(t)]]).unwrap_or_default();
    g.act(0, paid(cost, Move::Cast { card, targets })).unwrap();
    for _ in 0..2 { g.act(g.priority, Move::Pass).unwrap(); }
}
fn offered(g: &Game) -> Vec<ReplacementId> {
    match &g.decision {
        Some(Decision::Choose { player: 0, choice: Choice::Replacement { among, .. } }) => among.clone(),
        other => panic!("a replacement choice, not {other:?}"),
    }
}
fn graveyard(g: &Game) -> Vec<usize> {
    let mut defs: Vec<_> = g.players[0].graveyard.iter().filter_map(|c| g.obj(*c).card).collect();
    defs.sort();
    defs
}

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Boar Umbra", "Hyena Umbra", "Eland Umbra", "Drake Umbra", "Snake Umbra", "Spider Umbra", "Felidar Umbra"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_89a_the_aura_is_destroyed_instead_of_the_enchanted_creature() {
    let mut g = setup();
    let (bears, _) = enchanted(&mut g, &[BOAR]);
    cite!(["702.89a"]; assert_eq!(g.power(bears), Some(5)));
    cast(&mut g, MURDER, "CBB", Some(bears));
    cite!(["702.89a", "614.6"]; assert!(g.battlefield.contains(&bears)));
    cite!(["702.89a"]; assert_eq!(graveyard(&g), vec![BOAR, MURDER]));
    // umbra armor is not regeneration: the creature is not tapped (ruling)
    cite!(["702.89a", "701.19a"]; assert_eq!((g.power(bears), g.obj(bears).tapped), (Some(2), false)));
}

#[test]
fn r702_89a_lethal_damage_is_removed_from_the_enchanted_creature() {
    let mut g = setup();
    let (bears, _) = enchanted(&mut g, &[HYENA]);
    cast(&mut g, SHOCK, "R", Some(bears));
    cite!(["702.89a"]; assert_eq!(g.obj(bears).damage, 2));
    // 4 damage on a 3/3: the state-based action would destroy it (704.5g)
    cast(&mut g, SHOCK, "R", Some(bears));
    cite!(["702.89a", "704.5g"]; assert!(g.battlefield.contains(&bears)));
    cite!(["702.89a"]; assert_eq!((g.obj(bears).damage, g.toughness(bears)), (0, Some(2))));
    cite!(["702.89a"]; assert_eq!(graveyard(&g), vec![HYENA, SHOCK, SHOCK]));
}

#[test]
fn r702_89a_it_applies_when_the_creature_cant_be_regenerated() {
    let mut g = setup();
    let (bears, _) = enchanted(&mut g, &[BOAR]);
    let theirs = g.put(1, BEARS, Zone::Battlefield);
    cast(&mut g, WRATH, "CCWW", None);
    cite!(["702.89a", "701.19c"]; assert!(g.battlefield.contains(&bears) && !g.battlefield.contains(&theirs)));
    cite!(["702.89a"]; assert_eq!(graveyard(&g), vec![BOAR, WRATH]));
}

#[test]
fn r702_89a_an_aura_destroyed_by_the_same_action_still_saves_it() {
    let mut g = setup();
    let (bears, _) = enchanted(&mut g, &[BOAR]);
    cast(&mut g, PLANAR, "CCCWWW", None);
    // destroyed in two ways at once, the Aura is destroyed once (ruling)
    cite!(["702.89a"]; assert!(g.battlefield.contains(&bears)));
    cite!(["702.89a"]; assert_eq!(graveyard(&g), vec![BOAR, PLANAR]));
}

#[test]
fn r616_1_its_controller_chooses_which_umbra_armor_applies() {
    let mut g = setup();
    let (bears, auras) = enchanted(&mut g, &[BOAR, HYENA]);
    cast(&mut g, MURDER, "CBB", Some(bears));
    let among = offered(&g);
    cite!(["702.89a", "616.1"]; assert_eq!(among.iter().map(|id| id.source).collect::<Vec<_>>(), auras));
    let hyena = among.iter().find(|id| id.source == auras[1]).unwrap().clone();
    g.act(0, Move::Choose(Answer::Replacement(hyena))).unwrap();
    // only one of them is destroyed (ruling)
    cite!(["702.89a", "616.1f"]; assert!(g.battlefield.contains(&bears) && g.battlefield.contains(&auras[0])));
    cite!(["702.89a"]; assert_eq!(graveyard(&g), vec![HYENA, MURDER]));
    cite!(["702.89a"]; assert_eq!(g.power(bears), Some(5)));
}

#[test]
fn r616_1_a_regeneration_shield_or_umbra_armor() {
    let mut g = setup();
    let (bears, auras) = enchanted(&mut g, &[BOAR]);
    g.regenerate(bears);
    let mut umbra = g.clone();
    cast(&mut g, MURDER, "CBB", Some(bears));
    let shield = ReplacementId { source: bears, effect: ReplacementEffect::Regeneration };
    cite!(["701.19a", "702.89a", "616.1"]; assert!(offered(&g).contains(&shield) && offered(&g).len() == 2));
    cite!(["616.1"]; refused("choose one of the replacement effects that apply (616.1)"):
        g.clone().act(0, Move::Choose(Answer::Replacement(ReplacementId { source: auras[0], effect: ReplacementEffect::Regeneration }))));
    g.act(0, Move::Choose(Answer::Replacement(shield))).unwrap();
    cite!(["701.19a", "616.1f"]; assert_eq!((g.obj(bears).tapped, g.battlefield.contains(&auras[0])), (true, true)));
    // the other way: the Aura is destroyed and the shield stays
    cast(&mut umbra, MURDER, "CBB", Some(bears));
    let aura = offered(&umbra).into_iter().find(|id| id.source == auras[0]).unwrap();
    umbra.act(0, Move::Choose(Answer::Replacement(aura))).unwrap();
    cite!(["702.89a", "616.1f"]; assert_eq!((umbra.obj(bears).tapped, umbra.battlefield.contains(&bears), graveyard(&umbra)), (false, true, vec![BOAR, MURDER])));
}
