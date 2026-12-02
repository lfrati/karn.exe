//! "Destroy all creatures of the creature type of your choice." (Extinction) and its like:
//! the controller chooses the creature type or color as the spell or ability resolves (608.2d),
//! and the instruction reads what was chosen. Every card is read from its Oracle text.
use crate::support;
use game::binding::{Kind, Value};
use ir::{Color, Subtype};
use support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Extinction", "Wash Out", "Tribal Unity", "Riptide Chronologist", "Root Greevil", "Tribal Forcemage", "Witch's Vengeance",
        "Defensive Maneuvers", "Walking Desecration", "Grizzly Bears", "Hill Giant", "Craw Wurm", "Pacifism", "Seal of Fire"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
    for name in ["Aphetto Dredging", "Selective Snare"] {
        // Uncited (admission): a target's type is chosen as it is announced, not lowered.
        assert_eq!(game::play::check(&oracle_read(name)).err().map(|u| u.0).as_deref(), Some("description: OfChoice of a target, chosen as it is announced"), "{name}");
    }
}

fn creature_type(name: &str) -> Value { Value::CreatureType(Subtype::from_name(name).unwrap()) }

/// Answer what player 0 is asked to choose with `value`, passing until the stack is empty;
/// how many times they were asked.
fn resolve(t: &mut T, value: Value) -> usize {
    let mut asked = 0;
    for _ in 0..20 {
        match t.asked() {
            Some((0, Asked::Value { kind: Kind::Color | Kind::CreatureType, .. })) => { asked += 1; t.g.act(0, Move::Choose(Answer::Value(value.clone()))).unwrap(); }
            _ if t.g.stack.is_empty() => return asked,
            _ => { t.pass_all(); }
        }
    }
    panic!("the stack never emptied: {:?}", t.asked());
}

/// Player 0's Grizzly Bears (Bear) and Hill Giant (Giant); player 1's Grizzly Bears and Craw
/// Wurm (Wurm); `card` in player 0's hand.
fn board(card: &str) -> T {
    Board::new(2).battlefield(0, &["Grizzly Bears", "Hill Giant"]).battlefield(1, &["Grizzly Bears", "Craw Wurm"]).hand(0, &[card]).fill(10).build()
}

// Rules: 608.2d, 701.8a
// Given: player 0's Grizzly Bears and Hill Giant, player 1's Grizzly Bears and Craw Wurm.
// When: player 0 casts Extinction and chooses Bear as it resolves.
// Expect: player 0 is asked once; both Bears are destroyed, whoever controls them; the Giant
// and the Wurm stay.
#[test]
fn r608_2d_extinction_destroys_the_creatures_of_the_type_chosen_as_it_resolves() {
    let mut t = board("Extinction");
    t.mana(0, "{3}{B}{B}").cast(0, "Extinction", vec![], mana_pool("CCCBB")).unwrap();
    cite!(["608.2d"]; assert_eq!(resolve(&mut t, creature_type("Bear")), 1));
    t.expect().rules(["608.2d", "701.8a"])
        .zone(0, Zone::Battlefield, &["Hill Giant"]).zone(1, Zone::Battlefield, &["Craw Wurm"])
        .zone(0, Zone::Graveyard, &["Grizzly Bears", "Extinction"]).zone(1, Zone::Graveyard, &["Grizzly Bears"]).check();
}

// Rules: 608.2d, 105.2
// Given: the same board, with Pacifism (white) and Seal of Fire (red) on player 1's side.
// When: player 0 casts Wash Out ("Return all permanents of the color of your choice to their
// owners' hands.") and chooses green.
// Expect: the three green creatures return to their owners' hands; the Giant, Pacifism and
// Seal of Fire stay.
#[test]
fn r608_2d_wash_out_returns_the_permanents_of_the_color_chosen() {
    let mut t = Board::new(2).battlefield(0, &["Grizzly Bears", "Hill Giant"]).battlefield(1, &["Grizzly Bears", "Craw Wurm", "Seal of Fire"])
        .hand(0, &["Wash Out"]).fill(10).build();
    t.mana(0, "{3}{U}").cast(0, "Wash Out", vec![], mana_pool("CCCU")).unwrap();
    cite!(["608.2d"]; assert_eq!(resolve(&mut t, Value::Color(Color::Green)), 1));
    t.expect().rules(["608.2d", "105.2"])
        .zone(0, Zone::Battlefield, &["Hill Giant"]).zone(1, Zone::Battlefield, &["Seal of Fire"])
        .zone(0, Zone::Hand, &["Grizzly Bears"]).zone(1, Zone::Hand, &["Grizzly Bears", "Craw Wurm"]).check();
}

// Rules: 608.2d, 611.2c, 107.3a
// Given: the same board.
// When: player 0 casts Tribal Unity ("Creatures of the creature type of your choice get +X/+X
// until end of turn.") with X = 2 and chooses Bear.
// Expect: both Bears are 4/4; the Giant stays 3/3 and the Wurm 6/4.
#[test]
fn r608_2d_tribal_unity_pumps_the_creatures_of_the_type_chosen() {
    let mut t = board("Tribal Unity");
    let card = t.find_in(0, Zone::Hand, "Tribal Unity");
    t.mana(0, "{2}{2}{G}");
    t.g.act(0, paid("CCCCG", Move::WithX(2, Box::new(Move::Cast { card, targets: vec![] })))).unwrap();
    cite!(["608.2d"]; assert_eq!(resolve(&mut t, creature_type("Bear")), 1));
    let bears: Vec<_> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Grizzly Bears").collect();
    for bear in bears { cite!(["611.2c", "107.3a"]; assert_eq!((t.g.power(bear), t.g.toughness(bear)), (Some(4), Some(4)))); }
    t.expect().rules(["608.2d"]).pt("Hill Giant", 3, 3).pt("Craw Wurm", 6, 4).check();
}

// Rules: 608.2d, 602.2
// Given: player 0's Riptide Chronologist ("{U}, Sacrifice this creature: Untap all creatures
// of the creature type of your choice."), tapped Grizzly Bears and tapped Hill Giant.
// When: player 0 activates it and chooses Bear.
// Expect: the Bears untap; the Giant stays tapped.
#[test]
fn r608_2d_riptide_chronologist_untaps_the_creatures_of_the_type_chosen() {
    let mut t = Board::new(2).battlefield(0, &["Riptide Chronologist", "Grizzly Bears", "Hill Giant"]).fill(10).build();
    let (chronologist, bears, giant) = (t.find_in_battlefield("Riptide Chronologist"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.g.tap(bears);
    t.g.tap(giant);
    t.mana(0, "{U}");
    t.g.act(0, paid("U", Move::Activate { source: chronologist, ability: 0, targets: vec![], paying: vec![] })).unwrap();
    cite!(["608.2d"]; assert_eq!(resolve(&mut t, creature_type("Bear")), 1));
    cite!(["608.2d"]; assert_eq!((t.g.obj(bears).tapped, t.g.obj(giant).tapped), (false, true)));
    t.expect().rules(["602.2"]).zone(0, Zone::Graveyard, &["Riptide Chronologist"]).check();
}
