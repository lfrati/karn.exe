//! Review of "power and toughness each equal to …" given by an effect (f27fde5) past the
//! r604_3a_given_pt_definition check, on the side that must not change: what an effect gives a
//! permanent is not copiable (707.2), unlike what a token is created with; a Clone of an
//! animated Chimeric Mass is a Chimeric Mass that is an artifact, not a creature, while the
//! original stays as its counters say. Every card is read from its Oracle text.
use crate::support::{cite, mana_pool, oracle, paid};
use game::state::Answer;
use game::{Game, Move, Zone};
use ir::{CardType, Part};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chimeric Mass", "Clone"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn resolve(g: &mut Game) {
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
}

// Rules: 707.2, 613.4b
// Given: player 0 controls Chimeric Mass with three charge counters ("{1}: Until end of turn,
// this artifact becomes a Construct artifact creature with \"This creature's power and
// toughness are each equal to the number of charge counters on it.\"").
// When: player 0 activates it, then casts Clone ("You may have this creature enter as a copy of
// any creature on the battlefield.") copying it.
// Expect: the Mass is a 3/3 creature; the Clone is a Chimeric Mass that is not a creature and has
// no power or toughness: the effect and the ability it gave are not copied.
#[test]
fn r707_2_a_clone_of_an_animated_chimeric_mass_is_not_a_creature() {
    let mut g = Game::new(vec![oracle("Chimeric Mass"), oracle("Clone")], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 0, Zone::Library); } }
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let mass = g.put(0, 0, Zone::Battlefield);
    g.put_counters(mass, "charge", 3);
    g.players[0].pool = mana_pool("C");
    g.act(0, paid("C", Move::Activate { source: mass, ability: 1, targets: vec![], paying: vec![] })).unwrap();
    resolve(&mut g);
    cite!(["613.4b"]; assert!(g.is_a(mass, CardType::Creature) && (g.power(mass), g.toughness(mass)) == (Some(3), Some(3))));
    let clone = g.put(0, 1, Zone::Hand);
    g.players[0].pool = mana_pool("CCCU");
    g.act(0, paid("CCCU", Move::Cast { card: clone, targets: vec![] })).unwrap();
    while g.decision.is_none() { g.act(g.priority, Move::Pass).unwrap(); }
    if matches!(g.asked(), Some((0, game::legal::Asked::May))) { g.act(0, Move::Choose(Answer::Yes)).unwrap(); }
    g.act(0, Move::Choose(Answer::Objects(vec![mass]))).unwrap();
    resolve(&mut g);
    let copy = *g.battlefield.iter().find(|o| **o != mass && g.obj(**o).chars.name == "Chimeric Mass").expect("a copy");
    cite!(["707.2"]; assert!(g.is_a(copy, CardType::Artifact) && !g.is_a(copy, CardType::Creature)));
    cite!(["707.2"]; assert_eq!((g.power(copy), g.toughness(copy)), (None, None)));
    cite!(["613.4b"]; assert_eq!((g.power(mass), g.toughness(mass)), (Some(3), Some(3))));
}
