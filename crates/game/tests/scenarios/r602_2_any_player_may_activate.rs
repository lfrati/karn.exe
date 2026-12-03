//! "Any player may activate this ability.": the object says otherwise than that only its
//! controller may (602.2). The player who activates it controls it, and "you" in its text is
//! that player (113.8, 109.5); its costs are paid by that player, with what they control.
use crate::support::*;
use ir::Ability;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Flailing Manticore", "Excavation", "Lethal Vapors", "Mercenaries", "Squallmonger", "Quicksilver Wall", "Aether Storm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The `n`th activated ability of that object, as an index among its abilities.
fn nth(t: &T, o: ObjId, n: usize) -> usize {
    t.g.abilities(o).iter().enumerate().filter(|(_, a)| matches!(&***a, Ability::Activated { .. })).nth(n).unwrap().0
}

fn activate(t: &mut T, by: usize, source: ObjId, ability: usize, paying: Vec<Vec<ObjId>>, pool: &str) -> Result<(), String> {
    t.g.act(by, Move::Paying(mana_pool(pool), Box::new(Move::Activate { source, ability, targets: vec![], paying }))).map(|_| ())
}

/// Player 0 passes in their precombat main phase with the stack empty: player 1 has priority.
fn to_player_1(t: &mut T) {
    t.g.act(0, Move::Pass).unwrap();
    assert_eq!(t.g.priority, 1);
}

// Rules: 602.2, 113.8
// Given: player 0 controls Flailing Manticore (3/3), with "{1}: This creature gets -1/-1 until
// end of turn. Any player may activate this ability."
// When: player 0 passes; player 1 activates that ability, paying {1}, and it resolves.
// Expect: player 1 may: the ability on the stack is player 1's; the Manticore is 2/2.
#[test]
fn r602_2_flailing_manticore_an_opponent_shrinks_it() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Flailing Manticore"]).build();
    let manticore = t.find_in_battlefield("Flailing Manticore");
    let shrink = nth(&t, manticore, 1);
    to_player_1(&mut t);
    t.mana(1, "{1}");
    cite!(["602.2"]; ok: activate(&mut t, 1, manticore, shrink, vec![], "C"));
    let top = *t.g.stack.last().unwrap();
    cite!(["113.8"]; assert_eq!(t.g.controller(top), 1));
    t.resolve();
    cite!(["602.2"]; assert_eq!((t.g.power(manticore), t.g.toughness(manticore)), (Some(2), Some(2))));
}

// Rules: 602.2, 701.21a, 113.8
// Given: player 0 controls Excavation ("{1}, Sacrifice a land: Draw a card. Any player may
// activate this ability.") and a Plains; player 1 controls a Forest.
// When: player 1 tries to sacrifice player 0's Plains to it; then sacrifices their own Forest.
// Expect: the Plains is refused, since a player sacrifices only what they control; with the
// Forest, player 1 draws the card, player 0 doesn't.
#[test]
fn r602_2_excavation_an_opponent_sacrifices_their_own_land_and_draws() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Excavation", "Plains"]).battlefield(1, &["Forest"]).build();
    let (excavation, plains, forest) = (t.find_in_battlefield("Excavation"), t.find_in_battlefield("Plains"), t.find_in_battlefield("Forest"));
    let (hand0, hand1) = (t.g.players[0].hand.len(), t.g.players[1].hand.len());
    to_player_1(&mut t);
    t.mana(1, "{1}");
    cite!(["701.21a"]; refused("Plains is not what that cost asks for or cannot pay it (701.21a, 118.3)"): activate(&mut t, 1, excavation, 0, vec![vec![plains]], "C"));
    cite!(["602.2"]; ok: activate(&mut t, 1, excavation, 0, vec![vec![forest]], "C"));
    t.resolve();
    t.expect().rules(["602.2", "113.8"]).zone(1, Zone::Graveyard, &["Forest"]).zone(0, Zone::Battlefield, &["Excavation", "Plains"]).check();
    cite!(["113.8"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[1].hand.len()), (hand0, hand1 + 1)));
}

// Rules: 602.2, 113.8
// Given: player 0 controls Lethal Vapors ("{0}: Destroy this enchantment. You skip your next
// turn. Any player may activate this ability.").
// When: player 1 activates it, and it resolves.
// Expect: the Vapors are destroyed, and it is player 1, who activated it, who skips their
// next turn.
#[test]
fn r602_2_lethal_vapors_the_one_who_activates_it_skips_their_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Lethal Vapors"]).build();
    let vapors = t.find_in_battlefield("Lethal Vapors");
    to_player_1(&mut t);
    let destroy = nth(&t, vapors, 0);
    cite!(["602.2"]; ok: activate(&mut t, 1, vapors, destroy, vec![], ""));
    t.resolve();
    t.expect().rules(["602.2"]).zone(0, Zone::Graveyard, &["Lethal Vapors"]).check();
    cite!(["113.8"]; assert!(t.g.skips.len() == 1 && t.g.skips[0].player == 1, "{:?}", t.g.skips));
}

// Rules: 602.2
// Given: player 0 controls Quicksilver Wall ("{4}: Return this creature to its owner's hand.
// Any player may activate this ability.") and Royal Assassin, whose ability doesn't say so;
// player 1 controls Grizzly Bears.
// When: player 1 tries to activate the Assassin's ability, then the Wall's.
// Expect: the Wall returns to player 0's hand; the Assassin's is refused: only its controller
// may activate it.
#[test]
fn r602_2_only_an_ability_that_says_so() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Quicksilver Wall", "Royal Assassin"]).battlefield(1, &["Grizzly Bears"]).build();
    let (wall, assassin) = (t.find_in_battlefield("Quicksilver Wall"), t.find_in_battlefield("Royal Assassin"));
    to_player_1(&mut t);
    let bears = t.find_in_battlefield("Grizzly Bears");
    cite!(["602.2"]; refused("only an object's controller can activate its ability (602.2)"):
        t.g.act(1, Move::Activate { source: assassin, ability: 0, targets: vec![vec![Target::Object(bears)]], paying: vec![] }).map(|_| ()));
    t.mana(1, "{4}");
    let bounce = nth(&t, wall, 0);
    cite!(["602.2"]; ok: activate(&mut t, 1, wall, bounce, vec![], "CCCC"));
    t.resolve();
    t.expect().rules(["602.2"]).zone(0, Zone::Hand, &["Quicksilver Wall"]).check();
}
