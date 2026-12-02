//! "Prevent all damage that sources of the color of your choice would deal this turn."
//! (Prismatic Strands): its controller chooses the color as it resolves (608.2d), and the
//! prevention applies to the damage sources of that color would deal (615.1).
use crate::support;
use game::binding::Value;
use ir::Color;
use support::*;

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

/// Player 1 casts Lightning Bolt (a red source) at `target` and it resolves.
fn bolt(t: &mut T, target: ObjId) {
    t.mana(1, "{R}");
    let bolt = t.find_in(1, Zone::Hand, "Lightning Bolt");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Object(target)]] })).unwrap();
    t.pass_all();
}

// Rules: 608.2d, 615.1
// Given: player 0's Hill Giant (3/3) and Prismatic Strands; Lightning Bolt in player 1's hand.
// When: player 0 casts Prismatic Strands and chooses red, or green; then player 1 casts
// Lightning Bolt at the Giant.
// Expect: red chosen, the Bolt's damage is prevented and the Giant lives; green chosen, it is
// dealt 3 damage and dies.
#[test]
fn r608_2d_prismatic_strands_prevents_the_damage_of_sources_of_the_color_chosen_as_it_resolves() {
    for (color, lives) in [(Color::Red, true), (Color::Green, false)] {
        let mut t = Board::new(2).hand(0, &["Prismatic Strands"]).hand(1, &["Lightning Bolt"]).battlefield(0, &["Hill Giant"]).fill(10).build();
        let giant = t.find_in_battlefield("Hill Giant");
        t.mana(0, "{2}{W}").cast(0, "Prismatic Strands", vec![], mana_pool("CCW")).unwrap();
        resolve(&mut t, color);
        bolt(&mut t, giant);
        cite!(["608.2d", "615.1"]; case: format!("{color:?}"); assert_eq!(t.g.battlefield.contains(&giant), lives));
    }
}

// Rules: 702.34a, 608.2d
// Given: Prismatic Strands in player 0's graveyard and their untapped Savannah Lions (white).
// When: player 0 casts it with flashback, tapping the Lions, and chooses red; player 1 casts
// Lightning Bolt at the Lions.
// Expect: the Lions are tapped and live; Prismatic Strands is exiled.
#[test]
fn r702_34a_prismatic_strands_flashback_taps_a_white_creature() {
    let mut t = Board::new(2).graveyard(0, &["Prismatic Strands"]).hand(1, &["Lightning Bolt"]).battlefield(0, &["Savannah Lions"]).fill(10).build();
    let (lions, strands) = (t.find_in_battlefield("Savannah Lions"), t.find_in(0, Zone::Graveyard, "Prismatic Strands"));
    t.g.act(0, Move::CastVia(game::announcement::CastRoute::Flashback, Box::new(Move::WithCosts(vec![vec![lions]], Box::new(Move::Cast { card: strands, targets: vec![] }))))).unwrap();
    resolve(&mut t, Color::Red);
    cite!(["702.34a"]; assert!(t.g.obj(lions).tapped));
    bolt(&mut t, lions);
    cite!(["608.2d", "615.1"]; assert!(t.g.battlefield.contains(&lions)));
    t.expect().rules(["702.34a"]).zone(0, Zone::Exile, &["Prismatic Strands"]).check();
}
