//! The Ring's cards no test named (b4040da), on the Ring's rulings and their own text:
//! - Bilbo, Retired Burglar tempts as it enters and again as it leaves.
//! - Gollum, Patient Plotter tempts as it leaves even with no creature left to be the
//!   Ring-bearer (the ruling); from the graveyard it returns to the hand by sacrificing a
//!   creature, only as a sorcery.
//! - Mirrormere Guardian and Rohirrim Lancer tempt as they die, both at once: twice, with no
//!   creature left to be the Ring-bearer.
//! - Samwise the Stouthearted, flashed in, returns only a permanent card put into the graveyard
//!   from the battlefield this turn, then tempts; with no target chosen, it still tempts.
//! - Stalwarts of Osgiliath counts the second card drawn each turn, not the third.
//! - Fiery Inscription's damage resolves before the spell that triggered it (its ruling).
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Bilbo, Retired Burglar", "Gollum, Patient Plotter", "Mirrormere Guardian", "Rohirrim Lancer", "Samwise the Stouthearted",
        "Stalwarts of Osgiliath", "Fiery Inscription", "Unsummon", "Lightning Bolt", "Pyroclasm", "Divination", "Think Twice", "Shock", "Grizzly Bears",
        "Llanowar Elves"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until priority with an empty stack, choosing the first of `pick` offered (a
/// Ring-bearer, a target), or the first offered.
fn settle(t: &mut T, pick: &[ObjId]) {
    for _ in 0..40 {
        match t.settle() {
            Boundary::Question(p, Asked::Select { among, .. } | Asked::Objects { among, .. } | Asked::OptionalObjects { among, .. }) => {
                let chosen = pick.iter().copied().find(|o| among.contains(o)).unwrap_or(among[0]);
                t.answer(p, Answer::Objects(vec![chosen])).unwrap();
            }
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Priority(_) if t.g.stack.is_empty() => return,
            Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("never settled");
}

fn tempted(t: &T, p: usize) -> u32 { t.g.players[p].ring.as_ref().map_or(0, |r| r.tempted) }

// Rules: 701.54a, 603.6a, 603.6c
// Given: player 0 holds Bilbo, Retired Burglar ("When Bilbo enters or leaves the battlefield,
// the Ring tempts you.") and Unsummon.
// When: player 0 casts Bilbo, then returns it to their hand with Unsummon.
// Expect: the Ring tempts player 0 as Bilbo enters (Bilbo becomes the Ring-bearer) and again
// as it leaves: twice.
#[test]
fn r701_54a_bilbo_tempts_as_it_enters_and_as_it_leaves() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Bilbo, Retired Burglar", "Unsummon"]).build();
    t.mana(0, "{1}{U}{R}").cast(0, "Bilbo, Retired Burglar", vec![], mana_pool("{1}{U}{R}")).unwrap();
    settle(&mut t, &[]);
    let bilbo = t.find_in_battlefield("Bilbo, Retired Burglar");
    cite!(["603.6a", "701.54a"]; assert_eq!((tempted(&t, 0), t.g.ring_bearer(0)), (1, Some(bilbo))));
    t.mana(0, "{U}").cast(0, "Unsummon", vec![Tgt::Object(bilbo)], mana_pool("{U}")).unwrap();
    settle(&mut t, &[]);
    cite!(["603.6c", "701.54a"]; assert_eq!((tempted(&t, 0), t.g.ring_bearer(0)), (2, None)));
}

// Rules: 701.54a, 603.6c
// Given: player 0 controls Gollum, Patient Plotter ("When Gollum leaves the battlefield, the
// Ring tempts you."), their only creature, and holds Lightning Bolt.
// When: player 0 bolts Gollum.
// Expect: the Ring tempts player 0 with no creature to choose (the ruling): tempted once, no
// Ring-bearer.
#[test]
fn r701_54a_gollum_leaving_tempts_with_no_creature_left() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Gollum, Patient Plotter"]).hand(0, &["Lightning Bolt"]).build();
    let gollum = t.find_in_battlefield("Gollum, Patient Plotter");
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(gollum)], mana_pool("{R}")).unwrap();
    settle(&mut t, &[]);
    cite!(["603.6c", "701.54a"]; assert_eq!((tempted(&t, 0), t.g.ring_bearer(0)), (1, None)));
}

// Rules: 602.5d, 307.1, 602.2
// Given: Gollum, Patient Plotter ("{B}, Sacrifice a creature: Return this card from your
// graveyard to your hand. Activate only as a sorcery.") is in player 0's graveyard; player 0
// controls Grizzly Bears.
// When: player 0 activates it on player 1's turn, then in their own main phase.
// Expect: refused on player 1's turn; in player 0's main phase, the Bears are sacrificed and
// Gollum returns to the hand.
#[test]
fn r602_5d_gollum_returns_from_the_graveyard_only_as_a_sorcery() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).graveyard(0, &["Gollum, Patient Plotter"]).battlefield(0, &["Grizzly Bears"]).build();
    let (gollum, bears) = (t.find_in(0, Zone::Graveyard, "Gollum, Patient Plotter"), t.find_in_battlefield("Grizzly Bears"));
    let ability = t.g.abilities(gollum).iter().position(|a| matches!(&**a, ir::Ability::Activated { .. })).expect("an activated ability");
    let activate = |source| Move::Activate { source, ability, targets: vec![], paying: vec![vec![bears]] };
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{B}");
    cite!(["602.5d", "307.1"]; refused("that ability is activated only as a sorcery: in a main phase of your own turn with the stack empty (602.5d)"): t.g.clone().act(0, paid("B", activate(gollum))));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Gollum, Patient Plotter"]).battlefield(0, &["Grizzly Bears"]).build();
    let (gollum, bears) = (t.find_in(0, Zone::Graveyard, "Gollum, Patient Plotter"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{B}");
    t.g.act(0, paid("B", Move::Activate { source: gollum, ability, targets: vec![], paying: vec![vec![bears]] })).unwrap();
    settle(&mut t, &[]);
    cite!(["602.2"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Gollum, Patient Plotter")));
    cite!(["602.2"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears")));
    cite!(["602.2"]; assert!(t.g.battlefield.is_empty()));
}

// Rules: 701.54a, 700.4
// Given: player 0 controls Mirrormere Guardian (4/2) and Rohirrim Lancer (1/1), each "When
// this creature dies, the Ring tempts you.", and Grizzly Bears, and holds Pyroclasm ("2
// damage to each creature").
// When: Pyroclasm kills all three.
// Expect: the Ring tempts player 0 once for each of the two: twice, with no Ring-bearer.
#[test]
fn r701_54a_mirrormere_guardian_and_rohirrim_lancer_tempt_as_they_die() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Mirrormere Guardian", "Rohirrim Lancer", "Grizzly Bears"])
        .hand(0, &["Pyroclasm"]).build();
    t.mana(0, "{1}{R}").cast(0, "Pyroclasm", vec![], mana_pool("{1}{R}")).unwrap();
    settle(&mut t, &[]);
    cite!(["700.4", "701.54a"]; assert_eq!((tempted(&t, 0), t.g.ring_bearer(0)), (2, None)));
}

// Rules: 400.7, 701.54a, 702.8a
// Given: player 0 controls Grizzly Bears; Llanowar Elves is in their graveyard from before;
// they hold Samwise the Stouthearted ("Flash / When Samwise enters, choose up to one target
// permanent card in your graveyard that was put there from the battlefield this turn. Return
// it to your hand. Then the Ring tempts you.") and Lightning Bolt. It is player 1's turn.
// When: player 0 bolts the Bears, then flashes in Samwise.
// Expect: the Bears' card may be the target, the Elves can't; the Bears return to the hand and
// Samwise becomes the Ring-bearer. With no target chosen, the Ring still tempts.
#[test]
fn r400_7_samwise_returns_a_card_put_there_from_the_battlefield_this_turn() {
    for choose in [true, false] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Grizzly Bears"]).graveyard(0, &["Llanowar Elves"])
            .hand(0, &["Samwise the Stouthearted", "Lightning Bolt"]).build();
        let (bears, elves) = (t.find_in_battlefield("Grizzly Bears"), t.find_in(0, Zone::Graveyard, "Llanowar Elves"));
        t.g.act(1, Move::Pass).unwrap();
        t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(bears)], mana_pool("{R}")).unwrap();
        settle(&mut t, &[]);
        let card = t.find_in(0, Zone::Graveyard, "Grizzly Bears");
        t.g.act(1, Move::Pass).unwrap();
        t.mana(0, "{1}{W}").cast(0, "Samwise the Stouthearted", vec![], mana_pool("{1}{W}")).unwrap();
        for _ in 0..20 {
            match t.settle() {
                Boundary::Question(0, Asked::Targets { .. }) => {
                    cite!(["400.7"]; case: choose; refused("an illegal target, Llanowar Elves: it doesn't match the target's description (115.1)"): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(elves)]])));
                    t.g.act(0, Move::ChooseTargets(vec![if choose { vec![Target::Object(card)] } else { vec![] }])).unwrap();
                }
                Boundary::Question(p, Asked::Select { among, .. } | Asked::Objects { among, .. }) => { t.answer(p, Answer::Objects(vec![among[0]])).unwrap(); }
                Boundary::Priority(_) if t.g.stack.is_empty() => break,
                Boundary::Priority(p) => { t.g.act(p, Move::Pass).unwrap(); }
                other => panic!("{other:?}"),
            }
        }
        let samwise = t.find_in_battlefield("Samwise the Stouthearted");
        cite!(["400.7"]; case: choose; assert_eq!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Grizzly Bears"), choose));
        cite!(["701.54a"]; case: choose; assert_eq!((tempted(&t, 0), t.g.ring_bearer(0)), (1, Some(samwise))));
    }
}

// Rules: 121.2, 603.2
// Given: player 0 controls Stalwarts of Osgiliath ("Whenever you draw your second card each
// turn, put a +1/+1 counter on this creature.") and holds Divination ("Draw two cards.") and
// Think Twice ("Draw a card."); no card was drawn this turn.
// When: player 0 casts Divination, then Think Twice.
// Expect: one counter, for the second card; the first and third add none.
#[test]
fn r121_2_stalwarts_of_osgiliath_counts_the_second_card_drawn() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Stalwarts of Osgiliath"]).hand(0, &["Divination", "Think Twice"]).build();
    let stalwarts = t.find_in_battlefield("Stalwarts of Osgiliath");
    t.mana(0, "{2}{U}").cast(0, "Divination", vec![], mana_pool("{2}{U}")).unwrap();
    settle(&mut t, &[]);
    cite!(["121.2", "603.2"]; assert_eq!(t.g.counters(Target::Object(stalwarts)).get("+1/+1").copied(), Some(1)));
    t.mana(0, "{1}{U}").cast(0, "Think Twice", vec![], mana_pool("{1}{U}")).unwrap();
    settle(&mut t, &[]);
    cite!(["121.2", "603.2"]; assert_eq!(t.g.counters(Target::Object(stalwarts)).get("+1/+1").copied(), Some(1)));
}

// Rules: 603.3, 405.5
// Given: player 0 controls Fiery Inscription ("Whenever you cast an instant or sorcery spell,
// this enchantment deals 2 damage to each opponent.") and holds Shock.
// When: player 0 casts Shock at player 1.
// Expect: the trigger resolves first (its ruling): player 1 is at 18 with Shock still on the
// stack, then at 16.
#[test]
fn r603_3_fiery_inscription_resolves_before_the_spell() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Fiery Inscription"]).hand(0, &["Shock"]).build();
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Player(1)], mana_pool("{R}")).unwrap();
    t.pass_all();
    let shock_on_stack = t.g.stack.iter().any(|o| t.g.obj(*o).chars.name == "Shock");
    cite!(["603.3", "405.5"]; assert_eq!((t.g.players[1].life, shock_on_stack), (18, true)));
    t.resolve();
    cite!(["603.3"]; assert_eq!(t.g.players[1].life, 16));
}
