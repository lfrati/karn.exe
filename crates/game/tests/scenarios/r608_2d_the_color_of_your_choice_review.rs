//! Review of Prismatic Strands (c8d1837) past the r608_2d check, with real cards and their
//! rulings, on the side that must not change: a source that is the chosen color among others is
//! prevented, and only its damage (Lightning Helix still gains life); the caster's own sources are
//! prevented too; "this turn" ends with the turn; flashback taps only an untapped white creature.
//! Every card is read from its Oracle text.
use crate::support::*;
use game::binding::Value;
use ir::Color;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Prismatic Strands", "Lightning Helix", "Lightning Bolt", "Savannah Lions", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Answer the color player 0 is asked for as the stack resolves; pass until it is empty.
fn resolve(t: &mut T, color: Color) {
    for _ in 0..20 {
        match t.asked() {
            Some((0, Asked::Value { kind: game::binding::Kind::Color, .. })) => t.g.act(0, Move::Choose(Answer::Value(Value::Color(color)))).unwrap(),
            _ if t.g.stack.is_empty() => return,
            _ => { t.pass_all(); }
        }
    }
    panic!("the stack never emptied: {:?}", t.asked());
}
/// Player 0 casts Prismatic Strands from hand and chooses `color`.
fn strands(t: &mut T, color: Color) {
    t.mana(0, "{2}{W}").cast(0, "Prismatic Strands", vec![], mana_pool("CCW")).unwrap();
    resolve(t, color);
}

// Rules: 615.1, 105.2, 120.3
// Given: player 0 holds Prismatic Strands ("Prevent all damage that sources of the color of your
// choice would deal this turn."); player 1 holds Lightning Helix (red and white: "Lightning Helix
// deals 3 damage to any target and you gain 3 life.").
// When: player 0 casts the Strands choosing white; player 1 Helixes player 0.
// Expect: the Helix is white among its colors: its damage is prevented: player 0 at 20; the life
// gain isn't damage: player 1 at 23.
#[test]
fn r615_1_a_multicolored_source_of_the_chosen_color() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Prismatic Strands"]).hand(1, &["Lightning Helix"]).build();
    strands(&mut t, Color::White);
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}{W}").cast(1, "Lightning Helix", vec![Tgt::Player(0)], mana_pool("RW")).unwrap();
    t.resolve();
    cite!(["615.1", "105.2"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 23)));
}

// Rules: 615.1, 514.2
// Given: player 0 holds Prismatic Strands and two Lightning Bolts; player 1 controls Hill Giant.
// When: player 0 casts the Strands choosing red, then Bolts the Giant; in player 1's turn player 0
// Bolts the Giant again.
// Expect: "sources of the color" includes player 0's own: the first Bolt is prevented and the
// Giant lives; the turn has ended: the second Bolt kills it.
#[test]
fn r615_1_your_own_sources_too_and_only_this_turn() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Prismatic Strands", "Lightning Bolt", "Lightning Bolt"]).battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    strands(&mut t, Color::Red);
    let bolt = |t: &mut T| {
        let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == "Lightning Bolt").unwrap();
        t.mana(0, "{R}");
        t.g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(giant)]] })).unwrap();
        t.pass_all();
    };
    bolt(&mut t);
    cite!(["615.1"]; assert!(t.g.battlefield.contains(&giant) && t.g.obj(giant).damage == 0));
    t.to_no_combat(1, Part::PrecombatMain);
    t.g.act(1, Move::Pass).unwrap();
    bolt(&mut t);
    t.expect().rules(["514.2"]).zone(1, Zone::Graveyard, &["Hill Giant"]).check();
}

// Rules: 702.34a, 118.3
// Given: Prismatic Strands in player 0's graveyard; player 0 controls Grizzly Bears (green) and a
// tapped Savannah Lions.
// When: player 0 casts it with flashback tapping the Bears, then tapping the Lions.
// Expect: both refused: the Bears aren't white, and the Lions are already tapped.
#[test]
fn r702_34a_flashback_taps_only_an_untapped_white_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Prismatic Strands"]).battlefield(0, &["Grizzly Bears"]).tapped(0, &["Savannah Lions"]).build();
    let (bears, lions, card) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Savannah Lions"), t.find_in(0, Zone::Graveyard, "Prismatic Strands"));
    let tried = |creature: ObjId| t.g.clone().act(0, Move::CastVia(game::announcement::CastRoute::Flashback, Box::new(Move::WithCosts(vec![vec![creature]], Box::new(Move::Cast { card, targets: vec![] })))));
    cite!(["702.34a", "118.3"]; case: "the Bears"; refused("Grizzly Bears is not what that cost asks for"): tried(bears));
    cite!(["702.34a", "118.3"]; case: "the tapped Lions"; refused("Savannah Lions is not what that cost asks for"): tried(lions));
}
