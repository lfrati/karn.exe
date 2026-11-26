//! CR 118.9: a permanent card's own alternative cost ("You may pay … rather than pay this
//! spell's mana cost") is a way to cast it, which functions as it is cast (113.6d), as an
//! instant's or sorcery's does. The permanent it becomes keeps its other abilities.
use crate::support::{cite, mana_pool, paid, refused};
use game::announcement::CastCost;
use game::state::{Answer, Choice, Decision};
use game::{CardDef, Game, Move, ObjId, Zone};

const BORDERPOST: usize = 0;
const SEPHARA: usize = 1;
const VALKYRIE: usize = 2;
const VIRTUE: usize = 3;
const DRYAD: usize = 4;
const TITAN: usize = 5;
const DELRAICH: usize = 6;
const PLAINS: usize = 7;
const FLYER: usize = 8;
const BEAR: usize = 9;
const ANGEL_CARD: usize = 10;
const GREEN: usize = 11;
const RELIC: usize = 12;
const KNIGHT: usize = 13;
const LASHKNIFE: usize = 14;
const LEGATE: usize = 15;
const RIDER: usize = 16;
const BRINGER: usize = 17;
const SWAMP: usize = 18;

fn game() -> Game {
    let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
    let real = |name: &str| CardDef::from_face(faces.iter().find(|f| f.name == name).unwrap()).unwrap();
    let defs = vec![
        real("Fieldmist Borderpost"),
        real("Sephara, Sky's Blade"),
        real("Stalwart Valkyrie"),
        real("Force of Virtue"),
        real("Vine Dryad"),
        real("Salvage Titan"),
        real("Delraich"),
        CardDef::new("Plains", "", "Basic Land — Plains", "({T}: Add {W}.)", None).unwrap(),
        CardDef::new("Bird", "{W}", "Creature — Bird", "Flying", Some((1, 1))).unwrap(),
        CardDef::new("Bear", "{1}{G}", "Creature — Bear", "", Some((2, 2))).unwrap(),
        CardDef::new("Fallen Angel", "{W}", "Creature — Angel", "", Some((1, 1))).unwrap(),
        CardDef::new("Green Card", "{G}", "Sorcery", "You gain 1 life.", None).unwrap(),
        CardDef::new("Relic", "{1}", "Artifact", "", None).unwrap(),
        CardDef::new("Black Knight", "{B}", "Creature — Human Knight", "", Some((2, 2))).unwrap(),
        real("Lashknife"),
        real("Cho-Arrim Legate"),
        real("Allosaurus Rider"),
        real("Bringer of the Blue Dawn"),
        CardDef::new("Swamp", "", "Basic Land — Swamp", "({T}: Add {B}.)", None).unwrap(),
    ];
    for d in &defs { game::play::check(d).unwrap_or_else(|e| panic!("{}: {}", d.name(), e.0)); }
    let mut g = Game::new(defs, 2, 20);
    for p in 0..2 { for _ in 0..5 { g.put(p, PLAINS, Zone::Library); } }
    g
}
fn alternative(card: ObjId, paying: Vec<Vec<ObjId>>) -> Move {
    Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(paying, Box::new(Move::Cast { card, targets: vec![] }))))
}
fn resolve(g: &mut Game) { for _ in 0..g.players.len() { g.act(g.priority, Move::Pass).unwrap(); } }
/// Cards a cost puts into a graveyard together are ordered by their owner (404.3): as given.
fn order_graveyard(g: &mut Game) {
    if let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = g.decision.clone() {
        g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}
fn on_battlefield(g: &Game, def: usize) -> Option<ObjId> { g.battlefield.iter().copied().find(|o| g.obj(*o).card == Some(def)) }

#[test]
fn r118_9_a_borderpost_for_one_and_a_basic_land_returned_enters_tapped() {
    let mut g = game();
    let plains = g.put(0, PLAINS, Zone::Battlefield);
    let card = g.put(0, BORDERPOST, Zone::Hand);
    g.players[0].pool = mana_pool("C");
    g.act(0, paid("C", alternative(card, vec![vec![plains]]))).unwrap();
    cite!(["118.9"]; assert!(g.players[0].hand.iter().any(|o| g.obj(*o).card == Some(PLAINS)), "the Plains returned"));
    resolve(&mut g);
    let post = on_battlefield(&g, BORDERPOST).expect("the Borderpost resolved");
    // Uncited (card text): "This artifact enters tapped."
    assert!(g.obj(post).tapped);
}

#[test]
fn r118_9_sephara_for_w_taps_four_creatures_with_flying_however_new() {
    let mut g = game();
    let birds: Vec<_> = (0..4).map(|_| g.put(0, FLYER, Zone::Battlefield)).collect();
    let bear = g.put(0, BEAR, Zone::Battlefield);
    let card = g.put(0, SEPHARA, Zone::Hand);
    let mut wrong = birds[..3].to_vec();
    wrong.push(bear);
    let mut other = g.clone();
    g.players[0].pool = mana_pool("W");
    other.players[0].pool = mana_pool("W");
    refused(other.act(0, paid("W", alternative(card, vec![wrong]))), "Bear is not what that cost asks for");
    g.act(0, paid("W", alternative(card, vec![birds.clone()]))).unwrap();
    // tapping a creature for a cost other than {T} doesn't ask how long it has been controlled (302.6)
    for b in &birds { cite!(["118.9", "302.6"]; assert!(g.obj(*b).tapped)); }
    resolve(&mut g);
    assert!(on_battlefield(&g, SEPHARA).is_some());
}

#[test]
fn r118_9_stalwart_valkyrie_exiles_a_creature_card_from_its_casters_graveyard() {
    let mut g = game();
    let angel = g.put(0, ANGEL_CARD, Zone::Graveyard);
    let card = g.put(0, VALKYRIE, Zone::Hand);
    g.players[0].pool = mana_pool("CW");
    g.act(0, paid("CW", alternative(card, vec![vec![angel]]))).unwrap();
    cite!(["118.9"]; assert_eq!(g.exile.iter().filter(|o| g.obj(**o).card == Some(ANGEL_CARD)).count(), 1));
    resolve(&mut g);
    assert!(on_battlefield(&g, VALKYRIE).is_some());
}

#[test]
fn r118_9_force_of_virtue_is_cast_for_a_white_card_only_on_another_players_turn() {
    let mut g = game();
    let white = g.put(0, ANGEL_CARD, Zone::Hand);
    let card = g.put(0, VIRTUE, Zone::Hand);
    // on its caster's own turn the condition is not met (118.9b)
    let mut own = g.clone();
    refused(own.act(0, alternative(card, vec![vec![white]])), "the condition for that alternative cost is not true");
    g.active = 1;
    g.priority = 0;
    g.act(0, alternative(card, vec![vec![white]])).unwrap();
    cite!(["118.9b"]; assert!(g.exile.iter().any(|o| g.obj(*o).card == Some(ANGEL_CARD))));
    resolve(&mut g);
    assert!(on_battlefield(&g, VIRTUE).is_some());
}

#[test]
fn r118_9_vine_dryad_exiles_a_green_card_from_its_casters_hand_and_not_itself() {
    let mut g = game();
    let green = g.put(0, GREEN, Zone::Hand);
    let card = g.put(0, DRYAD, Zone::Hand);
    let mut other = g.clone();
    // the spell is on the stack as its cost is paid, not in the hand (601.2a)
    refused(other.act(0, alternative(card, vec![vec![card]])), "Vine Dryad is not what that cost asks for");
    g.act(0, alternative(card, vec![vec![green]])).unwrap();
    cite!(["118.9"]; assert!(g.exile.iter().any(|o| g.obj(*o).card == Some(GREEN))));
    resolve(&mut g);
    assert!(on_battlefield(&g, DRYAD).is_some());
}

#[test]
fn r118_9_salvage_titan_and_delraich_sacrifice_three_of_what_they_say() {
    let mut g = game();
    let relics: Vec<_> = (0..3).map(|_| g.put(0, RELIC, Zone::Battlefield)).collect();
    let card = g.put(0, TITAN, Zone::Hand);
    g.act(0, alternative(card, vec![relics.clone()])).unwrap();
    order_graveyard(&mut g);
    for r in &relics { cite!(["118.9", "701.21a"]; assert_eq!(g.obj(*r).zone, Zone::Gone)); }
    resolve(&mut g);
    assert!(on_battlefield(&g, TITAN).is_some());
    let knights: Vec<_> = (0..3).map(|_| g.put(0, KNIGHT, Zone::Battlefield)).collect();
    let bear = g.put(0, BEAR, Zone::Battlefield);
    let card = g.put(0, DELRAICH, Zone::Hand);
    let mut other = g.clone();
    // Bear is not black
    refused(other.act(0, alternative(card, vec![vec![knights[0], knights[1], bear]])), "Bear is not what that cost asks for");
    g.act(0, alternative(card, vec![knights.clone()])).unwrap();
    order_graveyard(&mut g);
    resolve(&mut g);
    cite!(["118.9"]; assert!(on_battlefield(&g, DELRAICH).is_some()));
}

#[test]
fn r118_9_lashknife_taps_a_creature_while_its_caster_controls_a_plains_and_enchants_its_target() {
    let mut g = game();
    let bear = g.put(0, BEAR, Zone::Battlefield);
    let tapped = g.put(0, KNIGHT, Zone::Battlefield);
    let card = g.put(0, LASHKNIFE, Zone::Hand);
    let cast = |card| Move::CastFor(CastCost::Alternative(0), Box::new(Move::WithCosts(vec![vec![tapped]],
        Box::new(Move::Cast { card, targets: vec![vec![game::Target::Object(bear)]] }))));
    // without a Plains the condition is not met (118.9b)
    refused(g.clone().act(0, cast(card)), "the condition for that alternative cost is not true");
    g.put(0, PLAINS, Zone::Battlefield);
    g.act(0, cast(card)).unwrap();
    cite!(["118.9"]; assert!(g.obj(tapped).tapped));
    assert!(!g.obj(bear).tapped);
    resolve(&mut g);
    let aura = on_battlefield(&g, LASHKNIFE).expect("Lashknife resolved");
    cite!(["303.4a"]; assert_eq!(g.obj(aura).attached_to, Some(game::Target::Object(bear))));
}

#[test]
fn r118_9_cho_arrim_legate_is_free_while_an_opponent_controls_a_swamp_and_its_caster_a_plains() {
    let mut g = game();
    g.put(0, PLAINS, Zone::Battlefield);
    let card = g.put(0, LEGATE, Zone::Hand);
    let free = |card| Move::CastFor(CastCost::Alternative(0), Box::new(Move::Cast { card, targets: vec![] }));
    // no opponent controls a Swamp (118.9b)
    refused(g.clone().act(0, free(card)), "the condition for that alternative cost is not true");
    g.put(1, SWAMP, Zone::Battlefield);
    g.act(0, free(card)).unwrap();
    resolve(&mut g);
    cite!(["118.9", "118.9b"]; assert!(on_battlefield(&g, LEGATE).is_some()));
}

#[test]
fn r118_9_allosaurus_rider_exiles_two_green_cards_from_its_casters_hand() {
    let mut g = game();
    let green = [g.put(0, GREEN, Zone::Hand), g.put(0, BEAR, Zone::Hand)];
    let white = g.put(0, ANGEL_CARD, Zone::Hand);
    let card = g.put(0, RIDER, Zone::Hand);
    // a white card is not green
    refused(g.clone().act(0, alternative(card, vec![vec![green[0], white]])), "Fallen Angel is not what that cost asks for");
    g.act(0, alternative(card, vec![green.to_vec()])).unwrap();
    for c in green { cite!(["118.9"]; assert_eq!(g.obj(c).zone, Zone::Gone)); }
    assert_eq!(g.exile.len(), 2);
    resolve(&mut g);
    assert!(on_battlefield(&g, RIDER).is_some());
}

#[test]
fn r118_9_a_bringer_is_cast_for_one_mana_of_each_color() {
    let mut g = game();
    let card = g.put(0, BRINGER, Zone::Hand);
    g.players[0].pool = mana_pool("WUBRG");
    g.act(0, paid("WUBRG", alternative(card, vec![]))).unwrap();
    cite!(["118.9"]; assert_eq!(g.players[0].pool.total(), 0));
    resolve(&mut g);
    assert!(on_battlefield(&g, BRINGER).is_some());
}
