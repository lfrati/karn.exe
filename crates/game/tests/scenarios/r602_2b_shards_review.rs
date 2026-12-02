//! Review of the Shards (6cf721e) on their effects, for the colored arm of their choice of costs
//! (601.2b via 602.2b): Skeleton Shard returns only an artifact creature card, and Pearl Shard's
//! shield prevents 2 of 3 damage (615.7). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Skeleton Shard", "Pearl Shard", "Ornithopter", "Grizzly Bears", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Activate this Shard for its colored cost, paid with this mana, at this target.
fn colored(source: ObjId, mana: &str, target: Target) -> Move {
    Move::WithCostChoice(vec![1], Box::new(paid(mana, Move::Activate { source, ability: 0, targets: vec![vec![target]], paying: vec![] })))
}

// Rules: 602.2b, 115.1
// Given: player 0's Skeleton Shard ("{3}, {T} or {B}, {T}: Return target artifact creature card
// from your graveyard to your hand."); Ornithopter and Grizzly Bears in their graveyard.
// When: player 0 activates it for {B}, at the Bears, then at the Ornithopter.
// Expect: the Bears can't be targeted; the Ornithopter returns to hand.
#[test]
fn r602_2b_skeleton_shard_returns_only_an_artifact_creature_card() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Skeleton Shard"]).graveyard(0, &["Ornithopter", "Grizzly Bears"]).build();
    let shard = t.find_in_battlefield("Skeleton Shard");
    let (thopter, bears) = (t.find_in(0, Zone::Graveyard, "Ornithopter"), t.find_in(0, Zone::Graveyard, "Grizzly Bears"));
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{B}");
    cite!(["115.1"]; refused("an illegal target, Grizzly Bears: it isn't an artifact (115.1)"): t.g.clone().act(0, colored(shard, "B", Target::Object(bears))));
    t.g.act(0, colored(shard, "B", Target::Object(thopter))).unwrap();
    t.resolve();
    t.expect().rules(["602.2b"]).contains(0, Zone::Hand, "Ornithopter").contains(0, Zone::Graveyard, "Grizzly Bears").check();
}

// Rules: 615.7, 602.2b
// Given: player 0's Pearl Shard ("{3}, {T} or {W}, {T}: Prevent the next 2 damage that would be
// dealt to any target this turn."); player 1 holds Lightning Bolt.
// When: player 0 activates it for {W} at themself; then player 1 casts Lightning Bolt at player 0.
// Expect: player 0 loses 1 life.
#[test]
fn r615_7_pearl_shard_prevents_the_next_two_damage() {
    let mut t = Board::new(2).fill(10).battlefield(0, &["Pearl Shard"]).hand(1, &["Lightning Bolt"]).build();
    let shard = t.find_in_battlefield("Pearl Shard");
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{W}");
    t.g.act(0, colored(shard, "W", Target::Player(0))).unwrap();
    t.resolve();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Player(0)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["615.7"]; assert_eq!(t.g.players[0].life, 19));
}
