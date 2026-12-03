//! Sample review of "sacrifice, discard or exile X as a cost" (149c942): ten of the cards newly
//! running that no test named, each on what its cost accepts and on the X its effect reads:
//! Skeletal Scrying, Restless Dreams, Sickening Dreams, Turbulent Dreams, Haunting Misery,
//! Immoral Bargain, Chill Haunting, Copper-Leaf Angel, Scorched Earth and Necropolis Fiend.
//! Every card is read from its Oracle text.
use crate::support::*;

const CARDS: [&str; 10] = ["Skeletal Scrying", "Restless Dreams", "Sickening Dreams", "Turbulent Dreams", "Haunting Misery", "Immoral Bargain",
    "Chill Haunting", "Copper-Leaf Angel", "Scorched Earth", "Necropolis Fiend"];

#[test]
fn the_cards_of_these_tests_run() {
    for name in CARDS.into_iter().chain(["Grizzly Bears", "Memnite", "Shock", "Craw Wurm", "Hill Giant", "Lightning Bolt", "Plains", "Mountain", "Island"]) {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Cards that go to a graveyard together do so in an order their owner chooses (404.3).
fn order_graveyard(t: &mut T) {
    while let Some(Decision::Choose { player, choice: Choice::OrderCards { cards, .. } }) = t.g.decision.clone() {
        t.g.act(player, Move::Choose(Answer::Objects(cards))).unwrap();
    }
}

/// Player 0 casts `name` from their hand with this X, paying these objects for its cost, with
/// these targets.
fn cast(t: &mut T, name: &str, mana: &str, x: u32, paying: Vec<ObjId>, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let card = t.find_in(0, Zone::Hand, name);
    t.g.players[0].pool = mana_pool(mana);
    t.g.act(0, Move::WithX(x, Box::new(paid(mana, Move::WithCosts(vec![paying], Box::new(Move::Cast { card, targets })))))).map(|_| ())
}

fn finish(t: &mut T) {
    order_graveyard(t);
    t.resolve();
    order_graveyard(t);
}

fn in_graveyard(t: &T, name: &str) -> ObjId { t.find_in(0, Zone::Graveyard, name) }
fn in_hand(t: &T, name: &str) -> ObjId { t.find_in(0, Zone::Hand, name) }

// Rules: 601.2h, 107.3a
// Given: player 0 holds Skeletal Scrying ({X}{B}, "As an additional cost to cast this spell,
// exile X cards from your graveyard. / You draw X cards and you lose X life.") with Grizzly
// Bears and Shock in their graveyard.
// When: they cast it with X = 3; then with X = 2, exiling both.
// Expect: X = 3 is refused (only two cards); with X = 2 they draw two and lose 2.
#[test]
fn r107_3a_skeletal_scrying_draws_and_loses_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Skeletal Scrying"]).graveyard(0, &["Grizzly Bears", "Shock"]).build();
    let cards = vec![in_graveyard(&t, "Grizzly Bears"), in_graveyard(&t, "Shock")];
    cite!(["601.2h"]; refused("that selection does not satisfy the cost, which asks for exactly 3 card(s): 2 chosen (601.2h, 701.13a)"): cast(&mut t.clone(), "Skeletal Scrying", "CCCB", 3, cards.clone(), vec![]));
    cite!(["601.2h"]; ok: cast(&mut t, "Skeletal Scrying", "CCB", 2, cards, vec![]));
    finish(&mut t);
    cite!(["107.3a"]; assert_eq!(t.g.players[0].hand.len(), 2));
    t.expect().rules(["107.3a"]).life(0, 18).zone(0, Zone::Exile, &["Grizzly Bears", "Shock"]).zone(0, Zone::Graveyard, &["Skeletal Scrying"]).check();
}

// Rules: 115.1, 601.2h
// Given: player 0 holds Restless Dreams ({B}, "As an additional cost to cast this spell,
// discard X cards. / Return X target creature cards from your graveyard to your hand.") and
// Shock, with Grizzly Bears and Lightning Bolt in their graveyard.
// When: they cast it with X = 1 discarding Shock, at the Bolt; then at the Bears.
// Expect: the Bolt is refused as a target; the Bears return and Shock is in the graveyard.
#[test]
fn r115_1_restless_dreams_returns_only_creature_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Restless Dreams", "Shock"]).graveyard(0, &["Grizzly Bears", "Lightning Bolt"]).build();
    let (shock, bears, bolt) = (in_hand(&t, "Shock"), in_graveyard(&t, "Grizzly Bears"), in_graveyard(&t, "Lightning Bolt"));
    cite!(["115.1"]; refused("an illegal target, Lightning Bolt: it isn't a creature (115.1)"): cast(&mut t.clone(), "Restless Dreams", "B", 1, vec![shock], vec![vec![Target::Object(bolt)]]));
    cite!(["601.2h"]; ok: cast(&mut t, "Restless Dreams", "B", 1, vec![shock], vec![vec![Target::Object(bears)]]));
    finish(&mut t);
    t.expect().rules(["601.2h", "107.3a"]).zone(0, Zone::Hand, &["Grizzly Bears"])
        .zone(0, Zone::Graveyard, &["Lightning Bolt", "Restless Dreams", "Shock"]).check();
}

// Rules: 107.3a
// Given: player 0 holds Sickening Dreams ({1}{B}, "As an additional cost to cast this spell,
// discard X cards. / Sickening Dreams deals X damage to each creature and each player."), Shock
// and Memnite; player 1 controls Grizzly Bears and Craw Wurm.
// When: they cast it with X = 2, discarding both.
// Expect: both players are at 18, the Bears die and the Wurm has 2 damage.
#[test]
fn r107_3a_sickening_dreams_deals_x_to_each() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Sickening Dreams", "Shock", "Memnite"]).battlefield(1, &["Grizzly Bears", "Craw Wurm"]).build();
    let (shock, memnite, wurm) = (in_hand(&t, "Shock"), in_hand(&t, "Memnite"), t.find_in_battlefield("Craw Wurm"));
    cite!(["601.2h"]; ok: cast(&mut t, "Sickening Dreams", "CB", 2, vec![shock, memnite], vec![]));
    finish(&mut t);
    cite!(["107.3a"]; assert_eq!(t.g.obj(wurm).damage, 2));
    t.expect().rules(["107.3a"]).life(0, 18).life(1, 18).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 115.1, 107.3a
// Given: player 0 holds Turbulent Dreams ({U}{U}, "As an additional cost to cast this spell,
// discard X cards. / Return X target nonland permanents to their owners' hands.") and Shock;
// player 1 controls Grizzly Bears and an Island.
// When: they cast it with X = 1 at the Island; then at the Bears.
// Expect: the land is refused; the Bears go to player 1's hand.
#[test]
fn r115_1_turbulent_dreams_returns_only_nonland_permanents() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Turbulent Dreams", "Shock"]).battlefield(1, &["Grizzly Bears", "Island"]).build();
    let (shock, bears, island) = (in_hand(&t, "Shock"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Island"));
    cite!(["115.1"]; refused("an illegal target, Island: it is a land (115.1)"): cast(&mut t.clone(), "Turbulent Dreams", "UU", 1, vec![shock], vec![vec![Target::Object(island)]]));
    cite!(["601.2h"]; ok: cast(&mut t, "Turbulent Dreams", "UU", 1, vec![shock], vec![vec![Target::Object(bears)]]));
    finish(&mut t);
    t.expect().rules(["107.3a"]).zone(1, Zone::Hand, &["Grizzly Bears"]).zone(1, Zone::Battlefield, &["Island"]).check();
}

// Rules: 601.2h, 107.3a
// Given: player 0 holds Haunting Misery ({1}{B}{B}, "As an additional cost to cast this spell,
// exile X creature cards from your graveyard. / Haunting Misery deals X damage to target player
// or planeswalker.") with Grizzly Bears, Memnite and Shock in their graveyard.
// When: they cast it with X = 2 exiling the Bears and Shock; then exiling the Bears and Memnite.
// Expect: Shock is refused (not a creature card); player 1 takes 2.
#[test]
fn r601_2h_haunting_misery_exiles_only_creature_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Haunting Misery"]).graveyard(0, &["Grizzly Bears", "Memnite", "Shock"]).build();
    let (bears, memnite, shock) = (in_graveyard(&t, "Grizzly Bears"), in_graveyard(&t, "Memnite"), in_graveyard(&t, "Shock"));
    cite!(["601.2h"]; refused("Shock is not what that cost asks for or cannot pay it (701.13a, 118.3)"): cast(&mut t.clone(), "Haunting Misery", "CBB", 2, vec![bears, shock], vec![vec![Target::Player(1)]]));
    cite!(["601.2h"]; ok: cast(&mut t, "Haunting Misery", "CBB", 2, vec![bears, memnite], vec![vec![Target::Player(1)]]));
    finish(&mut t);
    t.expect().rules(["107.3a"]).life(1, 18).zone(0, Zone::Exile, &["Grizzly Bears", "Memnite"]).zone(0, Zone::Graveyard, &["Haunting Misery", "Shock"]).check();
}

// Rules: 601.2c, 107.3a
// Given: player 0 controls Memnite and Grizzly Bears and holds Immoral Bargain ({1}{B}{G}, "As
// an additional cost to cast this spell, sacrifice X creatures. / Destroy X target nonland
// permanents."); player 1 controls Craw Wurm and Hill Giant.
// When: they cast it with X = 1, sacrificing Memnite, at both of player 1's creatures; then at
// the Wurm alone.
// Expect: two targets for X = 1 are refused; the Wurm is destroyed, the Giant stays, and the
// Bears stay.
#[test]
fn r601_2c_immoral_bargain_destroys_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Memnite", "Grizzly Bears"]).hand(0, &["Immoral Bargain"])
        .battlefield(1, &["Craw Wurm", "Hill Giant"]).build();
    let (memnite, wurm, giant) = (t.find_in_battlefield("Memnite"), t.find_in_battlefield("Craw Wurm"), t.find_in_battlefield("Hill Giant"));
    cite!(["601.2c"]; refused("wrong number of targets: 2 chosen, it takes 1 (601.2c)"): cast(&mut t.clone(), "Immoral Bargain", "CBG", 1, vec![memnite],
        vec![vec![Target::Object(wurm), Target::Object(giant)]]));
    cite!(["601.2h"]; ok: cast(&mut t, "Immoral Bargain", "CBG", 1, vec![memnite], vec![vec![Target::Object(wurm)]]));
    finish(&mut t);
    t.expect().rules(["107.3a"]).zone(1, Zone::Graveyard, &["Craw Wurm"]).zone(1, Zone::Battlefield, &["Hill Giant"])
        .zone(0, Zone::Battlefield, &["Grizzly Bears"]).zone(0, Zone::Graveyard, &["Immoral Bargain", "Memnite"]).check();
}

// Rules: 107.3a, 611.2a
// Given: player 0 holds Chill Haunting ({1}{B}, "As an additional cost to cast this spell,
// exile X creature cards from your graveyard. / Target creature gets -X/-X until end of turn.")
// with Grizzly Bears and Memnite in their graveyard; player 1 controls Craw Wurm (6/4).
// When: they cast it with X = 2 at the Wurm.
// Expect: the Wurm is 4/2.
#[test]
fn r107_3a_chill_haunting_gives_minus_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Chill Haunting"]).graveyard(0, &["Grizzly Bears", "Memnite"]).battlefield(1, &["Craw Wurm"]).build();
    let (bears, memnite, wurm) = (in_graveyard(&t, "Grizzly Bears"), in_graveyard(&t, "Memnite"), t.find_in_battlefield("Craw Wurm"));
    cite!(["601.2h"]; ok: cast(&mut t, "Chill Haunting", "CB", 2, vec![bears, memnite], vec![vec![Target::Object(wurm)]]));
    finish(&mut t);
    cite!(["107.3a", "611.2a"]; assert_eq!((t.g.power(wurm), t.g.toughness(wurm)), (Some(4), Some(2))));
}

// Rules: 602.2b, 107.3a
// Given: player 0 controls Copper-Leaf Angel (2/2, "{T}, Sacrifice X lands: Put X +1/+1
// counters on this creature."), two Plains and Memnite.
// When: they activate it with X = 2 sacrificing Memnite and a Plains; then both Plains.
// Expect: Memnite is refused (not a land); the Angel gets two counters and is 4/4.
#[test]
fn r602_2b_copper_leaf_angel_sacrifices_x_lands() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Copper-Leaf Angel", "Plains", "Plains", "Memnite"]).build();
    let (angel, memnite) = (t.find_in_battlefield("Copper-Leaf Angel"), t.find_in_battlefield("Memnite"));
    let plains: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Plains").collect();
    let activate = |paying: Vec<ObjId>| Move::WithX(2, Box::new(Move::Activate { source: angel, ability: 1, targets: vec![], paying: vec![paying] }));
    cite!(["602.2b"]; refused("Memnite is not what that cost asks for or cannot pay it (701.21a, 118.3)"): t.g.clone().act(0, activate(vec![plains[0], memnite])));
    cite!(["602.2b"]; ok: t.g.act(0, activate(plains.clone())));
    finish(&mut t);
    cite!(["107.3a"]; assert_eq!(t.g.obj(angel).counters.get("+1/+1"), Some(&2)));
    cite!(["107.3a"]; assert_eq!((t.g.power(angel), t.g.toughness(angel)), (Some(4), Some(4))));
}

// Rules: 601.2h, 107.3a
// Given: player 0 holds Scorched Earth ({X}{R}, "As an additional cost to cast this spell,
// discard X land cards. / Destroy X target lands."), a Mountain and Shock; player 1 controls an
// Island.
// When: they cast it with X = 1 discarding Shock; then discarding the Mountain.
// Expect: Shock is refused (not a land card); the Island is destroyed.
#[test]
fn r601_2h_scorched_earth_discards_only_land_cards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Scorched Earth", "Mountain", "Shock"]).battlefield(1, &["Island"]).build();
    let (mountain, shock, island) = (in_hand(&t, "Mountain"), in_hand(&t, "Shock"), t.find_in_battlefield("Island"));
    cite!(["601.2h"]; refused("Shock is not what that cost asks for or cannot pay it (701.9a, 118.3)"): cast(&mut t.clone(), "Scorched Earth", "CR", 1, vec![shock], vec![vec![Target::Object(island)]]));
    cite!(["601.2h"]; ok: cast(&mut t, "Scorched Earth", "CR", 1, vec![mountain], vec![vec![Target::Object(island)]]));
    finish(&mut t);
    t.expect().rules(["107.3a"]).zone(1, Zone::Graveyard, &["Island"]).zone(0, Zone::Hand, &["Shock"]).check();
}

// Rules: 602.2b, 107.3a
// Given: player 0 controls Necropolis Fiend ("{X}, {T}, Exile X cards from your graveyard:
// Target creature gets -X/-X until end of turn.") with Memnite and Shock in their graveyard;
// player 1 controls Grizzly Bears.
// When: they activate it with X = 2 at the Bears, paying {2} and exiling both.
// Expect: the Bears die; both cards are exiled.
#[test]
fn r602_2b_necropolis_fiend_exiles_x_for_minus_x() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Necropolis Fiend"]).graveyard(0, &["Memnite", "Shock"]).battlefield(1, &["Grizzly Bears"]).build();
    let (fiend, bears) = (t.find_in_battlefield("Necropolis Fiend"), t.find_in_battlefield("Grizzly Bears"));
    let cards = vec![in_graveyard(&t, "Memnite"), in_graveyard(&t, "Shock")];
    t.g.players[0].pool = mana_pool("CC");
    cite!(["602.2b"]; ok: t.g.act(0, Move::WithX(2, Box::new(paid("CC", Move::Activate { source: fiend, ability: 2, targets: vec![vec![Target::Object(bears)]], paying: vec![cards] })))));
    finish(&mut t);
    t.expect().rules(["107.3a"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(0, Zone::Exile, &["Memnite", "Shock"]).check();
}
