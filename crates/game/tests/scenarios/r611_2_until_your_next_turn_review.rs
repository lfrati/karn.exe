//! "Until your next turn" (8472617), with cards no test named, on their rulings: an effect
//! lasts through the other players' turns and ends as its controller's next turn begins.
//! - The One Ring gives its caster protection from everything: they can't be targeted and
//!   combat damage to them is prevented, until their next turn.
//! - Bond of Revival's creature keeps haste through the opponent's turn and loses it on its
//!   controller's next.
//! - Fear of Falling and Wasp, Shrinking Savior shrink a creature, and Fear of Falling takes its
//!   flying, through the opponent's turn.
//! - Enter the Infinite: no maximum hand size at this cleanup; back to seven at the next.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["The One Ring", "Bond of Revival", "Fear of Falling", "Wasp, Shrinking Savior", "Enter the Infinite", "Lightning Bolt", "Hill Giant",
        "Serra Angel", "Llanowar Elves"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Play on until player `p`'s precombat main phase of a later turn, declaring the attacks in
/// `attacks` for the active player (none if absent), no blocks, answering a trigger's targets
/// with `targets`, discarding the first cards asked.
fn play_until(t: &mut T, p: usize, attacks: &[(ObjId, Target)], targets: &[Target]) {
    let turn = t.g.turn;
    for _ in 0..400 {
        match t.g.asked() {
            Some((q, Asked::Priority)) if q == p && t.g.active == p && t.g.turn > turn && t.g.part == Part::PrecombatMain && t.g.stack.is_empty() => return,
            Some((q, Asked::Attackers(_))) => {
                let mine: Vec<_> = attacks.iter().copied().filter(|(a, _)| t.g.controller(*a) == q && t.g.battlefield.contains(a)).collect();
                t.g.act(q, Move::Attack(mine)).unwrap();
            }
            Some((q, Asked::Blockers { .. })) => { t.g.act(q, Move::Block(vec![])).unwrap(); }
            Some((q, Asked::Targets { .. })) => { t.g.act(q, Move::ChooseTargets(vec![targets.to_vec()])).unwrap(); }
            Some((q, Asked::Discard { among, count })) => { t.g.act(q, Move::Discard(among[..count].to_vec())).unwrap(); }
            Some((q, Asked::OrderCards { cards, .. })) => { t.g.act(q, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("never reached player {p}'s main phase");
}

/// Would `caster`, given priority now, be allowed to cast Lightning Bolt at player `at`? Tried
/// on a copy of the game.
fn bolt_at(t: &T, caster: usize, at: usize) -> Result<(), String> {
    let mut g = t.g.clone();
    if g.priority != caster { g.act(g.priority, Move::Pass).map_err(|e| e.to_string())?; }
    let bolt = *g.players[caster].hand.iter().find(|o| g.obj(**o).chars.name == "Lightning Bolt").expect("a Lightning Bolt");
    g.players[caster].pool = mana_pool("R");
    g.act(caster, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Player(at)]] }))
}

// Rules: 702.16j, 702.16b, 702.16e
// Given: player 0 casts The One Ring ("When The One Ring enters, if you cast it, you gain
// protection from everything until your next turn."); player 1 controls Hill Giant and holds
// Lightning Bolt.
// When: on player 1's turn, player 1 aims Lightning Bolt at player 0 and attacks them with the
// Giant; then player 0's next turn begins.
// Expect: player 0 can't be the target, and the Giant's damage is prevented; on player 0's
// next turn, Lightning Bolt may target them again.
#[test]
fn r702_16j_the_one_ring_protects_until_your_next_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["The One Ring"]).battlefield(1, &["Hill Giant"]).hand(1, &["Lightning Bolt"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    t.mana(0, "{4}").cast(0, "The One Ring", vec![], mana_pool("{4}")).unwrap();
    t.resolve();
    play_until(&mut t, 1, &[], &[]);
    cite!(["702.16b", "702.16j"]; refused("an illegal target, that player: it has protection from that (702.16b)"): bolt_at(&t, 1, 0));
    play_until(&mut t, 0, &[(giant, Target::Player(0))], &[]);
    cite!(["702.16e", "702.16j"]; assert_eq!(t.g.players[0].life, 20));
    cite!(["702.16j"]; ok: bolt_at(&t, 1, 0));
}

// Rules: 611.2a, 302.6
// Given: player 0 holds Bond of Revival ("Return target creature card from your graveyard to
// the battlefield. It gains haste until your next turn."), with Hill Giant in their graveyard.
// When: player 0 casts it; play goes on to player 1's turn, then to player 0's next.
// Expect: the Giant has haste on player 1's turn, and not on player 0's next.
#[test]
fn r611_2a_bond_of_revival_haste_lasts_until_your_next_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Bond of Revival"]).graveyard(0, &["Hill Giant"]).build();
    let card = t.find_in(0, Zone::Graveyard, "Hill Giant");
    t.mana(0, "{4}{B}").cast(0, "Bond of Revival", vec![Tgt::Object(card)], mana_pool("{4}{B}")).unwrap();
    t.resolve();
    let giant = t.find_in_battlefield("Hill Giant");
    cite!(["611.2a"]; assert!(t.g.has(giant, "Haste")));
    play_until(&mut t, 1, &[], &[]);
    cite!(["611.2a"]; assert!(t.g.has(giant, "Haste")));
    play_until(&mut t, 0, &[], &[]);
    cite!(["611.2a"]; assert!(!t.g.has(giant, "Haste")));
}

// Rules: 611.2a, 613.4c
// Given: player 0 controls Fear of Falling ("Whenever this creature attacks, target creature
// defending player controls gets -2/-0 and loses flying until your next turn.") and Wasp,
// Shrinking Savior ("Whenever Wasp attacks, up to one other target creature gets -3/-0 until
// your next turn. Then draw a card for each creature with power less than 0 on the
// battlefield."); player 1 controls Serra Angel (4/4 flying) and Llanowar Elves (1/1).
// When: Fear of Falling attacks, targeting the Angel; on another board, Wasp attacks,
// targeting the Elves; play goes on to player 1's turn, then player 0's next.
// Expect: on player 1's turn the Angel is 2/4 without flying and the Elves -2/1, and player 0
// drew a card for the Elves; on player 0's next turn both are as printed.
#[test]
fn r611_2a_fear_of_falling_and_wasp_shrink_until_your_next_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Fear of Falling"]).battlefield(1, &["Serra Angel"]).build();
    let (fear, angel) = (t.find_in_battlefield("Fear of Falling"), t.find_in_battlefield("Serra Angel"));
    play_until(&mut t, 1, &[(fear, Target::Player(1))], &[Target::Object(angel)]);
    cite!(["611.2a", "613.4c"]; assert_eq!((t.g.power(angel), t.g.toughness(angel), t.g.has(angel, "Flying")), (Some(2), Some(4), false)));
    play_until(&mut t, 0, &[], &[]);
    cite!(["611.2a"]; assert_eq!((t.g.power(angel), t.g.has(angel, "Flying")), (Some(4), true)));

    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Wasp, Shrinking Savior"]).battlefield(1, &["Llanowar Elves"]).build();
    let (wasp, elves) = (t.find_in_battlefield("Wasp, Shrinking Savior"), t.find_in_battlefield("Llanowar Elves"));
    let hand = t.g.players[0].hand.len();
    play_until(&mut t, 1, &[(wasp, Target::Player(1))], &[Target::Object(elves)]);
    cite!(["611.2a", "613.4c"]; assert_eq!((t.g.power(elves), t.g.toughness(elves)), (Some(-2), Some(1))));
    cite!(["611.2a"]; assert_eq!(t.g.players[0].hand.len(), hand + 1));
    play_until(&mut t, 0, &[], &[]);
    cite!(["611.2a"]; assert_eq!(t.g.power(elves), Some(1)));
}

// Rules: 514.1, 402.2
// Given: player 0 holds Enter the Infinite ("Draw cards equal to the number of cards in your
// library, then put a card from your hand on top of your library. You have no maximum hand
// size until your next turn.") and a library of 10.
// When: player 0 casts it; play goes on through this cleanup, player 1's turn and player 0's
// next turn.
// Expect: player 0 keeps more than seven cards through this cleanup (its ruling); at the
// cleanup of their next turn they discard down to seven.
#[test]
fn r514_1_enter_the_infinite_has_no_maximum_hand_size_until_your_next_turn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Enter the Infinite"]).build();
    t.mana(0, "{8}{U}{U}{U}{U}").cast(0, "Enter the Infinite", vec![], mana_pool("{8}{U}{U}{U}{U}")).unwrap();
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(0, Asked::Objects { among, .. } | Asked::Select { among, .. }) => { let first = among[0]; t.answer(0, Answer::Objects(vec![first])).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    cite!(["402.2"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[0].library.len()), (9, 1)));
    play_until(&mut t, 1, &[], &[]);
    cite!(["514.1", "402.2"]; assert_eq!(t.g.players[0].hand.len(), 9));
    play_until(&mut t, 0, &[], &[]);
    let before = t.g.players[0].hand.len();
    assert_eq!(before, 10, "drew the card on top");
    play_until(&mut t, 1, &[], &[]);
    cite!(["514.1"]; assert_eq!(t.g.players[0].hand.len(), 7));
}
