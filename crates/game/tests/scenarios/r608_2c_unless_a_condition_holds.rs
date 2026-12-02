//! "You lose 2 life unless you control another Pirate", "Then discard a card unless you
//! attacked this turn": the instruction is followed unless its condition holds as the
//! instruction is reached during resolution (608.2c).
use crate::support::{Board, Boundary, T, cite, mana_pool};
use game::legal::Asked;
use ir::Part;

fn boarder(battlefield: &[&str]) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, battlefield)
        .hand(0, &["Fathom Fleet Boarder"]).build();
    t.mana(0, "{2}{B}").cast(0, "Fathom Fleet Boarder", vec![], mana_pool("{2}{B}")).unwrap();
    t.resolve();
    t
}

#[test]
fn r608_2c_fathom_fleet_boarder_alone_loses_two_life() {
    let t = boarder(&[]);
    cite!(["608.2c"]; assert_eq!(t.g.players[0].life, 18));
}

#[test]
fn r608_2c_fathom_fleet_boarder_with_another_pirate_loses_nothing() {
    let t = boarder(&["Fathom Fleet Boarder"]);
    cite!(["608.2c"]; assert_eq!(t.g.players[0].life, 20));
}

#[test]
fn r608_2c_chart_a_course_without_attacking_discards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Chart a Course"]).build();
    t.mana(0, "{1}{U}").cast(0, "Chart a Course", vec![], mana_pool("{1}{U}")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Objects { among, .. }) => {
            cite!(["608.2c"]; assert_eq!(among.len(), 2));
            t.answer(0, game::state::Answer::Objects(vec![among[0]])).unwrap();
        }
        other => panic!("expected the discard: {other:?}"),
    }
    t.resolve();
    assert_eq!(t.g.players[0].hand.len(), 1);
    assert_eq!(t.g.players[0].graveyard.len(), 2);
}

#[test]
fn r608_2c_chart_a_course_after_attacking_keeps_both_cards() {
    use game::state::Decision;
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Chart a Course"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    while !matches!(t.g.decision, Some(Decision::Attackers { .. })) { t.g.act(t.g.priority, game::Move::Pass).unwrap(); }
    t.g.act(0, game::Move::Attack(vec![(bears, game::Target::Player(1))])).unwrap();
    t.to_no_combat(0, Part::PostcombatMain);
    t.mana(0, "{1}{U}").cast(0, "Chart a Course", vec![], mana_pool("{1}{U}")).unwrap();
    t.resolve();
    cite!(["608.2c", "508.1"]; assert_eq!(t.g.players[0].hand.len(), 2));
}

/// "At the beginning of each player's upkeep, this creature deals 2 damage to that player
/// unless they control two or more basic lands": "they" is the player whose upkeep it is.
fn punisher(lands: &[&str]) -> T {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Furnace Punisher"])
        .battlefield(1, lands).build();
    t.to_no_combat(1, Part::Upkeep);
    t.resolve();
    t
}

#[test]
fn r608_2c_furnace_punisher_spares_a_player_with_two_basic_lands() {
    let t = punisher(&["Forest", "Forest"]);
    cite!(["608.2c"]; assert_eq!(t.g.players[1].life, 20));
}

#[test]
fn r608_2c_furnace_punisher_damages_a_player_with_one_basic_land() {
    let t = punisher(&["Forest"]);
    cite!(["608.2c"]; assert_eq!(t.g.players[1].life, 18));
    // its controller's two-land check is never asked of the other player
    assert_eq!(t.g.players[0].life, 20);
}
