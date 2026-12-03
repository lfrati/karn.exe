//! Review of Garruk Relentless // Garruk, the Veil-Cursed (5cbc6db) past r603_8_state_triggers:
//! the state trigger at exactly two loyalty counters and not at three; the back face's loyalty
//! abilities on a later turn, with no trigger left to transform him again; the Veil-Cursed's −1
//! (only if a creature was sacrificed) and −3; and a copy of each face (Clever Impersonator): of
//! the front, a Garruk Relentless with its loyalty; of the back, it has no loyalty and is put
//! into its owner's graveyard (306.5b, 704.5i). Every card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

const GARRUK: &str = "Garruk Relentless // Garruk, the Veil-Cursed";

#[test]
fn the_cards_of_these_tests_run() {
    for name in [GARRUK, "Clever Impersonator", "Memnite", "Ornithopter", "Grizzly Bears", "Hill Giant", "Shock"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn loyalty(t: &T, o: ObjId) -> u32 { t.g.obj(o).counters.get("loyalty").copied().unwrap_or(0) }

/// Player `p` controls Garruk with `counters` loyalty, his back face up if `back`, and these
/// creatures; player 1 controls `theirs`.
fn board(back: bool, counters: u32, ours: &[&str], theirs: &[&str], library: &[&str], graveyard: &[&str]) -> (T, ObjId) {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &[GARRUK]).battlefield(0, ours).battlefield(1, theirs)
        .library(0, library).graveyard(0, graveyard).build();
    let garruk = t.find_in_battlefield("Garruk Relentless");
    t.g.set_initial_counters(garruk, "loyalty", counters);
    if back { assert!(t.g.transform(garruk, None)); }
    (t, garruk)
}

fn activate(t: &mut T, source: ObjId, ability: usize, targets: Vec<Vec<Target>>) -> Result<(), String> {
    t.g.act(0, Move::Activate { source, ability, targets, paying: vec![] }).map(|_| ())
}

// Rules: 603.8, 606.3, 712.18
// Given: player 0 controls Garruk Relentless with 3 loyalty ("When Garruk has two or fewer
// loyalty counters on him, transform him." / "0: Garruk deals 3 damage to target creature.
// That creature deals damage equal to its power to him."); player 1 controls Memnite (1/1), or
// on another board Ornithopter (0/2).
// When: his 0 targets Memnite; on the next turn the Veil-Cursed's +1 ("Create a 1/1 black Wolf
// creature token with deathtouch."); on the other board his 0 targets Ornithopter.
// Expect: with Memnite he is left with exactly 2 and transforms; on the next turn the +1 brings
// him to 3, and nothing triggers; with Ornithopter he keeps 3 and doesn't transform.
#[test]
fn r603_8_garruk_transforms_at_exactly_two_and_not_at_three() {
    let (mut t, garruk) = board(false, 3, &[], &["Memnite"], &[], &[]);
    let memnite = t.find_in_battlefield("Memnite");
    activate(&mut t, garruk, 1, vec![vec![Target::Object(memnite)]]).unwrap();
    t.resolve();
    cite!(["603.8", "712.18"]; assert_eq!((loyalty(&t, garruk), t.g.obj(garruk).chars.name.as_str()), (2, "Garruk, the Veil-Cursed")));
    cite!(["606.3"]; refused("a loyalty ability of that permanent has already been activated this turn (606.3)"): activate(&mut t.clone(), garruk, 0, vec![]));
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["606.3"]; ok: activate(&mut t, garruk, 0, vec![]));
    t.resolve();
    cite!(["603.8"]; assert_eq!((loyalty(&t, garruk), t.g.stack.len(), t.g.obj(garruk).chars.name.as_str()), (3, 0, "Garruk, the Veil-Cursed")));
    let wolf = *t.g.battlefield.iter().find(|o| t.g.obj(**o).token()).expect("a Wolf");
    cite!(["712.8e"]; assert!(t.g.has(wolf, "Deathtouch")));

    let (mut t, garruk) = board(false, 3, &[], &["Ornithopter"], &[], &[]);
    let thopter = t.find_in_battlefield("Ornithopter");
    activate(&mut t, garruk, 1, vec![vec![Target::Object(thopter)]]).unwrap();
    t.resolve();
    cite!(["603.8"]; assert_eq!((loyalty(&t, garruk), t.g.obj(garruk).transformed), (3, false)));
    t.expect().rules(["120.3"]).zone(1, Zone::Graveyard, &["Ornithopter"]).check();
}

// Rules: 608.2c, 701.23a, 701.24a
// Given: player 0 controls Garruk, the Veil-Cursed with 2 loyalty ("−1: Sacrifice a creature.
// If you do, search your library for a creature card, reveal it, put it into your hand, then
// shuffle.") and Grizzly Bears, with Hill Giant in the library; on another board, no creature.
// When: player 0 activates the −1 and finds the Giant; on the other board, activates it.
// Expect: the Bears are sacrificed and the Giant is in hand, at 1 loyalty; with no creature
// nothing is sacrificed, nothing searched, and the Giant stays in the library.
#[test]
fn r608_2c_veil_cursed_searches_only_if_a_creature_was_sacrificed() {
    let (mut t, garruk) = board(true, 2, &["Grizzly Bears"], &[], &["Hill Giant"], &[]);
    let giant = t.find_in(0, Zone::Library, "Hill Giant");
    activate(&mut t, garruk, 1, vec![]).unwrap();
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(0, Asked::Objects { among, .. }) => { t.answer(0, Answer::Objects(vec![among[0]])).unwrap(); }
            Boundary::Question(0, Asked::Search { among, .. }) => { assert!(among.contains(&giant)); t.answer(0, Answer::Objects(vec![giant])).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    cite!(["701.23a"]; assert_eq!(loyalty(&t, garruk), 1));
    t.expect().rules(["608.2c", "701.23a"]).zone(0, Zone::Hand, &["Hill Giant"]).zone(0, Zone::Graveyard, &["Grizzly Bears"]).check();

    let (mut t, garruk) = board(true, 2, &[], &[], &["Hill Giant"], &[]);
    activate(&mut t, garruk, 1, vec![]).unwrap();
    cite!(["608.2c"]; assert!(matches!(t.settle(), Boundary::Priority(0)), "nothing is searched"));
    t.expect().rules(["608.2c"]).zone(0, Zone::Hand, &[]).contains(0, Zone::Library, "Hill Giant").check();
}

// Rules: 608.2h, 704.5i
// Given: player 0 controls Garruk, the Veil-Cursed with 3 loyalty ("−3: Creatures you control
// gain trample and get +X/+X until end of turn, where X is the number of creature cards in your
// graveyard.") and Memnite, with Grizzly Bears, Hill Giant and Shock in the graveyard; player 1
// controls Ornithopter.
// When: player 0 activates the −3.
// Expect: Memnite is a 3/3 with trample, Ornithopter is unchanged, and Garruk, at 0 loyalty, is
// put into the graveyard.
#[test]
fn r608_2h_veil_cursed_pumps_by_the_creature_cards_in_the_graveyard() {
    let (mut t, garruk) = board(true, 3, &["Memnite"], &["Ornithopter"], &[], &["Grizzly Bears", "Hill Giant", "Shock"]);
    activate(&mut t, garruk, 2, vec![]).unwrap();
    t.resolve();
    let (memnite, thopter) = (t.find_in_battlefield("Memnite"), t.find_in_battlefield("Ornithopter"));
    cite!(["608.2h"]; assert!(t.g.has(memnite, "Trample") && (t.g.power(memnite), t.g.toughness(memnite)) == (Some(3), Some(3))));
    cite!(["608.2h"]; assert!(!t.g.has(thopter, "Trample") && t.g.power(thopter) == Some(0)));
    cite!(["704.5i"]; assert!(t.g.players[0].graveyard.iter().any(|o| t.g.obj(*o).chars.name == "Garruk Relentless")));
}

/// Player 0 casts Clever Impersonator ("You may have this creature enter as a copy of any
/// nonland permanent on the battlefield.") copying player 1's Garruk.
fn impersonate(back: bool) -> (T, ObjId) {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &[GARRUK]).battlefield(1, &["Memnite"]).hand(0, &["Clever Impersonator"]).build();
    let garruk = t.find_in_battlefield("Garruk Relentless");
    t.g.set_initial_counters(garruk, "loyalty", 3);
    if back { assert!(t.g.transform(garruk, None)); }
    t.mana(0, "{2}{U}{U}").cast(0, "Clever Impersonator", vec![], mana_pool("CCUU")).unwrap();
    for _ in 0..5 {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(0, Asked::Objects { .. } | Asked::OptionalObjects { .. } | Asked::Select { .. }) => { t.answer(0, Answer::Objects(vec![garruk])).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    (t, garruk)
}

// Rules: 306.5b, 704.5i, 707.2
// Given: player 1 controls Garruk Relentless with 3 loyalty and Memnite; player 0 holds Clever
// Impersonator.
// When: player 0 casts it as a copy of Garruk Relentless and activates its Wolf 0; on another
// board, as a copy of Garruk, the Veil-Cursed.
// Expect: the copy of the front face enters with 3 loyalty and makes player 0 a Wolf. The copy
// of the back face has no loyalty, so it is put into player 0's graveyard; player 1's Garruk
// stays. (A copy of the front at two or fewer can't transform (701.27c), so its state trigger
// would trigger again each time it resolves (603.8): a loop this test does not enter.)
#[test]
fn r707_2_a_copy_of_either_face_of_garruk() {
    let (mut t, original) = impersonate(false);
    let copy = *t.g.battlefield.iter().find(|o| **o != original && t.g.obj(**o).chars.name == "Garruk Relentless").expect("a copy of the front");
    cite!(["306.5b"]; assert_eq!(loyalty(&t, copy), 3));
    activate(&mut t, copy, 2, vec![]).unwrap();
    t.resolve();
    cite!(["707.2"]; assert_eq!((loyalty(&t, copy), t.g.obj(copy).chars.name.as_str()), (3, "Garruk Relentless")));
    cite!(["707.2"]; assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).token() && t.g.controller(**o) == 0).count(), 1));

    let (t, original) = impersonate(true);
    cite!(["704.5i"]; assert!(t.g.battlefield.iter().all(|o| *o == original || t.g.obj(*o).chars.name != "Garruk, the Veil-Cursed")));
    t.expect().rules(["306.5b", "704.5i"]).zone(0, Zone::Graveyard, &["Clever Impersonator"]).check();
    cite!(["704.5i"]; assert_eq!(t.g.obj(original).chars.name, "Garruk, the Veil-Cursed"));
}
