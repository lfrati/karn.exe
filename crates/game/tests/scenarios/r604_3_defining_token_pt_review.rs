//! Review of tokens with defining power and toughness (af23781) past its check, with the cards
//! it runs that no test named, on their rulings: Seize the Storm's Elemental counts the card
//! that made it once it is in the graveyard, and the first Elemental dies while the card is on
//! the stack again for its flashback; Doomed Artisan's Sculptures count each other and can't
//! attack or block until it is gone; Consuming Blob's Ooze counts card types, not cards;
//! Kalonian Twingrove and its token grow with each Forest; Voice of Resurgence's token counts
//! itself. Every card is read from its Oracle text.
use crate::support::*;
use game::announcement::CastRoute;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Seize the Storm", "Doomed Artisan", "Consuming Blob", "Kalonian Twingrove", "Voice of Resurgence", "Murder", "Grizzly Bears", "Ornithopter", "Lightning Bolt", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The permanents of that player with that name, or tokens of theirs with that subtype.
fn named(t: &T, p: usize, name: &str) -> Vec<ObjId> {
    t.g.battlefield.iter().copied().filter(|o| t.g.controller(*o) == p
        && (t.g.obj(*o).chars.name == name || t.g.obj(*o).token() && t.g.seen(*o, None).subtypes.iter().any(|s| s.name() == name))).collect()
}

fn pt(t: &T, o: ObjId) -> (i32, i32) { (t.g.power(o).unwrap(), t.g.toughness(o).unwrap()) }

// Rules: 604.3, 702.34a, 704.5f
// Given: player 0 holds Seize the Storm ("Create a red Elemental creature token with trample and
// "This token's power and toughness are each equal to the number of instant and sorcery cards
// in your graveyard plus the number of cards with flashback you own in exile." / Flashback
// {6}{R}"), with nothing in their graveyard or exile.
// When: player 0 casts it; then casts it again by flashback.
// Expect: the first Elemental is 1/1, Seize the Storm counted from the graveyard; while it is on
// the stack again that Elemental is 0/0 and dies (its ruling); the second is 1/1, the card
// counted from exile.
#[test]
fn r604_3_seize_the_storm_counts_itself_after_it_resolves() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Seize the Storm"]).build();
    t.mana(0, "{4}{R}").cast(0, "Seize the Storm", vec![], mana_pool("CCCCR")).unwrap();
    t.resolve();
    let first = named(&t, 0, "Elemental");
    cite!(["604.3"]; assert_eq!(first.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(1, 1)]));
    let card = t.find_in(0, Zone::Graveyard, "Seize the Storm");
    t.g.players[0].pool = mana_pool("CCCCCCR");
    t.g.act(0, Move::Paying(mana_pool("CCCCCCR"), Box::new(Move::CastVia(CastRoute::Flashback, Box::new(Move::Cast { card, targets: vec![] }))))).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    cite!(["704.5f"]; assert!(!t.g.battlefield.contains(&first[0])));
    t.resolve();
    let second = named(&t, 0, "Elemental");
    cite!(["702.34a", "604.3"]; assert_eq!(second.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(1, 1)]));
}

// Rules: 604.3, 508.1c, 509.1b
// Given: player 0 controls Doomed Artisan ("Sculptures you control can't attack or block. / At
// the beginning of your end step, create a colorless Sculpture artifact creature token with
// "This token's power and toughness are each equal to the number of Sculptures you
// control."") and holds Murder; player 1 controls Grizzly Bears.
// When: two of player 0's end steps pass; then player 0 Murders the Artisan.
// Expect: each Sculpture is 2/2 and can't block the Bears; with the Artisan gone they can (its
// ruling).
#[test]
fn r604_3_doomed_artisans_sculptures_count_each_other() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Doomed Artisan"]).hand(0, &["Murder"]).battlefield(1, &["Grizzly Bears"]).build();
    let (artisan, bears) = (t.find_in_battlefield("Doomed Artisan"), t.find_in_battlefield("Grizzly Bears"));
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain).to_no_combat(1, Part::PrecombatMain);
    let sculptures = named(&t, 0, "Sculpture");
    cite!(["604.3"]; assert_eq!(sculptures.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(2, 2), (2, 2)]));
    cite!(["509.1b"]; assert!(t.g.cant_block(sculptures[0], bears, &[sculptures[0]])));
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(artisan)], mana_pool("CBB")).unwrap();
    t.resolve();
    cite!(["509.1b"]; assert!(!t.g.cant_block(sculptures[0], bears, &[sculptures[0]])));
    cite!(["508.1c"]; assert!(!t.g.cant_attack(sculptures[1], Target::Player(1))));
}

// Rules: 604.3, 205.2a
// Given: two Ornithoppers are in player 0's graveyard; player 0 controls Consuming Blob ("... At
// the beginning of your end step, create a green Ooze creature token with "This token's power
// is equal to the number of card types among cards in your graveyard and its toughness is equal
// to that number plus 1."") and holds Lightning Bolt.
// When: player 0's end step passes; then they Bolt player 1.
// Expect: the Ooze is 2/3, artifact and creature counted once for two cards (its ruling); with
// the Bolt in the graveyard, 3/4.
#[test]
fn r205_2a_consuming_blobs_ooze_counts_card_types() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Ornithopter", "Ornithopter"]).battlefield(0, &["Consuming Blob"]).hand(0, &["Lightning Bolt"]).build();
    t.to_no_combat(1, Part::PrecombatMain).to_no_combat(0, Part::PrecombatMain);
    let ooze = named(&t, 0, "Ooze");
    cite!(["205.2a", "604.3"]; assert_eq!(ooze.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(2, 3)]));
    t.mana(0, "{R}").cast(0, "Lightning Bolt", vec![player(1)], mana_pool("R")).unwrap();
    t.resolve();
    cite!(["604.3"]; assert_eq!(pt(&t, ooze[0]), (3, 4)));
}

// Rules: 604.3
// Given: player 0 controls two Forests and holds Kalonian Twingrove ("... power and toughness are
// each equal to the number of Forests you control. / When this creature enters, create a green
// Treefolk Warrior creature token with "This token's power and toughness are each equal to the
// number of Forests you control."") and a third Forest.
// When: player 0 casts the Twingrove, then plays the Forest.
// Expect: the Twingrove and its token are 2/2, then 3/3 (its ruling).
#[test]
fn r604_3_kalonian_twingrove_and_its_token_grow_with_forests() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Forest", "Forest"]).hand(0, &["Kalonian Twingrove", "Forest"]).build();
    t.mana(0, "{5}{G}").cast(0, "Kalonian Twingrove", vec![], mana_pool("CCCCCG")).unwrap();
    t.resolve();
    let treefolk = named(&t, 0, "Kalonian Twingrove").into_iter().chain(named(&t, 0, "Treefolk")).collect::<Vec<_>>();
    cite!(["604.3"]; assert_eq!(treefolk.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(2, 2), (2, 2)]));
    let forest = t.find_in(0, Zone::Hand, "Forest");
    t.g.act(0, Move::PlayLand(forest)).unwrap();
    cite!(["604.3"]; assert_eq!(treefolk.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(3, 3), (3, 3)]));
}

// Rules: 604.3, 603.10a
// Given: player 0 controls Voice of Resurgence ("... when this creature dies, create a green and
// white Elemental creature token with "This token's power and toughness are each equal to the
// number of creatures you control."") and holds Murder; on a second board also Grizzly Bears.
// When: player 0 Murders the Voice.
// Expect: the token counts itself (its ruling): 1/1 alone, 2/2 with the Bears.
#[test]
fn r604_3_voice_of_resurgences_token_counts_itself() {
    for (others, size) in [(&[][..], 1), (&["Grizzly Bears"][..], 2)] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Voice of Resurgence"]).battlefield(0, others).hand(0, &["Murder"]).build();
        let voice = t.find_in_battlefield("Voice of Resurgence");
        t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(voice)], mana_pool("CBB")).unwrap();
        t.resolve();
        let token = named(&t, 0, "Elemental");
        cite!(["604.3", "603.10a"]; case: if size == 1 { "alone" } else { "with the Bears" }; assert_eq!(token.iter().map(|o| pt(&t, *o)).collect::<Vec<_>>(), [(size, size)]));
    }
}
