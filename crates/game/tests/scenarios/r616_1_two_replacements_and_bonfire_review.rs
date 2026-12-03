//! Review of the Bonfire family (878bc4d), Alhammarret's Archive and Aven Mindcensor (f332791)
//! and Academy Manufactor (1e176b6) past their checks, with real cards: two draw replacements
//! and two token replacements together (rulings: cumulative, the same whichever order), a
//! search of fewer than four cards, Bonfire's damage to the player prevented while the
//! creatures' is not (ruling), its planeswalker gone before it resolves (608.2b), a hexproof
//! player refused, and Chandra's Fury at a planeswalker. Every card is read from its Oracle
//! text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Alhammarret's Archive", "Teferi's Ageless Insight", "Bard, King of Dale", "Academy Manufactor", "Aven Mindcensor", "Bonfire of the Damned",
        "Chandra's Fury", "Divination", "Healing Salve", "Strike It Rich", "Demonic Tutor", "Lightning Bolt", "Leyline of Sanctity", "Jace Beleren", "Grizzly Bears",
        "Hill Giant", "Llanowar Elves"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Resolves the stack, answering each order of replacements with the `pick`-th offered (or the
/// last); returns how many times the order was asked.
fn resolve_ordering(t: &mut T, pick: usize) -> usize {
    let mut asked = 0;
    for _ in 0..40 {
        match t.settle() {
            Boundary::Question(p, Asked::Replacement { among, .. }) => {
                asked += 1;
                let chosen = among[pick.min(among.len() - 1)].clone();
                t.answer(p, Answer::Replacement(chosen)).unwrap();
            }
            Boundary::Question(p, Asked::Value { options, .. }) => { t.answer(p, Answer::Value(options[0].clone())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Priority(_) => break,
            other => panic!("{other:?}"),
        }
    }
    asked
}
fn count(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with(name) && t.g.controller(**o) == p).count() }

// Rules: 614.1a, 616.1
// Given: player 0 controls Alhammarret's Archive and Teferi's Ageless Insight ("If you would draw
// a card except the first one you draw in each of your draw steps, draw two cards instead.") and
// holds Divination and Healing Salve.
// When: player 0 casts Divination in their main phase, then Healing Salve to gain 3.
// Expect: cumulative (rulings): each of the two draws becomes four: eight cards. The Archive
// doubles the 3 life: 26.
#[test]
fn r616_1_two_draw_replacements_are_cumulative() {
    for pick in [0, 1] {
        let mut t = Board::new(2).fill(20).at(Part::PrecombatMain).battlefield(0, &["Alhammarret's Archive", "Teferi's Ageless Insight"]).hand(0, &["Divination", "Healing Salve"]).build();
        t.mana(0, "{2}{U}").cast(0, "Divination", vec![], mana_pool("CCU")).unwrap();
        resolve_ordering(&mut t, pick);
        cite!(["614.1a", "616.1"]; case: pick; assert_eq!(t.g.players[0].hand.len(), 1 + 8));
        let salve = t.find_in(0, Zone::Hand, "Healing Salve");
        t.mana(0, "{W}");
        t.g.act(0, Move::Modes(vec![0], Box::new(paid("W", Move::Cast { card: salve, targets: vec![vec![Target::Player(0)]] })))).unwrap();
        resolve_ordering(&mut t, pick);
        cite!(["614.1a"]; case: pick; assert_eq!(t.g.players[0].life, 26));
    }
}

// Rules: 614.1a, 616.1
// Given: player 0 controls Bard, King of Dale ("twice that many of those tokens") and Academy
// Manufactor, and holds Strike It Rich.
// When: player 0 creates a Treasure, applying either replacement first.
// Expect: two Clues, two Foods and two Treasures either way (Bard's ruling).
#[test]
fn r616_1_manufactor_and_a_doubler_make_two_of_each_in_either_order() {
    for pick in [0, 1] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Bard, King of Dale", "Academy Manufactor"]).hand(0, &["Strike It Rich"]).build();
        t.mana(0, "{R}").cast(0, "Strike It Rich", vec![], mana_pool("R")).unwrap();
        resolve_ordering(&mut t, pick);
        cite!(["616.1", "614.1a"]; case: pick; assert_eq!((count(&t, 0, "Clue"), count(&t, 0, "Food"), count(&t, 0, "Treasure")), (2, 2, 2)));
    }
}

// Rules: 701.23, 614.1a
// Given: player 1 controls Aven Mindcensor; player 0's library is two cards, Island and Grizzly
// Bears, and player 0 holds Demonic Tutor.
// When: player 0 casts Demonic Tutor.
// Expect: the top four of a two-card library is all of it: both can be found.
#[test]
fn r701_23_the_top_four_of_a_shorter_library_is_all_of_it() {
    let mut t = Board::new(2).at(Part::PrecombatMain).library(0, &["Island", "Grizzly Bears"]).battlefield(1, &["Aven Mindcensor"]).hand(0, &["Demonic Tutor"]).build();
    let bears = t.find_in(0, Zone::Library, "Grizzly Bears");
    t.mana(0, "{1}{B}").cast(0, "Demonic Tutor", vec![], mana_pool("CB")).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::Search { cards, among, .. }) => {
            cite!(["701.23"]; assert_eq!((cards.len(), among.contains(&bears)), (2, true)));
        }
        other => panic!("{other:?}"),
    }
    t.answer(0, Answer::Objects(vec![bears])).unwrap().resolve();
    t.expect().rules(["701.23"]).contains(0, Zone::Hand, "Grizzly Bears").check();
}

fn bonfire_board() -> T {
    Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Llanowar Elves"]).battlefield(1, &["Grizzly Bears", "Hill Giant", "Jace Beleren"])
        .counters("Jace Beleren", "loyalty", 3).hand(0, &["Bonfire of the Damned", "Lightning Bolt", "Chandra's Fury"]).hand(1, &["Healing Salve"]).build()
}
/// Player 0 casts Bonfire of the Damned with X = 3 at `target`.
fn bonfire(t: &mut T, target: Target) -> Result<(), String> {
    let card = t.find_in(0, Zone::Hand, "Bonfire of the Damned");
    t.mana(0, "{6}{R}");
    t.g.act(0, paid("CCCCCCR", Move::WithX(3, Box::new(Move::Cast { card, targets: vec![vec![target]] })))).map(|_| ())
}
fn damage(t: &T, name: &str) -> Option<i32> { t.g.battlefield.iter().map(|o| t.g.obj(*o)).find(|o| o.chars.name == name).map(|o| o.damage) }

// Rules: 615.1, 120.3
// Given: player 1 controls Grizzly Bears, Hill Giant and Jace Beleren, and holds Healing Salve.
// When: player 0 casts Bonfire of the Damned with X = 3 at player 1; in response player 1
// prevents the next 3 damage to themselves.
// Expect: the player's damage is prevented, not the creatures' (ruling): player 1 at 20, the
// Bears and the Giant die; player 0's Elves are untouched.
#[test]
fn r615_1_preventing_bonfires_damage_to_the_player_spares_no_creature() {
    let mut t = bonfire_board();
    bonfire(&mut t, Target::Player(1)).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    let salve = t.find_in(1, Zone::Hand, "Healing Salve");
    t.mana(1, "{W}");
    t.g.act(1, Move::Modes(vec![1], Box::new(paid("W", Move::Cast { card: salve, targets: vec![vec![Target::Player(1)]] })))).unwrap();
    resolve_ordering(&mut t, 0);
    cite!(["615.1"]; assert_eq!(t.g.players[1].life, 20));
    cite!(["120.3"]; assert_eq!((damage(&t, "Grizzly Bears"), damage(&t, "Hill Giant"), damage(&t, "Llanowar Elves")), (None, None, Some(0))));
}

// Rules: 608.2b, 115.4
// Given: the same board.
// When: player 0 casts Bonfire of the Damned at Jace Beleren, then Lightning Bolt at Jace.
// Expect: Jace is gone as Bonfire resolves: its one target is illegal and nothing happens (ruling):
// the Bears and the Giant are undamaged.
#[test]
fn r608_2b_bonfire_at_a_planeswalker_gone_does_nothing() {
    let mut t = bonfire_board();
    let jace = t.find_in_battlefield("Jace Beleren");
    bonfire(&mut t, Target::Object(jace)).unwrap();
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![Tgt::Object(jace)], mana_pool("R")).unwrap();
    resolve_ordering(&mut t, 0);
    cite!(["608.2b"]; assert_eq!((damage(&t, "Jace Beleren"), damage(&t, "Grizzly Bears"), damage(&t, "Hill Giant")), (None, Some(0), Some(0))));
    t.expect().rules(["608.2b"]).life(1, 20).contains(0, Zone::Graveyard, "Bonfire of the Damned").check();
}

// Rules: 115.1, 702.11
// Given: player 1 controls Leyline of Sanctity ("You have hexproof.").
// When: player 0 casts Bonfire of the Damned at player 1.
// Expect: refused: player 1 can't be the target.
#[test]
fn r702_11_bonfire_cant_target_a_hexproof_player() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Leyline of Sanctity"]).hand(0, &["Bonfire of the Damned"]).build();
    cite!(["702.11", "115.1"]; refused("an illegal target, that player: that player has hexproof"): bonfire(&mut t, Target::Player(1)));
}

// Rules: 115.4, 120.3
// Given: the same board.
// When: player 0 casts Chandra's Fury ("4 damage to target player or planeswalker and 1 damage to
// each creature that player or that planeswalker's controller controls") at Jace.
// Expect: Jace loses 4 loyalty and dies; player 1's Bears and Giant are each dealt 1; player 1's
// life and player 0's Elves are untouched.
#[test]
fn r115_4_chandras_fury_at_a_planeswalker() {
    let mut t = bonfire_board();
    let jace = t.find_in_battlefield("Jace Beleren");
    t.mana(0, "{4}{R}").cast(0, "Chandra's Fury", vec![Tgt::Object(jace)], mana_pool("CCCCR")).unwrap();
    resolve_ordering(&mut t, 0);
    cite!(["115.4", "120.3"]; assert_eq!((damage(&t, "Jace Beleren"), damage(&t, "Grizzly Bears"), damage(&t, "Hill Giant"), damage(&t, "Llanowar Elves")), (None, Some(1), Some(1), Some(0))));
    t.expect().rules(["120.3"]).life(1, 20).check();
}
