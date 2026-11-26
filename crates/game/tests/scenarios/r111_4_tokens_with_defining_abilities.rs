//! A creature token created with a quoted ability that defines its power and toughness ("This
//! token's power and toughness are each equal to the number of creatures you control") has
//! those, as that ability says them now (111.4, 604.3, 613.4a).
use crate::support;
use support::*;

// Rules: 111.4, 604.3, 613.4a
// Given: player 0 controls Voice of Resurgence ("When this creature dies, create a green and
// white Elemental creature token with \"This token's power and toughness are each equal to the
// number of creatures you control.\"") and Grizzly Bears; player 1 holds Murder and Doom Blade.
// When: player 1 destroys the Voice, then the Bears.
// Expect: the Elemental is 2/2 (itself and the Bears); after the Bears die too, 1/1.
#[test]
fn r604_3_voice_of_resurgence_elemental_counts_your_creatures() {
    let mut t = Board::new(2).battlefield(0, &["Voice of Resurgence", "Grizzly Bears"]).hand(1, &["Murder", "Doom Blade"]).fill(10).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let voice = t.find_in_battlefield("Voice of Resurgence");
    t.mana(1, "{1}{B}{B}").cast(1, "Murder", vec![Tgt::Object(voice)], mana_pool("CBB")).unwrap();
    t.resolve();
    t.expect().rules(["111.4", "604.3", "613.4a"]).pt("Elemental Token", 2, 2).check();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(1, "{1}{B}").cast(1, "Doom Blade", vec![Tgt::Object(bears)], mana_pool("CB")).unwrap();
    t.resolve();
    t.expect().rules(["604.3", "613.4a"]).pt("Elemental Token", 1, 1).check();
}

// Rules: 111.4, 604.3
// Given: player 0 controls Hallowed Haunting ("Whenever you cast an enchantment spell, create a
// white Spirit Cleric creature token with \"This token's power and toughness are each equal to
// the number of Spirits you control.\"") and holds Pacifism; player 1 controls Grizzly Bears.
// When: player 0 casts Pacifism on the Bears.
// Expect: the Spirit Cleric is 1/1, counting itself.
#[test]
fn r111_4_hallowed_haunting_spirit_counts_spirits() {
    let mut t = Board::new(2).battlefield(0, &["Hallowed Haunting"]).hand(0, &["Pacifism"]).battlefield(1, &["Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{1}{W}").cast(0, "Pacifism", vec![Tgt::Object(bears)], mana_pool("CW")).unwrap();
    t.resolve();
    t.expect().rules(["111.4", "604.3"]).pt("Spirit Cleric Token", 1, 1).check();
}
