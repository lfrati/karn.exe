//! Review of "play lands and cast spells from your graveyard this turn, and exile what would go
//! there" (9bc2a76) past the r614_1a_yawgmoths_will check, with the rulings of Magus of the
//! Will, on the side that must not change: the cards are played by every other rule of playing
//! them, so a second land play and a creature spell with a spell on the stack are refused; the
//! Magus, exiled as a cost, is not in the graveyard to be cast; a nontoken creature that would
//! die is exiled instead and its "dies" ability doesn't trigger, and a card discarded as a cost
//! is exiled too. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Magus of the Will", "Yawgmoth's Will", "Doomed Traveler", "Tormenting Voice", "Lightning Bolt", "Shock", "Forest", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn cast_from_graveyard(t: &mut T, name: &str, mana: &str, targets: Vec<Vec<Target>>) -> Result<(), String> {
    let card = t.find_in(0, Zone::Graveyard, name);
    t.g.players[0].pool = mana_pool(mana);
    t.g.act(0, paid(mana, Move::Cast { card, targets })).map(|_| ())
}

// Rules: 305.2, 307.1, 611.2a, 614.1a
// Given: player 0 controls Magus of the Will ("{2}{B}, {T}, Exile this creature: Until end of
// turn, you may play lands and cast spells from your graveyard. If a card would be put into your
// graveyard from anywhere this turn, exile that card instead.") and has two Forests, Lightning
// Bolt and Grizzly Bears in the graveyard, with no land played this turn.
// When: player 0 activates it; plays a Forest from the graveyard, then tries the other; casts
// the Bolt at player 1 and, with it on the stack, tries the Bears; then casts the Bears.
// Expect: the first Forest is played, the second refused (the land play is used); the Bears are
// refused with the Bolt on the stack and cast once it has resolved; player 1 is at 17; the Magus
// and the Bolt are in exile, the other Forest still in the graveyard.
#[test]
fn r305_2_magus_of_the_will_plays_by_the_usual_rules() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Magus of the Will"])
        .graveyard(0, &["Forest", "Forest", "Lightning Bolt", "Grizzly Bears"]).build();
    t.mana(0, "{2}{B}").activate(0, "Magus of the Will", 0, vec![], mana_pool("CCB")).unwrap();
    t.resolve();
    cite!(["614.1a"]; assert_eq!(t.g.obj(t.find("Magus of the Will")).zone, Zone::Exile));
    let forests: Vec<ObjId> = t.g.players[0].graveyard.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Forest").collect();
    cite!(["611.2a", "305.2"]; ok: t.g.act(0, Move::PlayLand(forests[0])));
    cite!(["305.2"]; refused("you have played a land this turn (305.2)"): t.g.clone().act(0, Move::PlayLand(forests[1])).map(|_| ()));
    cite!(["611.2a"]; ok: cast_from_graveyard(&mut t, "Lightning Bolt", "R", vec![vec![Target::Player(1)]]));
    let mut g = t.g.clone();
    let bears = t.find_in(0, Zone::Graveyard, "Grizzly Bears");
    g.players[0].pool = mana_pool("CG");
    cite!(["307.1"]; refused("that is cast in a main phase of your own turn with the stack empty (117.1a)"): g.act(0, paid("CG", Move::Cast { card: bears, targets: vec![] })).map(|_| ()));
    t.resolve();
    cite!(["611.2a"]; ok: cast_from_graveyard(&mut t, "Grizzly Bears", "CG", vec![]));
    t.resolve();
    t.expect().rules(["611.2a", "614.1a"]).life(1, 17).zone(0, Zone::Battlefield, &["Forest", "Grizzly Bears"]).zone(0, Zone::Graveyard, &["Forest"])
        .zone(0, Zone::Exile, &["Lightning Bolt", "Magus of the Will"]).check();
}

// Rules: 614.1a, 603.6c, 700.4
// Given: player 0 controls Doomed Traveler ("When this creature dies, create a 1/1 white Spirit
// creature token with flying.") and holds Yawgmoth's Will, Shock, Tormenting Voice ("As an
// additional cost to cast this spell, discard a card. Draw two cards.") and Grizzly Bears.
// When: player 0 casts Yawgmoth's Will, then Shock on the Traveler, then Tormenting Voice
// discarding the Bears.
// Expect: the Traveler is exiled, not put into the graveyard, and no Spirit is created; the
// Bears discarded and both spells are exiled too; the graveyard stays empty.
#[test]
fn r614_1a_yawgmoths_will_exiles_a_dying_creature_and_a_discarded_card() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Doomed Traveler"])
        .hand(0, &["Yawgmoth's Will", "Shock", "Tormenting Voice", "Grizzly Bears"]).build();
    t.mana(0, "{2}{B}").cast(0, "Yawgmoth's Will", vec![], mana_pool("CCB")).unwrap();
    t.resolve();
    t.mana(0, "{R}").cast(0, "Shock", vec![Tgt::Card("Doomed Traveler")], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["700.4", "603.6c"]; assert_eq!(t.g.battlefield.len(), 0, "no Spirit"));
    let (voice, bears) = (t.find_in(0, Zone::Hand, "Tormenting Voice"), t.find_in(0, Zone::Hand, "Grizzly Bears"));
    t.g.players[0].pool = mana_pool("CR");
    cite!(["614.1a"]; ok: t.g.act(0, paid("CR", Move::WithCosts(vec![vec![bears]], Box::new(Move::Cast { card: voice, targets: vec![] })))));
    t.resolve();
    t.expect().rules(["614.1a"]).zone(0, Zone::Graveyard, &[])
        .zone(0, Zone::Exile, &["Doomed Traveler", "Grizzly Bears", "Shock", "Tormenting Voice", "Yawgmoth's Will"]).check();
    cite!(["614.1a"]; assert_eq!(t.g.players[0].hand.len(), 2));
}
