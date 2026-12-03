//! Review of batch 49's "damage that would reduce your life total to less than 1 reduces it to 1
//! instead" (ac17508) and "cast target card from an opponent's graveyard" (c3b6909), with real
//! cards and their rulings, on the side that must not change: life lost without damage still
//! takes the player below 1, the damage is still dealt (lifelink gains it all), Ali from Cairo
//! still applies to damage dealt at the same time as his own, and Memory Plunder takes only an
//! opponent's card, which goes to its owner's graveyard as usual. Every card is read from its
//! Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Ali from Cairo", "Worship", "Memory Plunder", "Soul Feast", "Earthquake", "Vampire Nighthawk", "Grizzly Bears", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

// Rules: 614.1a, 119.3, 104.3b
// Given: player 0 at 3 life controls Ali from Cairo; player 1 holds Soul Feast ("Target player
// loses 4 life and you gain 4 life.").
// When: player 1 casts it at player 0.
// Expect: the ruling: life lost without damage isn't changed: player 0 goes to -1 and loses;
// player 1 gains 4.
#[test]
fn r119_3_ali_from_cairo_does_not_stop_life_loss() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Ali from Cairo"]).hand(1, &["Soul Feast"]).build();
    t.g.players[0].life = 3;
    t.expect_losses(&[0]);
    t.mana(1, "{3}{B}{B}").cast(1, "Soul Feast", vec![Tgt::Player(0)], mana_pool("CCCBB")).unwrap();
    t.pass_all();
    cite!(["119.3"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (-1, 24)));
    cite!(["104.3b"]; assert!(t.g.finished()));
}

// Rules: 614.1a, 510.2
// Given: player 0 at 3 life controls Ali from Cairo (0/1, no flying); player 1 holds Earthquake
// ("Earthquake deals X damage to each creature without flying and each player.").
// When: player 1 casts it with X=5.
// Expect: the ruling: Ali's ability applies to damage dealt at the same time as Ali's own: player 0
// goes to 1; Ali dies; player 1 at 15.
#[test]
fn r614_1a_ali_from_cairo_applies_to_damage_dealt_with_his_own() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Ali from Cairo"]).hand(1, &["Earthquake"]).build();
    t.g.players[0].life = 3;
    let card = t.find_in(1, Zone::Hand, "Earthquake");
    t.mana(1, "{5}{R}");
    t.g.act(1, Move::WithX(5, Box::new(paid("CCCCCR", Move::Cast { card, targets: vec![] })))).unwrap();
    t.pass_all();
    cite!(["614.1a"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (1, 15)));
    t.expect().rules(["614.1a"]).zone(0, Zone::Graveyard, &["Ali from Cairo"]).check();
}

// Rules: 614.1a, 702.15b, 120.3a
// Given: player 0 at 2 life controls Worship and Grizzly Bears; player 1 controls Vampire
// Nighthawk (2/3 flying, deathtouch, lifelink).
// When: the Nighthawk attacks player 0 unblocked.
// Expect: the ruling: the damage is still dealt, so lifelink gains all of it: player 0 at 1,
// player 1 at 22.
#[test]
fn r702_15b_worship_still_lets_the_damage_be_dealt() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Worship", "Grizzly Bears"]).battlefield(1, &["Vampire Nighthawk"]).build();
    t.g.players[0].life = 2;
    let hawk = t.find_in_battlefield("Vampire Nighthawk");
    for _ in 0..100 {
        if t.g.part == Part::PostcombatMain { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![(hawk, Target::Player(0))])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(),
        }
    }
    cite!(["614.1a", "702.15b"]; assert_eq!((t.g.players[0].life, t.g.players[1].life), (1, 22)));
}

// Rules: 115.1, 608.2g, 404.2
// Given: Lightning Bolt in player 0's graveyard and in player 1's; player 0 holds Memory Plunder
// ("You may cast target instant or sorcery card from an opponent's graveyard without paying its
// mana cost.").
// When: player 0 casts it at their own Bolt; then at player 1's, casting it at player 1.
// Expect: their own is refused as a target. Player 1's Bolt deals 3 to player 1 and, unlike
// Impulsivity's, goes to its owner's graveyard.
#[test]
fn r608_2g_memory_plunder_takes_only_an_opponents_card() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).graveyard(0, &["Lightning Bolt"]).graveyard(1, &["Lightning Bolt"]).hand(0, &["Memory Plunder"]).build();
    let (mine, theirs) = (t.find_in(0, Zone::Graveyard, "Lightning Bolt"), t.find_in(1, Zone::Graveyard, "Lightning Bolt"));
    t.mana(0, "{U}{U}{U}{U}");
    cite!(["115.1"]; refused("an opponent owns"): t.clone().cast(0, "Memory Plunder", vec![Tgt::Object(mine)], mana_pool("UUUU")).map(|_| ()));
    t.cast(0, "Memory Plunder", vec![Tgt::Object(theirs)], mana_pool("UUUU")).unwrap();
    t.pass_all();
    let Some((0, Asked::Cast { cards, .. })) = t.asked() else { panic!("expected the cast offer: {:?}", t.asked()) };
    cite!(["608.2g"]; assert_eq!(cards, vec![theirs]));
    t.g.act(0, Move::Cast { card: theirs, targets: vec![vec![Target::Player(1)]] }).unwrap();
    t.pass_all();
    cite!(["608.2g"]; assert_eq!(t.g.players[1].life, 17));
    t.expect().rules(["404.2"]).zone(1, Zone::Graveyard, &["Lightning Bolt"]).zone(0, Zone::Graveyard, &["Lightning Bolt", "Memory Plunder"]).check();
}
