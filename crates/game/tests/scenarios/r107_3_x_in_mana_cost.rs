//! "Spells with {X} in their mana costs": the symbol is in the spell's mana cost, whatever X is
//! (202.1, 107.3).
use crate::support;
use support::*;

/// Cast the first card of this name in that player's hand, X chosen, at these targets.
fn cast_x(t: &mut T, p: usize, name: &str, x: u32, targets: Vec<Vec<Target>>, cost: &str, pool: &str) -> Result<(), String> {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    t.mana(p, cost);
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::WithX(x, Box::new(Move::Cast { card, targets }))))).map(|_| ())
}

// Rules: 107.3, 202.1, 601.3
// Given: player 1 controls Gaddock Teeg ("Noncreature spells with {X} in their mana costs can't
// be cast."); player 0 holds Blaze ({X}{R}) and Lightning Bolt.
// When: player 0 casts Blaze with X 1 at player 1, then Lightning Bolt.
// Expect: Blaze can't be cast; the Bolt can: player 1 is at 17.
#[test]
fn r107_3_gaddock_teeg_forbids_x_spells() {
    let mut t = Board::new(2).hand(0, &["Blaze", "Lightning Bolt"]).battlefield(1, &["Gaddock Teeg"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let blaze = t.find_in(0, Zone::Hand, "Blaze");
    t.mana(0, "{1}{R}");
    cite!(["107.3", "601.3"]; refused("an effect prohibits casting that spell"): t.g.act(0, Move::Paying(mana_pool("CR"), Box::new(Move::WithX(1, Box::new(Move::Cast { card: blaze, targets: vec![vec![Target::Player(1)]] }))))));
    t.g.players[0].pool = Default::default();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["202.1"]; assert_eq!(t.g.players[1].life, 17));
}

// Rules: 107.3, 115.1
// Given: player 1 controls Frontline Medic ("Sacrifice this creature: Counter target spell with
// {X} in its mana cost unless its controller pays {3}."); player 0 holds Blaze and Lightning Bolt.
// When: player 0 Bolts player 1; then casts Blaze with X 2 at player 1, which the Medic targets.
// Expect: the Medic can't target the Bolt; it can target Blaze, which player 0 can't pay for, so
// player 1 is at 17.
#[test]
fn r107_3_frontline_medic_targets_only_an_x_spell() {
    let mut t = Board::new(2).hand(0, &["Blaze", "Lightning Bolt"]).battlefield(1, &["Frontline Medic"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let medic = t.find_in_battlefield("Frontline Medic");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    let bolt = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    cite!(["115.1"]; refused("it doesn't match the target's description"): t.g.act(1, Move::Activate { source: medic, ability: 1, targets: vec![vec![Target::Object(bolt)]], paying: vec![] }));
    t.resolve();
    cast_x(&mut t, 0, "Blaze", 2, vec![vec![Target::Player(1)]], "{2}{R}", "CCR").unwrap();
    let blaze = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    cite!(["107.3"]; ok: t.g.act(1, Move::Activate { source: medic, ability: 1, targets: vec![vec![Target::Object(blaze)]], paying: vec![] }));
    let boundary = t.settle();
    if let Boundary::Question(0, _) = boundary { t.answer(0, Answer::No).unwrap(); }
    t.resolve();
    cite!(["107.3", "701.6a"]; assert_eq!(t.g.players[1].life, 17));
    t.expect().rules(["107.3"]).contains(0, Zone::Graveyard, "Blaze").contains(1, Zone::Graveyard, "Frontline Medic").check();
}
