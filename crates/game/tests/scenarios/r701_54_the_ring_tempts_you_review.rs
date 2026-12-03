//! More of "The Ring tempts you" and what came with it (b4040da), past
//! r701_54_the_ring_tempts_you, on the cards' rulings:
//! - Claim the Precious, its target gone, doesn't resolve: the Ring doesn't tempt.
//! - Slip On the Ring takes back a creature you own but don't control, a new object, which the
//!   Ring may make your Ring-bearer.
//! - The Ring-bearer is legendary: a nonlegendary namesake and a Clone of it are left alone,
//!   and being a Ring-bearer isn't copied (701.54b). Likewise On Serra's Wings.
//! - Leyline of Singularity makes nonland permanents legendary, so the legend rule applies.
//! - A supertype an effect gives keeps the others: Glittering Frost keeps a Forest basic, and
//!   Genju of the Realm's land is still a basic Forest.
//! - "Can't be blocked by creatures with greater power" compares powers as blockers are
//!   declared; once blocked, a change of power doesn't undo the block (Prehistoric Pet).
//! - Tempted three times, the Ring makes each blocking creature's controller sacrifice it.
//!
//! Every card is read from its Oracle text.
use crate::support::*;
use ir::{CardType, Supertype};

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Claim the Precious", "Slip On the Ring", "Birthday Escape", "Act of Treason", "Clone", "On Serra's Wings", "Leyline of Singularity",
        "Glittering Frost", "Genju of the Realm", "Prehistoric Pet", "Giant Growth", "Llanowar Elves", "Wall of Wood", "Grizzly Bears", "Hill Giant", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until priority with an empty stack, choosing the first of `pick` offered (a
/// Ring-bearer, a creature to copy, what the legend rule keeps), or the first offered.
fn settle(t: &mut T, pick: &[ObjId]) {
    for _ in 0..40 {
        match t.settle() {
            Boundary::Question(p, Asked::Select { among, .. } | Asked::Objects { among, .. } | Asked::OptionalObjects { among, .. }) => {
                let chosen = pick.iter().copied().find(|o| among.contains(o)).unwrap_or(among[0]);
                t.answer(p, Answer::Objects(vec![chosen])).unwrap();
            }
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) => return,
            other => panic!("{other:?}"),
        }
    }
    panic!("never settled");
}

fn all(t: &T, name: &str) -> Vec<ObjId> {
    t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == name).collect()
}

fn legendary(t: &T, o: ObjId) -> bool { t.g.seen(o, None).supertypes.contains(&Supertype::Legendary) }

fn tempted(t: &T, p: usize) -> u32 { t.g.players[p].ring.as_ref().map_or(0, |r| r.tempted) }

// Rules: 608.2b, 701.54a
// Given: player 0 controls Grizzly Bears and holds Claim the Precious ("Destroy target
// creature. The Ring tempts you."); player 1 controls Hill Giant.
// When: player 0 casts it at the Giant, which is destroyed before it resolves.
// Expect: the spell doesn't resolve, so the Ring doesn't tempt player 0 (its ruling): no
// emblem, no Ring-bearer.
#[test]
fn r608_2b_claim_the_precious_without_its_target_doesnt_tempt() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Claim the Precious"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    t.mana(0, "{1}{B}{B}").cast(0, "Claim the Precious", vec![Tgt::Object(giant)], mana_pool("{1}{B}{B}")).unwrap();
    t.g.destroy(giant);
    settle(&mut t, &[]);
    cite!(["608.2b", "701.54a"]; assert_eq!((t.g.players[0].ring.is_none(), t.g.ring_bearer(0)), (true, None)));
}

// Rules: 400.7, 701.54a, 115.1
// Given: player 0 owns Grizzly Bears and holds Slip On the Ring ("Exile target creature you
// own, then return it to the battlefield under your control. The Ring tempts you."); player 1
// takes the Bears with Act of Treason on their turn.
// When: player 0 casts Slip On the Ring at the Bears.
// Expect: a creature you own but don't control is a legal target (its ruling); the Bears
// return under player 0's control as a new object, which becomes player 0's Ring-bearer, and
// is legendary.
#[test]
fn r400_7_slip_on_the_ring_takes_back_a_creature_you_own_as_your_ring_bearer() {
    let mut t = Board::new(2).fill(5).active(1).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).hand(0, &["Slip On the Ring"]).hand(1, &["Act of Treason"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(1, "{2}{R}").cast(1, "Act of Treason", vec![Tgt::Object(bears)], mana_pool("{2}{R}")).unwrap();
    settle(&mut t, &[]);
    assert_eq!(t.g.controller(bears), 1);
    t.g.act(1, Move::Pass).unwrap();
    t.mana(0, "{1}{W}");
    cite!(["115.1"]; ok: t.cast(0, "Slip On the Ring", vec![Tgt::Object(bears)], mana_pool("{1}{W}")));
    settle(&mut t, &[]);
    let back = all(&t, "Grizzly Bears");
    cite!(["400.7"]; assert!(back.len() == 1 && back[0] != bears && t.g.controller(back[0]) == 0));
    cite!(["701.54a", "701.54c"]; assert_eq!((t.g.ring_bearer(0), legendary(&t, back[0]), tempted(&t, 0)), (Some(back[0]), true, 1)));
}

// Rules: 701.54b, 704.5j, 707.2
// Given: player 0 controls two Grizzly Bears and holds Birthday Escape ("Draw a card. The Ring
// tempts you.") and Clone.
// When: the Ring makes one Bears the Ring-bearer; then player 0 casts Clone copying it.
// Expect: only the Ring-bearer is legendary, so the legend rule leaves both Bears; the Clone
// copies neither the designation nor the legendary supertype the Ring gives (701.54b): it
// isn't legendary or a Ring-bearer, and all three stay.
#[test]
fn r701_54b_a_ring_bearer_is_alone_in_being_legendary_and_isnt_copied() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Grizzly Bears"]).hand(0, &["Birthday Escape", "Clone"]).build();
    let bears = all(&t, "Grizzly Bears");
    t.mana(0, "{U}").cast(0, "Birthday Escape", vec![], mana_pool("{U}")).unwrap();
    settle(&mut t, &[bears[0]]);
    cite!(["701.54a"]; assert_eq!(t.g.ring_bearer(0), Some(bears[0])));
    cite!(["704.5j"]; assert_eq!((all(&t, "Grizzly Bears"), legendary(&t, bears[0]), legendary(&t, bears[1])), (bears.clone(), true, false)));
    t.mana(0, "{3}{U}").cast(0, "Clone", vec![], mana_pool("{3}{U}")).unwrap();
    settle(&mut t, &[bears[0]]);
    let now = all(&t, "Grizzly Bears");
    let clone = *now.iter().find(|o| !bears.contains(o)).expect("the Clone, a Grizzly Bears");
    cite!(["701.54b", "707.2"]; assert_eq!((legendary(&t, clone), t.g.ring_bearer(0)), (false, Some(bears[0]))));
    cite!(["704.5j"]; assert_eq!(now.len(), 3));
}

// Rules: 704.5j, 205.1b
// Given: player 0 controls two Grizzly Bears and holds On Serra's Wings ("Enchanted creature
// is legendary, gets +1/+1, and has flying, vigilance, and lifelink.").
// When: player 0 casts it on one of them.
// Expect: that Bears is a legendary 3/3; the other isn't legendary, so the legend rule doesn't
// apply (its ruling): both stay.
#[test]
fn r704_5j_on_serras_wings_makes_one_of_two_namesakes_legendary() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Grizzly Bears"]).hand(0, &["On Serra's Wings"]).build();
    let bears = all(&t, "Grizzly Bears");
    t.mana(0, "{3}{W}").cast(0, "On Serra's Wings", vec![Tgt::Object(bears[0])], mana_pool("{3}{W}")).unwrap();
    settle(&mut t, &[]);
    cite!(["205.1b"]; assert_eq!((legendary(&t, bears[0]), t.g.power(bears[0]), t.g.toughness(bears[0]), legendary(&t, bears[1])), (true, Some(3), Some(3), false)));
    cite!(["704.5j"]; assert_eq!(all(&t, "Grizzly Bears"), bears));
}

// Rules: 704.5j, 205.4a
// Given: player 0 controls two Grizzly Bears and two Forests and holds Leyline of Singularity
// ("All nonland permanents are legendary.").
// When: player 0 casts it.
// Expect: the Leyline and the Bears are legendary; the legend rule keeps one Bears, the other
// goes to the graveyard; the Forests aren't legendary and both stay.
#[test]
fn r704_5j_leyline_of_singularity_puts_namesakes_to_the_legend_rule() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Grizzly Bears", "Forest", "Forest"]).hand(0, &["Leyline of Singularity"]).build();
    let (bears, forests) = (all(&t, "Grizzly Bears"), all(&t, "Forest"));
    t.mana(0, "{2}{U}{U}").cast(0, "Leyline of Singularity", vec![], mana_pool("{2}{U}{U}")).unwrap();
    settle(&mut t, &[bears[1]]);
    let leyline = t.find_in_battlefield("Leyline of Singularity");
    cite!(["205.4a"]; assert_eq!((legendary(&t, leyline), legendary(&t, bears[1]), forests.iter().any(|f| legendary(&t, *f))), (true, true, false)));
    cite!(["704.5j"]; assert_eq!((all(&t, "Grizzly Bears"), all(&t, "Forest")), (vec![bears[1]], forests)));
    cite!(["704.5j"]; assert_eq!(t.g.players[0].graveyard.iter().filter(|o| t.g.obj(**o).chars.name == "Grizzly Bears").count(), 1));
}

// Rules: 205.1b, 205.4b
// Given: player 0 controls two Forests and holds Glittering Frost ("Enchanted land is snow.")
// and Genju of the Realm ("{2}: Enchanted land becomes a legendary 8/12 Spirit creature with
// trample until end of turn. It's still a land.").
// When: player 0 casts Glittering Frost on one Forest and Genju of the Realm on the other, and
// activates the Genju.
// Expect: the first Forest is a basic snow Forest (its ruling); the second is a basic
// legendary 8/12 Forest Spirit land creature.
#[test]
fn r205_1b_a_supertype_given_keeps_the_others() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Forest", "Forest"]).hand(0, &["Glittering Frost", "Genju of the Realm"]).build();
    let forests = all(&t, "Forest");
    t.mana(0, "{2}{G}").cast(0, "Glittering Frost", vec![Tgt::Object(forests[0])], mana_pool("{2}{G}")).unwrap();
    settle(&mut t, &[]);
    t.mana(0, "{W}{U}{B}{R}{G}").cast(0, "Genju of the Realm", vec![Tgt::Object(forests[1])], mana_pool("{W}{U}{B}{R}{G}")).unwrap();
    settle(&mut t, &[]);
    t.mana(0, "{2}").activate(0, "Genju of the Realm", 1, vec![], mana_pool("{2}")).unwrap();
    settle(&mut t, &[]);
    let (frost, genju) = (t.g.seen(forests[0], None), t.g.seen(forests[1], None));
    let names = |subtypes: &[ir::Subtype]| subtypes.iter().map(|s| s.name().to_owned()).collect::<Vec<_>>();
    cite!(["205.4b"]; assert_eq!((frost.supertypes.contains(&Supertype::Basic), frost.supertypes.contains(&Supertype::Snow), names(&frost.subtypes)), (true, true, vec!["Forest".to_owned()])));
    cite!(["205.1b", "205.4b"]; assert_eq!((genju.supertypes.contains(&Supertype::Basic), genju.supertypes.contains(&Supertype::Legendary)), (true, true)));
    cite!(["205.1b"]; assert!(genju.types.contains(&CardType::Land) && genju.types.contains(&CardType::Creature)));
    cite!(["205.1b"]; assert!(names(&genju.subtypes).contains(&"Forest".to_owned()) && names(&genju.subtypes).contains(&"Spirit".to_owned())));
    cite!(["205.1b"]; assert_eq!((t.g.power(forests[1]), t.g.toughness(forests[1])), (Some(8), Some(12))));
}

// Rules: 509.1b, 509.1h
// Given: player 0 controls Prehistoric Pet (1/2; "This creature can't be blocked by creatures
// with greater power."); player 1 controls Hill Giant (3/3) and Llanowar Elves (1/1) and holds
// Giant Growth.
// When: the Pet attacks; the Elves block it; player 1 casts Giant Growth on the Elves.
// Expect: the Giant can't block it, the Elves can; once blocked, the Elves' greater power
// doesn't undo the block (its ruling): the Pet is dealt 4 and dies, player 1 isn't dealt
// damage.
#[test]
fn r509_1h_prehistoric_pet_stays_blocked_by_a_creature_grown_greater() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Prehistoric Pet"]).battlefield(1, &["Hill Giant", "Llanowar Elves"]).hand(1, &["Giant Growth"]).build();
    let (pet, giant, elves) = (t.find_in_battlefield("Prehistoric Pet"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Llanowar Elves"));
    cite!(["509.1b"]; assert_eq!((t.g.cant_block(giant, pet, &[giant]), t.g.cant_block(elves, pet, &[elves])), (true, false)));
    let mut grown = false;
    for _ in 0..100 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => { t.g.act(0, Move::Attack(vec![(pet, Target::Player(1))])).unwrap(); }
            Some((1, Asked::Blockers { .. })) => { t.g.act(1, Move::Block(vec![(elves, pet)])).unwrap(); }
            Some((1, Asked::Priority)) if t.g.part == Part::DeclareBlockers && !grown => {
                grown = true;
                t.mana(1, "{G}").cast(1, "Giant Growth", vec![Tgt::Object(elves)], mana_pool("{G}")).unwrap();
            }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    assert!(grown, "Giant Growth was cast");
    cite!(["509.1h"]; assert_eq!((t.g.battlefield.contains(&pet), t.g.battlefield.contains(&elves), t.g.players[1].life), (false, true, 20)));
}

// Rules: 509.1b, 701.54c
// Given: player 0's Ring-bearer is Grizzly Bears (2/2); player 0 holds Giant Growth; player 1
// controls Hill Giant (3/3).
// When: player 0 casts Giant Growth on the Bears.
// Expect: before, the Giant can't block the Bears; at 5/5, it can.
#[test]
fn r509_1b_the_ring_bearer_compares_its_power_as_it_is() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Birthday Escape", "Giant Growth"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{U}").cast(0, "Birthday Escape", vec![], mana_pool("{U}")).unwrap();
    settle(&mut t, &[]);
    cite!(["701.54c", "509.1b"]; assert!(t.g.cant_block(giant, bears, &[giant])));
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(bears)], mana_pool("{G}")).unwrap();
    settle(&mut t, &[]);
    cite!(["701.54c", "509.1b"]; assert!(!t.g.cant_block(giant, bears, &[giant])));
}

// Rules: 701.54c, 603.2, 511.3
// Given: the Ring has tempted player 0 three times, Grizzly Bears their Ring-bearer; player 1
// controls two Walls of Wood (0/3).
// When: the Bears attack and both Walls block them.
// Expect: the Ring's third ability triggers for each blocking creature: both Walls are
// sacrificed at end of combat; the Bears survive.
#[test]
fn r701_54c_each_blocking_creature_is_sacrificed() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Wall of Wood", "Wall of Wood"]).hand(0, &["Birthday Escape"; 3]).build();
    let (bears, walls) = (t.find_in_battlefield("Grizzly Bears"), all(&t, "Wall of Wood"));
    for _ in 0..3 {
        let card = t.g.players[0].hand.iter().copied().find(|o| t.g.obj(*o).chars.name == "Birthday Escape").unwrap();
        t.mana(0, "{U}");
        t.g.act(0, paid("U", Move::Cast { card, targets: vec![] })).unwrap();
        settle(&mut t, &[]);
    }
    for _ in 0..100 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => { t.g.act(0, Move::Attack(vec![(bears, Target::Player(1))])).unwrap(); }
            Some((1, Asked::Blockers { .. })) => { t.g.act(1, Move::Block(walls.iter().map(|w| (*w, bears)).collect())).unwrap(); }
            Some((p, Asked::Order(abilities))) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Some((p, Asked::Divide { .. })) => { t.g.act(p, Move::Divide(vec![(Target::Object(walls[0]), 2)])).unwrap(); }
            Some((p, Asked::OrderCards { cards, .. })) => { t.g.act(p, Move::Choose(Answer::Objects(cards))).unwrap(); }
            Some((p, Asked::Select { among, .. } | Asked::Objects { among, .. })) => { let first = among[0]; t.answer(p, Answer::Objects(vec![first])).unwrap(); }
            Some((_, Asked::Priority)) if t.g.part == Part::PostcombatMain => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    cite!(["701.54c", "603.2", "511.3"]; assert!(walls.iter().all(|w| t.g.players[1].graveyard.contains(w) || !t.g.battlefield.contains(w))));
    cite!(["701.54c"]; assert!(all(&t, "Wall of Wood").is_empty() && t.g.battlefield.contains(&bears)));
}
