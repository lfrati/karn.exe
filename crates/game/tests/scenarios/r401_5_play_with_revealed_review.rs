//! Review of "Play with … revealed" (8f77c0e) and "can't draw more than one card each turn"
//! (e089400) past their checks, with the cards they run that no test named: Future Sight and
//! Magus of the Future play a land and cast a spell from the top, each next top card revealed,
//! and the top hidden again once the Magus is gone; Garruk's Horde casts only creature spells
//! from the top; Courser of Kruphix plays a land from the top, gains 1 life and casts no spell
//! from there; Seer's Vision shows its controller the opponents' hands and not its own;
//! Leovold, Emissary of Trest limits only opponents and draws when targeted. Every card is read
//! from its Oracle text.
use crate::support::*;
use game::announcement::CastRoute;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Future Sight", "Magus of the Future", "Garruk's Horde", "Courser of Kruphix", "Seer's Vision", "Leovold, Emissary of Trest",
        "Ancestral Recall", "Grizzly Bears", "Lightning Bolt", "Shock", "Forest", "Mountain", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn top(t: &T, p: usize) -> ObjId { t.g.top_cards(p, 1)[0] }

/// Casting `card` with the permission of `source`'s ability `ability`, paying `mana`.
fn from_top(source: ObjId, ability: usize, card: ObjId, targets: Vec<Vec<Target>>, mana: &str) -> Move {
    paid(mana, Move::CastVia(CastRoute::Permission { source, ability }, Box::new(Move::Cast { card, targets })))
}

// Rules: 401.5, 305.1, 601.2
// Given: player 0 controls Future Sight ("Play with the top card of your library revealed. You
// may play lands and cast spells from the top of your library."); their library is Mountain,
// Lightning Bolt, Island, top first.
// When: player 0 plays the Mountain from the top, then casts the Bolt from the top at player 1.
// Expect: player 1 sees each top card in turn; player 1 loses 3; the Island is then on top and
// seen.
#[test]
fn r401_5_future_sight_plays_a_land_and_casts_a_spell_from_the_top() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Future Sight"]).library(0, &["Mountain", "Lightning Bolt", "Island"]).build();
    let (sight, mountain) = (t.find_in_battlefield("Future Sight"), top(&t, 0));
    cite!(["401.5"]; assert!(t.g.sees(1, mountain)));
    cite!(["305.1"]; ok: t.g.act(0, Move::PlayLand(mountain)));
    let _ = t.settle();
    let bolt = top(&t, 0);
    cite!(["401.5"]; assert!(t.g.sees(1, bolt) && t.g.obj(bolt).chars.name == "Lightning Bolt"));
    t.mana(0, "{R}");
    cite!(["601.3"]; refused("no rule or effect lets you cast it from there"): t.g.clone().act(0, paid("R", Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] })));
    cite!(["601.3"]; ok: t.g.act(0, from_top(sight, 1, bolt, vec![vec![Target::Player(1)]], "R")));
    t.resolve();
    cite!(["601.2"]; assert_eq!(t.g.players[1].life, 17));
    let island = top(&t, 0);
    cite!(["401.5"]; assert!(t.g.sees(1, island) && t.g.obj(island).chars.name == "Island"));
}

// Rules: 401.5, 611.3a
// Given: player 0 controls Magus of the Future (same text as Future Sight, on a 2/3); their
// library's top card is Grizzly Bears; player 1 holds Lightning Bolt.
// When: player 0 casts the Bears from the top; player 1 Bolts the Magus.
// Expect: the Bears resolve; the new top card is seen by player 1 until the Magus dies, then
// hidden.
#[test]
fn r611_3a_magus_of_the_future_reveals_only_while_it_is_there() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Magus of the Future"]).library(0, &["Grizzly Bears", "Island", "Forest"])
        .hand(1, &["Lightning Bolt"]).build();
    let (magus, bears) = (t.find_in_battlefield("Magus of the Future"), top(&t, 0));
    t.mana(0, "{1}{G}");
    cite!(["601.3"]; ok: t.g.act(0, from_top(magus, 1, bears, vec![], "CG")));
    t.resolve();
    cite!(["601.3"]; assert_eq!(t.g.controller(t.find_in_battlefield("Grizzly Bears")), 0));
    let island = top(&t, 0);
    cite!(["401.5"]; assert!(t.g.sees(1, island)));
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Lightning Bolt", vec![Tgt::Object(magus)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["611.3a"]; assert!(!t.g.battlefield.contains(&magus)));
    cite!(["401.2"]; assert!(!t.g.sees(1, island)));
}

// Rules: 601.3, 401.5
// Given: player 0 controls Garruk's Horde ("Play with the top card of your library revealed. You
// may cast creature spells from the top of your library."); their library is Lightning Bolt,
// then Grizzly Bears; on another board, Grizzly Bears first.
// When: player 0 tries to cast the Bolt from the top; on the other board, the Bears.
// Expect: the Bolt is refused; the Bears are cast and resolve.
#[test]
fn r601_3_garruks_horde_casts_only_creature_spells_from_the_top() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Garruk's Horde"]).library(0, &["Lightning Bolt", "Grizzly Bears"]).build();
    let (horde, bolt) = (t.find_in_battlefield("Garruk's Horde"), top(&t, 0));
    t.mana(0, "{R}");
    cite!(["601.3"]; refused("that casting permission is unavailable"): t.g.act(0, from_top(horde, 2, bolt, vec![vec![Target::Player(1)]], "R")));
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Garruk's Horde"]).library(0, &["Grizzly Bears", "Lightning Bolt"]).build();
    let (horde, bears) = (t.find_in_battlefield("Garruk's Horde"), top(&t, 0));
    t.mana(0, "{1}{G}");
    cite!(["601.3"]; ok: t.g.act(0, from_top(horde, 2, bears, vec![], "CG")));
    t.resolve();
    cite!(["601.3"]; assert_eq!(t.g.controller(t.find_in_battlefield("Grizzly Bears")), 0));
    cite!(["401.5"]; assert!(t.g.sees(1, top(&t, 0))));
}

// Rules: 305.1, 601.3, 207.2c
// Given: player 0 controls Courser of Kruphix ("Play with the top card of your library revealed.
// You may play lands from the top of your library. Landfall — Whenever a land you control
// enters, you gain 1 life."); their library is Forest, Grizzly Bears.
// When: player 0 plays the Forest from the top; then tries to cast the Bears from the top.
// Expect: player 0 gains 1; the Bears are refused.
#[test]
fn r601_3_courser_of_kruphix_lands_from_the_top_but_no_spells() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Courser of Kruphix"]).library(0, &["Forest", "Grizzly Bears"]).build();
    let (courser, forest) = (t.find_in_battlefield("Courser of Kruphix"), top(&t, 0));
    cite!(["305.1"]; ok: t.g.act(0, Move::PlayLand(forest)));
    t.resolve();
    cite!(["207.2c"]; assert_eq!(t.g.players[0].life, 21));
    let bears = top(&t, 0);
    t.mana(0, "{1}{G}");
    cite!(["601.3"]; refused("no rule or effect lets you cast it from there"): t.g.clone().act(0, paid("CG", Move::Cast { card: bears, targets: vec![] })));
    cite!(["601.3"]; refused("that casting permission is unavailable"): t.g.act(0, from_top(courser, 1, bears, vec![], "CG")));
}

// Rules: 701.18c, 402.3, 701.9b
// Given: player 0 controls Seer's Vision ("Your opponents play with their hands revealed.
// Sacrifice this enchantment: Look at target player's hand and choose a card from it. That
// player discards that card. Activate only as a sorcery."); player 0 holds Forest, player 1
// Island and Shock.
// When: player 0 sacrifices it targeting player 1 and chooses Shock.
// Expect: player 0 sees player 1's hand, player 1 not player 0's; Shock is discarded, the Island
// kept.
#[test]
fn r701_9b_seers_vision_reveals_and_then_chooses_a_discard() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Seer's Vision"]).hand(0, &["Forest"]).hand(1, &["Island", "Shock"]).build();
    let (vision, forest, shock) = (t.find_in_battlefield("Seer's Vision"), t.find_in(0, Zone::Hand, "Forest"), t.find_in(1, Zone::Hand, "Shock"));
    cite!(["701.18c"]; assert!(t.g.sees(0, shock)));
    cite!(["402.3"]; assert!(!t.g.sees(1, forest)));
    cite!(["602.2"]; ok: t.g.act(0, Move::Activate { source: vision, ability: 1, targets: vec![vec![Target::Player(1)]], paying: vec![] }));
    match t.settle() {
        Boundary::Question(0, Asked::Objects { .. }) => { t.answer(0, Answer::Objects(vec![shock])).unwrap(); }
        other => panic!("{other:?}"),
    }
    t.resolve();
    t.expect().rules(["701.9b"]).zone(1, Zone::Graveyard, &["Shock"]).zone(1, Zone::Hand, &["Island"]).zone(0, Zone::Graveyard, &["Seer's Vision"]).check();
}

// Rules: 101.2, 603.2
// Given: player 0 controls Leovold, Emissary of Trest ("Each opponent can't draw more than one
// card each turn. Whenever you or a permanent you control becomes the target of a spell or
// ability an opponent controls, you may draw a card.") and holds Ancestral Recall; player 1
// holds Shock.
// When: player 0 casts Recall at themselves; player 1 draws twice; player 1 Shocks Leovold and
// player 0 draws.
// Expect: player 0 draws three, then a fourth; player 1 only one.
#[test]
fn r101_2_leovold_limits_opponents_and_draws_when_targeted() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Leovold, Emissary of Trest"]).hand(0, &["Ancestral Recall"])
        .hand(1, &["Shock"]).build();
    let leovold = t.find_in_battlefield("Leovold, Emissary of Trest");
    let (mine, theirs) = (t.g.players[0].library.len(), t.g.players[1].library.len());
    t.mana(0, "{U}").cast(0, "Ancestral Recall", vec![Tgt::Player(0)], mana_pool("U")).unwrap();
    t.resolve();
    cite!(["101.2"]; assert_eq!(mine - t.g.players[0].library.len(), 3));
    t.g.draw(1, 1);
    t.g.draw(1, 1);
    cite!(["101.2"]; assert_eq!(theirs - t.g.players[1].library.len(), 1));
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{R}").cast(1, "Shock", vec![Tgt::Object(leovold)], mana_pool("R")).unwrap();
    loop {
        match t.settle() {
            Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => break,
        }
    }
    cite!(["603.2"]; assert_eq!(mine - t.g.players[0].library.len(), 4));
}
