//! Review of "each player puts their own onto the battlefield" (fad900d) past the
//! r101_4_each_player_puts_their_own check, on the side that must not change: what each player
//! may choose is only what the text describes (Show and Tell's card types, Iwamori's legendary
//! creature, Crypt Champion's mana value 3 or less, Exhume's creature card); Exhume can't be
//! declined by a player who has a creature card; Enslaved Horror asks only the other players;
//! Fall of the Thran returns two land cards of each player, all of one who has fewer. Every
//! card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Show and Tell", "Exhume", "Iwamori of the Open Fist", "Crypt Champion", "Enslaved Horror", "Fall of the Thran", "Jace Beleren",
        "Isamaru, Hound of Konda", "Lightning Bolt", "Ornithopter", "Grizzly Bears", "Hill Giant", "Serra Angel", "Shock", "Forest", "Mountain"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolve, answering each question: "may" with yes, trigger order as it comes, and a choice of
/// objects with the first `count` of them, by name in `picks` where given. Returns who was asked
/// "may" and each choice of objects offered, by player.
fn drive(t: &mut T, picks: &[(usize, &[&str])]) -> (Vec<usize>, Vec<(usize, Vec<String>)>) {
    let (mut mays, mut offers) = (Vec::new(), Vec::new());
    for _ in 0..50 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { mays.push(p); t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Order(a)) => { t.g.act(p, Move::Order((0..a.len()).collect())).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. } | Asked::OptionalObjects { among, count, .. }) => {
                let mut names: Vec<String> = among.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
                names.sort();
                offers.push((p, names));
                let chosen: Vec<ObjId> = match picks.iter().find(|(who, _)| *who == p) {
                    Some((_, wanted)) => wanted.iter().map(|n| *among.iter().find(|o| t.g.obj(**o).chars.name == *n).expect("offered")).collect(),
                    None => among.iter().copied().take(count).collect(),
                };
                t.answer(p, Answer::Objects(chosen)).unwrap();
            }
            Boundary::Question(p, other) => panic!("unexpected question to {p}: {other:?}"),
            _ => break,
        }
    }
    (mays, offers)
}

// Rules: 101.4, 609.3
// Given: player 0 holds Show and Tell ("Each player may put an artifact, creature, enchantment,
// or land card from their hand onto the battlefield."), Ornithopter, Grizzly Bears, Lightning
// Bolt and Jace Beleren; player 1 holds Shock and a Forest.
// When: player 0 casts Show and Tell, tries to put Jace, then puts Ornithopter; player 1 puts
// what they may.
// Expect: player 0 is offered Ornithopter and the Bears, not the Bolt nor Jace, and choosing Jace
// is refused; player 1 puts the Forest; the Bolt, Jace, the Bears and Shock stay in hand.
#[test]
fn r101_4_show_and_tell_offers_only_the_card_types_it_names() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Show and Tell", "Ornithopter", "Grizzly Bears", "Lightning Bolt", "Jace Beleren"])
        .hand(1, &["Shock", "Forest"]).build();
    t.mana(0, "{2}{U}").cast(0, "Show and Tell", vec![], mana_pool("CCU")).unwrap();
    assert!(matches!(t.settle(), Boundary::Question(0, Asked::May)));
    t.answer(0, Answer::Yes).unwrap();
    let Boundary::Question(0, Asked::Objects { among, .. } | Asked::OptionalObjects { among, .. }) = t.settle() else { panic!("{:?}", t.g.asked()) };
    let mut names: Vec<&str> = among.iter().map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    names.sort();
    cite!(["101.4"]; assert_eq!(names, ["Grizzly Bears", "Ornithopter"]));
    let jace = t.find_in(0, Zone::Hand, "Jace Beleren");
    cite!(["101.4"]; refused("a chosen object is not among the offered objects to choose (608.2d)"): t.g.clone().act(0, Move::Choose(Answer::Objects(vec![jace]))).map(|_| ()));
    t.choose(0, &["Ornithopter"]).unwrap();
    let (mays, offers) = drive(&mut t, &[]);
    cite!(["101.4"]; assert_eq!(mays, [1]));
    cite!(["609.3"]; assert!(offers.iter().all(|(_, names)| !names.iter().any(|n| n == "Shock")), "{offers:?}"));
    t.resolve();
    t.expect().rules(["101.4"]).zone(0, Zone::Battlefield, &["Ornithopter"]).zone(1, Zone::Battlefield, &["Forest"])
        .zone(0, Zone::Hand, &["Grizzly Bears", "Jace Beleren", "Lightning Bolt"]).zone(1, Zone::Hand, &["Shock"]).check();
}

// Rules: 101.4, 608.2d
// Given: player 0 holds Exhume ("Each player puts a creature card from their graveyard onto the
// battlefield.") and has Grizzly Bears, Hill Giant and Shock in the graveyard; player 1 has none.
// When: player 0 casts Exhume, tries to choose nothing, then chooses the Giant.
// Expect: player 0 is offered the Bears and the Giant, not Shock; choosing nothing is refused;
// the Giant enters and the Bears stay.
#[test]
fn r101_4_exhume_must_put_a_creature_card_when_there_is_one() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Exhume"]).graveyard(0, &["Grizzly Bears", "Hill Giant", "Shock"]).build();
    t.mana(0, "{1}{B}").cast(0, "Exhume", vec![], mana_pool("CB")).unwrap();
    let Boundary::Question(0, Asked::Objects { among, count: 1, .. }) = t.settle() else { panic!("{:?}", t.g.asked()) };
    let mut names: Vec<&str> = among.iter().map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    names.sort();
    cite!(["101.4"]; assert_eq!(names, ["Grizzly Bears", "Hill Giant"]));
    cite!(["608.2d"]; refused("choose exactly 1 of them to choose (608.2d)"): t.g.clone().act(0, Move::Choose(Answer::Objects(vec![]))).map(|_| ()));
    t.choose(0, &["Hill Giant"]).unwrap();
    t.resolve();
    t.expect().rules(["101.4"]).zone(0, Zone::Battlefield, &["Hill Giant"]).zone(0, Zone::Graveyard, &["Exhume", "Grizzly Bears", "Shock"]).check();
}

// Rules: 101.4, 110.2
// Given: player 0 holds Iwamori of the Open Fist ("When Iwamori enters, each opponent may put a
// legendary creature card from their hand onto the battlefield."); player 1 holds Isamaru,
// Hound of Konda and Grizzly Bears.
// When: player 0 casts Iwamori; player 1 accepts.
// Expect: only player 1 is asked, and only Isamaru is put, under player 1's control; the Bears
// stay in hand.
#[test]
fn r101_4_iwamori_offers_only_a_legendary_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Iwamori of the Open Fist", "Isamaru, Hound of Konda"])
        .hand(1, &["Isamaru, Hound of Konda", "Grizzly Bears"]).build();
    t.mana(0, "{2}{G}{G}").cast(0, "Iwamori of the Open Fist", vec![], mana_pool("CCGG")).unwrap();
    let (mays, offers) = drive(&mut t, &[]);
    cite!(["101.4"]; assert_eq!(mays, [1]));
    cite!(["101.4"]; assert!(offers.iter().all(|(p, names)| *p == 1 && names == &["Isamaru, Hound of Konda"]), "{offers:?}"));
    t.expect().rules(["101.4"]).zone(1, Zone::Battlefield, &["Isamaru, Hound of Konda"]).zone(1, Zone::Hand, &["Grizzly Bears"])
        .zone(0, Zone::Hand, &["Isamaru, Hound of Konda"]).check();
    let isamaru = t.find_in(1, Zone::Battlefield, "Isamaru, Hound of Konda");
    cite!(["110.2"]; assert_eq!(t.g.controller(isamaru), 1));
}

// Rules: 101.4, 202.3
// Given: player 0 holds Crypt Champion ("When this creature enters, each player puts a creature
// card with mana value 3 or less from their graveyard onto the battlefield. When this creature
// enters, sacrifice it unless {R} was spent to cast it.") and has Grizzly Bears and Hill Giant in
// the graveyard; player 1 has Serra Angel.
// When: player 0 casts it with {3}{B}.
// Expect: the Bears (mana value 2) enter, not the Giant (4) nor the Angel (5); the Champion,
// cast without {R}, is sacrificed.
#[test]
fn r202_3_crypt_champion_returns_only_mana_value_3_or_less() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Crypt Champion"]).graveyard(0, &["Grizzly Bears", "Hill Giant"])
        .graveyard(1, &["Serra Angel"]).build();
    t.mana(0, "{3}{B}").cast(0, "Crypt Champion", vec![], mana_pool("CCCB")).unwrap();
    let (_, offers) = drive(&mut t, &[]);
    cite!(["202.3"]; assert!(offers.iter().all(|(_, names)| names.iter().all(|n| n == "Grizzly Bears")), "{offers:?}"));
    t.expect().rules(["202.3"]).zone(0, Zone::Battlefield, &["Grizzly Bears"]).zone(0, Zone::Graveyard, &["Crypt Champion", "Hill Giant"])
        .zone(1, Zone::Graveyard, &["Serra Angel"]).check();
}

// Rules: 101.4, 102.3
// Given: player 0 holds Enslaved Horror ("When this creature enters, each other player may
// return a creature card from their graveyard to the battlefield.") and has Grizzly Bears in
// the graveyard; player 1 has Hill Giant.
// When: player 0 casts it; player 1 accepts.
// Expect: only player 1 is asked; the Giant enters under player 1's control, and player 0's
// Bears stay in the graveyard.
#[test]
fn r101_4_enslaved_horror_asks_only_the_other_players() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Enslaved Horror"]).graveyard(0, &["Grizzly Bears"]).graveyard(1, &["Hill Giant"]).build();
    t.mana(0, "{3}{B}").cast(0, "Enslaved Horror", vec![], mana_pool("CCCB")).unwrap();
    let (mays, _) = drive(&mut t, &[]);
    cite!(["102.3"]; assert_eq!(mays, [1]));
    t.expect().rules(["102.3"]).zone(0, Zone::Battlefield, &["Enslaved Horror"]).zone(1, Zone::Battlefield, &["Hill Giant"])
        .zone(0, Zone::Graveyard, &["Grizzly Bears"]).check();
    let giant = t.find_in_battlefield("Hill Giant");
    cite!(["110.2"]; assert_eq!(t.g.controller(giant), 1));
}

// Rules: 101.4, 609.3, 714.2b
// Given: player 0 controls Fall of the Thran with one lore counter ("II, III — Each player
// returns two land cards from their graveyard to the battlefield.") and has three Forests in the
// graveyard; player 1 has one Mountain.
// When: on player 0's next turn its second chapter triggers and resolves; player 0 chooses two
// Forests.
// Expect: player 0 chooses two of the three; player 1's one Mountain returns unasked; each land
// is under its owner's control.
#[test]
fn r609_3_fall_of_the_thran_returns_two_lands_or_all_of_fewer() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Fall of the Thran"]).counters("Fall of the Thran", "lore", 1)
        .graveyard(0, &["Forest", "Forest", "Forest"]).graveyard(1, &["Mountain"]).build();
    t.to_no_combat(1, Part::End);
    // on to player 0's precombat main phase, its chapter on the stack
    for _ in 0..50 {
        if t.g.active == 0 && t.g.part == Part::PrecombatMain && !t.g.stack.is_empty() { break; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    let (more, offers) = drive(&mut t, &[]);
    cite!(["101.4"]; assert!(more.is_empty()));
    cite!(["609.3"]; assert_eq!(offers, [(0, vec!["Forest".to_string(), "Forest".into(), "Forest".into()])]));
    t.expect().rules(["609.3"]).zone(0, Zone::Battlefield, &["Fall of the Thran", "Forest", "Forest"]).zone(0, Zone::Graveyard, &["Forest"])
        .zone(1, Zone::Battlefield, &["Mountain"]).check();
    for o in t.g.battlefield.clone() { cite!(["110.2"]; assert_eq!(t.g.controller(o), t.g.obj(o).owner)); }
}
