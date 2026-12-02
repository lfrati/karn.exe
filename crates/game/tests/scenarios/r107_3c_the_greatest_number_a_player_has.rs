//! "The greatest number of creatures a player controls", "of artifacts an opponent controls":
//! the count the phrase leaves open for one player, at its largest over them (107.3c).
use crate::support;
use support::*;

// Rules: 107.3c, 614.1c
// Given: three players; player 0 controls one Grizzly Bears, player 1 two, player 2 three;
// player 0 holds Investigator's Journal ("This artifact enters with a number of suspect
// counters on it equal to the greatest number of creatures a player controls.").
// When: player 0 casts it.
// Expect: it enters with three suspect counters, player 2's count.
#[test]
fn r107_3c_investigators_journal_enters_with_the_greatest_number_of_creatures_a_player_controls() {
    let mut t = Board::new(3).hand(0, &["Investigator's Journal"]).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears", "Grizzly Bears"])
        .battlefield(2, &["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{2}");
    t.cast(0, "Investigator's Journal", vec![], mana_pool("CC")).unwrap();
    t.resolve();
    t.expect().rules(["107.3c", "614.1c"]).counters("Investigator's Journal", "suspect", 3).check();
}

// Rules: 107.3c, 601.2f
// Given: three players; player 0 controls three Ornithoppers, player 1 two, player 2 one;
// player 0 holds Cavern-Hoard Dragon ({7}{R}{R}; "This spell costs {X} less to cast, where X
// is the greatest number of artifacts an opponent controls.").
// When: player 0 casts it with {4}{R}{R}, then with {5}{R}{R}.
// Expect: it costs {5}{R}{R}: player 1's two artifacts, not player 0's own three.
#[test]
fn r107_3c_cavern_hoard_dragon_costs_less_by_the_most_artifacts_an_opponent_controls() {
    let mut t = Board::new(3).hand(0, &["Cavern-Hoard Dragon"]).battlefield(0, &["Ornithopter", "Ornithopter", "Ornithopter"])
        .battlefield(1, &["Ornithopter", "Ornithopter"]).battlefield(2, &["Ornithopter"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let before = t.g.clone();
    t.mana(0, "{4}{R}{R}");
    let dragon = t.find_in(0, Zone::Hand, "Cavern-Hoard Dragon");
    cite!(["601.2f"]; refused("cannot pay that cost (118.3a): {5}{R}{R} in total, {2} less than it was (601.2f)"): t.g.act(0, Move::Cast { card: dragon, targets: vec![] }));
    t.g = before;
    t.mana(0, "{5}{R}{R}");
    cite!(["107.3c", "601.2f"]; assert!(t.cast(0, "Cavern-Hoard Dragon", vec![], mana_pool("CCCCCRR")).is_ok()));
    cite!(["601.2f"]; assert_eq!(t.g.players[0].pool.total(), 0));
}
