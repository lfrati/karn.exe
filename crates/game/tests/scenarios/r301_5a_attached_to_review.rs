//! "Attached to" what a description says (3e47c38), with cards no test named, on their
//! rulings and text:
//! - Turn to Slag destroys the Equipment attached to its target, not other Equipment; if the
//!   target is gone as it resolves, it doesn't resolve and no Equipment is destroyed (its
//!   ruling).
//! - Light of Judgment destroys up to one Equipment attached to its target, chosen as it
//!   resolves (its ruling).
//! - Hubris returns the creature and every Aura attached to it to their owners' hands; an
//!   Equipment stays. Word of Undoing returns only the white Auras its caster owns.
//! - Curse of Thirst counts the Curses attached to the enchanted player; Witchbane Orb destroys
//!   the Curses attached to its controller, not to another player.
//! - Armament Master counts the Equipment attached to it; Kemba, Kha Regent counts its own as
//!   its trigger resolves, as it last existed if it has left (its ruling); Valduk counts an
//!   opponent's Aura too (its ruling); Wyleth, Soul of Steel draws for each Aura and Equipment.
//! - Soul Nova exiles an attacking creature and its Equipment; Eaten by Spiders destroys a
//!   creature with flying and its Equipment.
//!
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Turn to Slag", "Light of Judgment", "Hubris", "Word of Undoing", "Curse of Thirst", "Witchbane Orb", "Armament Master",
        "Kemba, Kha Regent", "Valduk, Keeper of the Flame", "Wyleth, Soul of Steel", "Soul Nova", "Eaten by Spiders", "Grizzly Bears",
        "Hill Giant", "Serra Angel", "Kor Skyfisher", "Bonesplitter", "Pacifism", "Holy Strength", "Unholy Strength", "Unsummon"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until priority with an empty stack: a "may" is yes, the first of what is offered is
/// chosen, triggered abilities are put on the stack in the order offered, and cards put into a
/// graveyard together keep their order.
fn resolve(t: &mut T) {
    for _ in 0..60 {
        match t.settle() {
            Boundary::Priority(_) => return,
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            other => panic!("unexpected boundary {other:?}"),
        }
    }
    panic!("never settled");
}

/// Play on, with no attacks or blocks, until player `p` has priority in `part` of a later turn
/// with a triggered ability on the stack (`trigger`) or with the stack empty.
fn play_to(t: &mut T, p: usize, part: Part, trigger: bool) {
    let turn = t.g.turn;
    for _ in 0..600 {
        match t.g.asked() {
            Some((q, Asked::Priority)) if q == p && t.g.active == p && t.g.turn > turn && t.g.part == part && t.g.stack.is_empty() != trigger => return,
            Some((q, Asked::Attackers(_))) => { t.g.act(q, Move::Attack(vec![])).unwrap(); }
            Some((q, Asked::Blockers { .. })) => { t.g.act(q, Move::Block(vec![])).unwrap(); }
            Some((q, Asked::Order(abilities))) => { t.g.act(q, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Some((q, Asked::Priority)) => { t.g.act(q, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    panic!("never reached player {p}'s {part:?}");
}

fn names(t: &T, zone: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = zone.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    v.sort();
    v
}

fn tokens(t: &T, p: usize) -> Vec<ObjId> {
    t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).card.is_none() && t.g.controller(*o) == p).collect()
}

// Rules: 301.5a, 701.8a
// Given: player 1's Grizzly Bears wears a Bonesplitter; another Bonesplitter is unattached.
// When: player 0 casts Turn to Slag ("Turn to Slag deals 5 damage to target creature. Destroy
// all Equipment attached to that creature.") at the Bears.
// Expect: the Bears and its Bonesplitter are put into the graveyard; the other stays.
#[test]
fn r301_5a_turn_to_slag_destroys_the_equipment_attached_to_its_target() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Turn to Slag"]).battlefield(1, &["Grizzly Bears"])
        .named(1, Zone::Battlefield, "worn", "Bonesplitter").named(1, Zone::Battlefield, "loose", "Bonesplitter").build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    let (worn, loose) = (t.id("worn"), t.id("loose"));
    t.g.attach(worn, Target::Object(bears));
    t.mana(0, "{3}{R}{R}").cast(0, "Turn to Slag", vec![Tgt::Object(bears)], mana_pool("{3}{R}{R}")).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "701.8a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Bonesplitter", "Grizzly Bears"]));
    cite!(["301.5a"]; assert!(t.g.battlefield.contains(&loose)));
}

// Rules: 608.2b
// Given: as above.
// When: player 0 casts Turn to Slag at the Bears, and player 1 returns the Bears to their hand
// with Unsummon in response.
// Expect: Turn to Slag doesn't resolve: the Bonesplitter, now unattached, stays (its ruling).
#[test]
fn r608_2b_turn_to_slag_without_its_target_destroys_no_equipment() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Turn to Slag"]).hand(1, &["Unsummon"]).battlefield(1, &["Grizzly Bears", "Bonesplitter"]).build();
    let (bears, splitter) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Bonesplitter"));
    t.g.attach(splitter, Target::Object(bears));
    t.mana(0, "{3}{R}{R}").cast(0, "Turn to Slag", vec![Tgt::Object(bears)], mana_pool("{3}{R}{R}")).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{U}").cast(1, "Unsummon", vec![Tgt::Object(bears)], mana_pool("{U}")).unwrap();
    resolve(&mut t);
    cite!(["608.2b"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Turn to Slag"]));
    cite!(["608.2b"]; assert!(t.g.battlefield.contains(&splitter)));
    cite!(["608.2b"]; assert_eq!(names(&t, &t.g.players[1].hand), ["Grizzly Bears"]));
}

// Rules: 301.5a, 608.2c
// Given: player 1's Hill Giant wears two Bonesplitters.
// When: player 0 casts Light of Judgment ("Light of Judgment deals 6 damage to target creature.
// Destroy up to one Equipment attached to that creature.") at it.
// Expect: as it resolves, player 0 chooses one of the two; that one and the Giant are put into
// the graveyard, the other stays.
#[test]
fn r608_2c_light_of_judgment_chooses_one_equipment_as_it_resolves() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Light of Judgment"]).battlefield(1, &["Hill Giant"])
        .named(1, Zone::Battlefield, "first", "Bonesplitter").named(1, Zone::Battlefield, "second", "Bonesplitter").build();
    let giant = t.find_in_battlefield("Hill Giant");
    let (first, second) = (t.id("first"), t.id("second"));
    t.g.attach(first, Target::Object(giant));
    t.g.attach(second, Target::Object(giant));
    t.mana(0, "{4}{R}").cast(0, "Light of Judgment", vec![Tgt::Object(giant)], mana_pool("{4}{R}")).unwrap();
    let chosen = match t.settle() {
        Boundary::Question(0, Asked::Select { among, .. } | Asked::Objects { among, .. } | Asked::OptionalObjects { among, .. }) => {
            let mut among = among.clone();
            among.sort();
            cite!(["301.5a", "608.2c"]; assert_eq!(among, { let mut both = vec![first, second]; both.sort(); both }));
            second
        }
        other => panic!("expected the Equipment to destroy, got {other:?}"),
    };
    t.answer(0, Answer::Objects(vec![chosen])).unwrap();
    resolve(&mut t);
    cite!(["608.2c"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Bonesplitter", "Hill Giant"]));
    cite!(["608.2c"]; assert!(t.g.battlefield.contains(&first) && !t.g.battlefield.contains(&second)));
}

// Rules: 301.5a, 303.4b, 400.7
// Given: player 1's Grizzly Bears is enchanted by player 0's Pacifism and player 1's Holy
// Strength, and wears player 1's Bonesplitter.
// When: player 0 casts Hubris ("Return target creature and all Auras attached to it to their
// owners' hands.") at the Bears.
// Expect: the Bears and Holy Strength go to player 1's hand, Pacifism to player 0's; the
// Bonesplitter stays on the battlefield.
#[test]
fn r303_4b_hubris_returns_the_auras_to_their_owners_hands() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Hubris"]).battlefield(0, &["Pacifism"])
        .battlefield(1, &["Grizzly Bears", "Holy Strength", "Bonesplitter"]).build();
    let [bears, pacifism, holy, splitter] = ["Grizzly Bears", "Pacifism", "Holy Strength", "Bonesplitter"].map(|n| t.find_in_battlefield(n));
    for o in [pacifism, holy, splitter] { t.g.attach(o, Target::Object(bears)); }
    t.mana(0, "{1}{U}").cast(0, "Hubris", vec![Tgt::Object(bears)], mana_pool("{1}{U}")).unwrap();
    resolve(&mut t);
    cite!(["303.4b", "400.7"]; assert_eq!(names(&t, &t.g.players[0].hand), ["Pacifism"]));
    cite!(["303.4b", "400.7"]; assert_eq!(names(&t, &t.g.players[1].hand), ["Grizzly Bears", "Holy Strength"]));
    cite!(["301.5a"]; assert!(t.g.battlefield.contains(&splitter)));
}

// Rules: 303.4b, 704.5m
// Given: player 1's Grizzly Bears is enchanted by player 0's Pacifism (white) and Unholy
// Strength (black), and by player 1's Holy Strength (white).
// When: player 0 casts Word of Undoing ("Return target creature and all white Auras you own
// attached to it to their owners' hands.") at the Bears.
// Expect: the Bears goes to player 1's hand and Pacifism to player 0's; Unholy Strength and
// Holy Strength, attached to nothing, are put into their owners' graveyards.
#[test]
fn r303_4b_word_of_undoing_returns_only_white_auras_you_own() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Word of Undoing"]).battlefield(0, &["Pacifism", "Unholy Strength"])
        .battlefield(1, &["Grizzly Bears", "Holy Strength"]).build();
    let [bears, pacifism, unholy, holy] = ["Grizzly Bears", "Pacifism", "Unholy Strength", "Holy Strength"].map(|n| t.find_in_battlefield(n));
    for o in [pacifism, unholy, holy] { t.g.attach(o, Target::Object(bears)); }
    t.mana(0, "{U}").cast(0, "Word of Undoing", vec![Tgt::Object(bears)], mana_pool("{U}")).unwrap();
    resolve(&mut t);
    cite!(["303.4b"]; assert_eq!(names(&t, &t.g.players[0].hand), ["Pacifism"]));
    cite!(["303.4b"]; assert_eq!(names(&t, &t.g.players[1].hand), ["Grizzly Bears"]));
    cite!(["704.5m"]; assert_eq!(names(&t, &t.g.players[0].graveyard), ["Unholy Strength", "Word of Undoing"]));
    cite!(["704.5m"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Holy Strength"]));
}

// Rules: 303.4b, 503.1a
// Given: two of player 0's Curse of Thirst ("Enchant player / At the beginning of enchanted
// player's upkeep, this Aura deals damage to that player equal to the number of Curses
// attached to them.") enchant player 1.
// When: player 1's upkeep begins.
// Expect: each deals 2: player 1 is at 16.
#[test]
fn r303_4b_curse_of_thirst_counts_the_curses_attached_to_that_player() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Curse of Thirst", "Curse of Thirst"]).build();
    let curses: Vec<ObjId> = t.g.battlefield.clone();
    for c in curses { t.g.attach(c, Target::Player(1)); }
    play_to(&mut t, 1, Part::Draw, false);
    cite!(["303.4b", "503.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (20, 16)));
}

// Rules: 303.4b, 701.8a
// Given: player 1's Curse of Thirst enchants player 0; player 0's Curse of Thirst enchants
// player 1.
// When: player 0 casts Witchbane Orb ("When this artifact enters, destroy all Curses attached
// to you.").
// Expect: the Curse on player 0 is destroyed; the one on player 1 stays.
#[test]
fn r303_4b_witchbane_orb_destroys_the_curses_attached_to_you() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Witchbane Orb"]).named(1, Zone::Battlefield, "on me", "Curse of Thirst")
        .named(0, Zone::Battlefield, "on them", "Curse of Thirst").build();
    let (on_me, on_them) = (t.id("on me"), t.id("on them"));
    t.g.attach(on_me, Target::Player(0));
    t.g.attach(on_them, Target::Player(1));
    t.mana(0, "{4}").cast(0, "Witchbane Orb", vec![], mana_pool("{4}")).unwrap();
    resolve(&mut t);
    cite!(["303.4b", "701.8a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Curse of Thirst"]));
    cite!(["303.4b"]; assert!(t.g.battlefield.contains(&on_them)));
}

// Rules: 301.5a, 613.4c
// Given: player 0's Armament Master ("Other Kor creatures you control get +2/+2 for each
// Equipment attached to this creature.") wears two Bonesplitters; player 0 also controls Kor
// Skyfisher (2/3), a Grizzly Bears and an unattached Bonesplitter.
// Expect: the Skyfisher is 6/7; the Bears (no Kor) is 2/2; the Master itself is 6/2.
#[test]
fn r613_4c_armament_master_counts_the_equipment_attached_to_it() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Armament Master", "Kor Skyfisher", "Grizzly Bears"])
        .named(0, Zone::Battlefield, "a", "Bonesplitter").named(0, Zone::Battlefield, "b", "Bonesplitter").named(0, Zone::Battlefield, "c", "Bonesplitter").build();
    let [master, fisher, bears] = ["Armament Master", "Kor Skyfisher", "Grizzly Bears"].map(|n| t.find_in_battlefield(n));
    for label in ["a", "b"] { let e = t.id(label); t.g.attach(e, Target::Object(master)); }
    let pt = |o: ObjId| t.g.power(o).zip(t.g.toughness(o));
    cite!(["301.5a", "613.4c"]; assert_eq!([fisher, bears, master].map(pt), [Some((6, 7)), Some((2, 2)), Some((6, 2))]));
}

// Rules: 603.10, 608.2h, 111.2
// Given: player 0's Kemba, Kha Regent ("At the beginning of your upkeep, create a 2/2 white Cat
// creature token for each Equipment attached to Kemba.") wears two Bonesplitters.
// When: its trigger is on the stack at player 0's upkeep, and player 0 returns Kemba to their
// hand with Unsummon.
// Expect: two Cats: the Equipment attached to Kemba as it last existed are counted (its
// ruling).
#[test]
fn r608_2h_kemba_counts_its_equipment_as_it_last_existed() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).hand(0, &["Unsummon"]).battlefield(0, &["Kemba, Kha Regent"])
        .named(0, Zone::Battlefield, "a", "Bonesplitter").named(0, Zone::Battlefield, "b", "Bonesplitter").build();
    let kemba = t.find_in_battlefield("Kemba, Kha Regent");
    for label in ["a", "b"] { let e = t.id(label); t.g.attach(e, Target::Object(kemba)); }
    play_to(&mut t, 0, Part::Upkeep, true);
    t.mana(0, "{U}").cast(0, "Unsummon", vec![Tgt::Object(kemba)], mana_pool("{U}")).unwrap();
    resolve(&mut t);
    cite!(["608.2h"]; assert!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Kemba, Kha Regent")));
    let cats = tokens(&t, 0);
    cite!(["608.2h", "111.2"]; assert_eq!(cats.len(), 2));
    cite!(["111.2"]; assert!(cats.iter().all(|o| t.g.obj(*o).chars.name == "Cat Token")));
}

// Rules: 301.5a, 303.4b, 603.2
// Given: player 0's Valduk, Keeper of the Flame ("At the beginning of combat on your turn, for
// each Aura and Equipment attached to Valduk, create a 3/1 red Elemental creature token with
// trample and haste. Exile those tokens at the beginning of the next end step.") wears a
// Bonesplitter and is enchanted by player 1's Pacifism.
// When: combat begins on player 0's turn, then the turn goes on to its end step.
// Expect: two Elementals, the opponent's Aura counted too (its ruling); they are exiled at the
// end step.
#[test]
fn r603_2_valduk_counts_an_opponents_aura() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Valduk, Keeper of the Flame", "Bonesplitter"])
        .battlefield(1, &["Pacifism"]).build();
    let [valduk, splitter, pacifism] = ["Valduk, Keeper of the Flame", "Bonesplitter", "Pacifism"].map(|n| t.find_in_battlefield(n));
    t.g.attach(splitter, Target::Object(valduk));
    t.g.attach(pacifism, Target::Object(valduk));
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    resolve(&mut t);
    let made = tokens(&t, 0);
    cite!(["301.5a", "303.4b", "603.2"]; assert_eq!(made.len(), 2));
    cite!(["111.2"]; assert!(made.iter().all(|o| t.g.power(*o).zip(t.g.toughness(*o)) == Some((3, 1)))));
    play_to(&mut t, 1, Part::Upkeep, false);
    cite!(["603.2"]; assert!(tokens(&t, 0).is_empty()));
}

// Rules: 301.5a, 303.4b, 508.1m
// Given: player 0's Wyleth, Soul of Steel ("Whenever Wyleth attacks, draw a card for each Aura
// and Equipment attached to it.") wears a Bonesplitter and is enchanted by Holy Strength.
// When: Wyleth attacks.
// Expect: player 0 draws two cards.
#[test]
fn r508_1m_wyleth_draws_for_each_aura_and_equipment() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Wyleth, Soul of Steel", "Bonesplitter", "Holy Strength"]).build();
    let [wyleth, splitter, holy] = ["Wyleth, Soul of Steel", "Bonesplitter", "Holy Strength"].map(|n| t.find_in_battlefield(n));
    t.g.attach(splitter, Target::Object(wyleth));
    t.g.attach(holy, Target::Object(wyleth));
    let hand = t.g.players[0].hand.len();
    for _ in 0..10 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.g.act(0, Move::Attack(vec![(wyleth, Target::Player(1))])).unwrap();
    resolve(&mut t);
    cite!(["508.1m", "301.5a", "303.4b"]; assert_eq!(t.g.players[0].hand.len(), hand + 2));
}

// Rules: 301.5a, 406.2
// Given: player 1's Grizzly Bears, wearing a Bonesplitter, attacks player 0, who holds Soul Nova
// ("Exile target attacking creature and all Equipment attached to it.").
// Expect: the Bears and its Bonesplitter are exiled.
#[test]
fn r301_5a_soul_nova_exiles_an_attacker_and_its_equipment() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).hand(0, &["Soul Nova"]).battlefield(1, &["Grizzly Bears", "Bonesplitter"]).build();
    let (bears, splitter) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Bonesplitter"));
    t.g.attach(splitter, Target::Object(bears));
    for _ in 0..10 {
        match t.g.asked() {
            Some((1, Asked::Attackers(_))) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.g.act(1, Move::Attack(vec![(bears, Target::Player(0))])).unwrap();
    for _ in 0..10 {
        match t.g.asked() {
            Some((0, Asked::Priority)) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.mana(0, "{3}{W}{W}").cast(0, "Soul Nova", vec![Tgt::Object(bears)], mana_pool("{3}{W}{W}")).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "406.2"]; assert_eq!(names(&t, &t.g.exile), ["Bonesplitter", "Grizzly Bears"]));
}

// Rules: 115.1, 301.5a, 701.8a
// Given: player 1's Serra Angel wears a Bonesplitter; player 1 also controls Grizzly Bears.
// When: player 0 casts Eaten by Spiders ("Destroy target creature with flying and all
// Equipment attached to that creature.").
// Expect: the Bears can't be its target; with the Angel, both the Angel and the Bonesplitter
// are destroyed.
#[test]
fn r301_5a_eaten_by_spiders_destroys_a_flier_and_its_equipment() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Eaten by Spiders"]).battlefield(1, &["Serra Angel", "Grizzly Bears", "Bonesplitter"]).build();
    let [angel, bears, splitter] = ["Serra Angel", "Grizzly Bears", "Bonesplitter"].map(|n| t.find_in_battlefield(n));
    t.g.attach(splitter, Target::Object(angel));
    cite!(["115.1"]; refused("an illegal target, Grizzly Bears: it doesn't have flying (115.1)"):
        t.mana(0, "{2}{G}").cast(0, "Eaten by Spiders", vec![Tgt::Object(bears)], mana_pool("{2}{G}")));
    t.mana(0, "{2}{G}").cast(0, "Eaten by Spiders", vec![Tgt::Object(angel)], mana_pool("{2}{G}")).unwrap();
    resolve(&mut t);
    cite!(["301.5a", "701.8a"]; assert_eq!(names(&t, &t.g.players[1].graveyard), ["Bonesplitter", "Serra Angel"]));
}
