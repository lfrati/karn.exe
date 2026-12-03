//! Review of "Cast any number of …" (ae54638) past the r608_2g_cast_any_number check, on the
//! side that must not change: Chandra Ablaze's offer leaves out a red creature card, takes a red
//! sorcery during resolution, and casts an X spell for free only with X = 0 (107.3b); Izzet
//! Chemister casts only the cards exiled with it, not those another Chemister exiled (607.2a);
//! The Great Synthesis offers the spells of its controller's hand, not a land, and is exiled and
//! returned front face up after the casts. Every card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra Ablaze", "Izzet Chemister", "Jin-Gitaxias // The Great Synthesis", "Lava Axe", "Blaze", "Raging Goblin",
        "Lightning Bolt", "Shock", "Grizzly Bears", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn offered(t: &mut T, p: usize) -> Vec<ObjId> {
    match t.g.asked() { Some((who, Asked::Cast { cards })) if who == p => cards, other => panic!("not an offer to cast: {other:?}") }
}
fn names(t: &T, cards: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = cards.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}

// Rules: 107.3b, 608.2g, 601.3e
// Given: player 0 controls Chandra Ablaze with 7 loyalty ("−7: Cast any number of red instant
// and/or sorcery cards from your graveyard without paying their mana costs.") and has Lava Axe,
// Blaze ({X}{R}: "Blaze deals X damage to any target."), Raging Goblin and Lightning Bolt in the
// graveyard.
// When: player 0 activates the −7; casts Blaze with X = 2, then with X = 0, at player 1; casts
// Lava Axe at player 1; then declines.
// Expect: the offer is Blaze, Lava Axe and Bolt, not the Goblin; Blaze with X = 2 is refused
// and with X = 0 is cast; Lava Axe, a sorcery, is cast during resolution; player 1 is at 15,
// the Bolt and the Goblin stay in the graveyard, and Chandra, at 0 loyalty, joins them.
#[test]
fn r107_3b_chandra_ablaze_casts_x_spells_with_x_zero_and_no_creature() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Chandra Ablaze"]).counters("Chandra Ablaze", "loyalty", 7)
        .graveyard(0, &["Lava Axe", "Blaze", "Raging Goblin", "Lightning Bolt"]).build();
    t.activate(0, "Chandra Ablaze", 2, vec![], mana_pool("")).unwrap();
    t.pass_all();
    let cards = offered(&mut t, 0);
    cite!(["601.3e"]; assert_eq!(names(&t, &cards), ["Blaze", "Lava Axe", "Lightning Bolt"]));
    let (blaze, axe) = (t.find_in(0, Zone::Graveyard, "Blaze"), t.find_in(0, Zone::Graveyard, "Lava Axe"));
    let two = t.g.clone().act(0, Move::WithX(2, Box::new(Move::Cast { card: blaze, targets: vec![vec![Target::Player(1)]] }))).map(|_| ());
    cite!(["107.3b"]; refused("X is 0 for a spell cast without paying its mana cost (107.3b)"): two);
    cite!(["107.3b"]; ok: t.g.act(0, Move::WithX(0, Box::new(Move::Cast { card: blaze, targets: vec![vec![Target::Player(1)]] }))));
    let cards = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(names(&t, &cards), ["Lava Axe", "Lightning Bolt"]));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: axe, targets: vec![vec![Target::Player(1)]] }));
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    t.resolve();
    t.expect().rules(["107.3b", "608.2g"]).life(1, 15).zone(0, Zone::Graveyard, &["Blaze", "Chandra Ablaze", "Lava Axe", "Lightning Bolt", "Raging Goblin"]).check();
}

// Rules: 607.2a, 608.2g
// Given: player 0 controls two Izzet Chemisters ("{R}, {T}: Exile target instant or sorcery card
// from your graveyard." / "{1}{R}, {T}, Sacrifice this creature: Cast any number of cards
// exiled with this creature without paying their mana costs.") and has Lightning Bolt and Shock
// in the graveyard; Lava Axe is in exile from the start.
// When: the first Chemister exiles the Bolt and the second the Shock; on player 0's next turn
// the first is sacrificed.
// Expect: only the Bolt is offered, not the Shock the other exiled nor the Lava Axe; cast at
// player 1, player 1 is at 17 and the Shock stays in exile.
#[test]
fn r607_2a_izzet_chemister_casts_only_what_it_exiled() {
    let mut t = Board::new(2).fill(8).battlefield(0, &["Izzet Chemister", "Izzet Chemister"]).graveyard(0, &["Lightning Bolt", "Shock"])
        .exile(0, &["Lava Axe"]).build();
    let chemisters: Vec<ObjId> = t.g.battlefield.clone();
    for (chemister, name) in chemisters.iter().zip(["Lightning Bolt", "Shock"]) {
        let card = t.find_in(0, Zone::Graveyard, name);
        t.g.players[0].pool = mana_pool("R");
        t.g.act(0, paid("R", Move::Activate { source: *chemister, ability: 1, targets: vec![vec![Target::Object(card)]], paying: vec![] })).unwrap();
        t.resolve();
    }
    cite!(["406.6"]; assert_eq!(names(&t, &t.g.exile), ["Lava Axe", "Lightning Bolt", "Shock"]));
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    t.g.players[0].pool = mana_pool("CR");
    t.g.act(0, paid("CR", Move::Activate { source: chemisters[0], ability: 2, targets: vec![], paying: vec![] })).unwrap();
    t.pass_all();
    let cards = offered(&mut t, 0);
    cite!(["607.2a"]; assert_eq!(names(&t, &cards), ["Lightning Bolt"]));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: cards[0], targets: vec![vec![Target::Player(1)]] }));
    t.resolve();
    t.expect().rules(["607.2a"]).life(1, 17).zone(0, Zone::Exile, &["Lava Axe", "Shock"]).zone(0, Zone::Battlefield, &["Izzet Chemister"]).check();
}

// Rules: 608.2g, 714.2b
// Given: player 0 controls The Great Synthesis (transformed from Jin-Gitaxias) with two lore
// counters ("III — You may cast any number of spells from your hand without paying their mana
// costs. Exile this Saga, then return it to the battlefield (front face up).") and holds Grizzly
// Bears, Lightning Bolt and a Forest.
// When: on player 0's next turn its third chapter triggers; player 0 casts the Bears, then the
// Bolt at player 1.
// Expect: the offer is the Bears and the Bolt, not the Forest nor the Wastes drawn; after the
// Bears, the Bolt alone, and after it nothing; the Bolt resolves first; player 1 is at 17, the
// Bears are on the battlefield with Jin-Gitaxias front face up, and the Forest is still in hand.
#[test]
fn r608_2g_the_great_synthesis_casts_spells_from_hand_but_no_land() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Jin-Gitaxias"]).counters("Jin-Gitaxias", "lore", 2)
        .hand(0, &["Grizzly Bears", "Lightning Bolt", "Forest"]).build();
    let jin = t.find_in_battlefield("Jin-Gitaxias");
    assert!(t.g.transform(jin, None));
    assert_eq!(t.g.obj(jin).chars.name, "The Great Synthesis");
    t.to_no_combat(1, Part::PrecombatMain);
    for _ in 0..2000 {
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ if matches!(t.g.asked(), Some((_, Asked::Priority))) => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
            _ => break,
        }
    }
    // the chapter triggers as the lore counter is added, and its "you may" is the offer itself
    let cards = offered(&mut t, 0);
    cite!(["714.2b", "608.2g"]; assert_eq!(names(&t, &cards), ["Grizzly Bears", "Lightning Bolt"]));
    let (bears, bolt) = (t.find_in(0, Zone::Hand, "Grizzly Bears"), t.find_in(0, Zone::Hand, "Lightning Bolt"));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bears, targets: vec![] }));
    cite!(["608.2g"]; assert_eq!(offered(&mut t, 0), vec![bolt]));
    cite!(["608.2g"]; ok: t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }));
    // no spell is left in hand to offer
    cite!(["608.2g"]; assert!(!matches!(t.g.asked(), Some((_, Asked::Cast { .. })))));
    cite!(["405.2"]; assert_eq!(t.g.stack.len(), 2));
    t.resolve();
    t.expect().rules(["608.2g"]).life(1, 17).zone(0, Zone::Battlefield, &["Grizzly Bears", "Jin-Gitaxias"]).zone(0, Zone::Hand, &["Forest", "Wastes"]).check();
}
