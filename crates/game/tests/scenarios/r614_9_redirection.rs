//! "The next 1 damage that would be dealt to this creature this turn is dealt to target creature
//! you control instead.", "All damage that would be dealt to target creature this turn is dealt
//! to you instead.": a resolving spell or ability's redirection of this turn's damage (614.9).
//! The damage keeps its source and whether it is combat damage; the one it is dealt to instead
//! applies its own effects to it; it does nothing if either is gone, and damage that can't be
//! prevented is still redirected.
use crate::support::*;
use game::operation::DamageOption;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Warrior en-Kor", "Zealous Inquisitor", "Sivvi's Valor", "Carom", "Kjeldoran Royal Guard", "Mending Hands", "Flaring Pain"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn damage(t: &T, o: ObjId) -> i32 { t.g.obj(o).damage }

// Rules: 614.9, 615.7
// Given: player 0's Warrior en-Kor and Grizzly Bears; player 1's Hill Giant.
// When: player 0 activates the Warrior once, targeting the Bears; the Giant deals 2 damage to
// the Warrior, then 1 more.
// Expect: of the 2, the next 1 is dealt to the Bears instead and 1 to the Warrior; the 1 after is
// dealt to the Warrior, the redirection spent.
#[test]
fn r614_9_warrior_en_kor_redirects_the_next_1_to_a_creature_you_control() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Warrior en-Kor", "Grizzly Bears"]).battlefield(1, &["Hill Giant"]).build();
    let (warrior, bears, giant) = (t.find_in_battlefield("Warrior en-Kor"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.activate(0, "Warrior en-Kor", 0, vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("")).unwrap();
    t.resolve();
    t.g.damage(giant, Target::Object(warrior), 2);
    cite!(["614.9", "615.7"]; assert_eq!((damage(&t, warrior), damage(&t, bears)), (1, 1)));
    t.g.damage(giant, Target::Object(warrior), 1);
    cite!(["614.9", "615.7"]; assert_eq!((damage(&t, warrior), damage(&t, bears)), (2, 1)));
}

// Rules: 614.9
// Given: player 0's Zealous Inquisitor has been activated targeting player 1's Grizzly Bears.
// When: the Bears are destroyed; then Hill Giant deals 1 damage to the Inquisitor.
// Expect: the Bears are no longer on the battlefield, so the redirection does nothing: the
// Inquisitor is dealt the 1.
#[test]
fn r614_9_redirection_does_nothing_once_what_it_is_dealt_to_is_gone() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Zealous Inquisitor"]).battlefield(1, &["Grizzly Bears", "Hill Giant"]).build();
    let (inquisitor, bears, giant) = (t.find_in_battlefield("Zealous Inquisitor"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{1}{W}").activate(0, "Zealous Inquisitor", 0, vec![on(1, Zone::Battlefield, "Grizzly Bears")], mana_pool("CW")).unwrap();
    t.resolve();
    t.g.destroy(bears);
    t.g.damage(giant, Target::Object(inquisitor), 1);
    cite!(["614.9"]; assert_eq!(damage(&t, inquisitor), 1));
}

// Rules: 614.9, 120.3f
// Given: player 0 cast Sivvi's Valor on their Grizzly Bears; player 1 controls Vampire
// Nighthawk (lifelink, deathtouch).
// When: the Nighthawk deals 2 damage to the Bears.
// Expect: it is dealt to player 0 instead: player 0 loses 2 life, the Bears are undamaged, and the
// Nighthawk's controller gains 2 life, its source unchanged.
#[test]
fn r614_9_sivvis_valor_deals_the_damage_to_you_from_the_same_source() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Vampire Nighthawk"]).hand(0, &["Sivvi's Valor"]).build();
    let (bears, hawk) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Vampire Nighthawk"));
    t.mana(0, "{2}{W}").cast(0, "Sivvi's Valor", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("CCW")).unwrap();
    t.resolve();
    t.g.damage(hawk, Target::Object(bears), 2);
    t.resolve();
    cite!(["614.9"]; assert_eq!(damage(&t, bears), 0));
    t.expect().rules(["614.9", "120.3f"]).life(0, 18).life(1, 22).zone(0, Zone::Battlefield, &["Grizzly Bears"]).check();
}

// Rules: 614.9, 615.12
// Given: player 0 cast Sivvi's Valor on their Grizzly Bears, then Flaring Pain ("Damage can't
// be prevented this turn.").
// When: Hill Giant deals 3 damage to the Bears.
// Expect: a redirection is no prevention: the 3 is dealt to player 0 instead.
#[test]
fn r614_9_damage_that_cant_be_prevented_is_still_redirected() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Sivvi's Valor", "Flaring Pain"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{2}{W}").cast(0, "Sivvi's Valor", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("CCW")).unwrap();
    t.resolve();
    t.mana(0, "{1}{R}").cast(0, "Flaring Pain", vec![], mana_pool("CR")).unwrap();
    t.resolve();
    t.g.damage(giant, Target::Object(bears), 3);
    cite!(["614.9", "615.12"]; assert_eq!((damage(&t, bears), t.g.players[0].life), (0, 17)));
}

// Rules: 616.1, 614.9, 615.7
// Given: player 0 cast Mending Hands ("Prevent the next 4 damage …") and Sivvi's Valor, both on
// their Grizzly Bears.
// When: Hill Giant deals 3 damage to the Bears, and player 0 chooses which applies first.
// Expect: player 0 is asked; the prevention first leaves nothing to redirect, and player 0's life
// is 20; the redirection first deals the 3 to player 0, and the shield is left unused.
#[test]
fn r616_1_prevention_or_redirection_first_is_the_affected_controllers_choice() {
    for redirect_first in [false, true] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Sivvi's Valor", "Mending Hands"]).build();
        let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
        t.mana(0, "{W}").cast(0, "Mending Hands", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("W")).unwrap();
        t.resolve();
        t.mana(0, "{2}{W}").cast(0, "Sivvi's Valor", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("CCW")).unwrap();
        t.resolve();
        t.g.damage(giant, Target::Object(bears), 3);
        let Some(Decision::Choose { player: 0, choice: Choice::DamageOrder { among, .. } }) = t.g.decision.clone() else { panic!("{:?}", t.g.decision) };
        let offer = among.iter().find(|o| matches!(o, DamageOption::Redirect { .. }) == redirect_first).unwrap().clone();
        t.answer(0, Answer::DamageOrder(offer)).unwrap();
        cite!(["616.1", "614.9", "615.7"]; case: format!("redirect first: {redirect_first}");
            assert_eq!((damage(&t, bears), t.g.players[0].life), (0, if redirect_first { 17 } else { 20 })));
    }
}

// Rules: 614.9
// Given: player 0 cast Carom targeting their Grizzly Bears, then player 1's Hill Giant as the
// other target.
// When: Hill Giant deals 2 damage to the Bears.
// Expect: player 0 drew a card as Carom resolved; the next 1 is dealt to the Giant instead.
#[test]
fn r614_9_carom_redirects_the_next_1_to_another_target_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Carom"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{1}{W}").cast(0, "Carom", vec![on(0, Zone::Battlefield, "Grizzly Bears"), on(1, Zone::Battlefield, "Hill Giant")], mana_pool("CW")).unwrap();
    t.resolve();
    cite!(["614.9"]; assert_eq!(t.g.players[0].hand.len(), 1));
    t.g.damage(giant, Target::Object(bears), 2);
    cite!(["614.9"]; assert_eq!((damage(&t, bears), damage(&t, giant)), (1, 1)));
}

// Rules: 614.9, 510.2
// Given: player 1's Grizzly Bears attacks player 0, unblocked; player 0 activated Kjeldoran
// Royal Guard in the declare blockers step.
// When: combat damage is dealt.
// Expect: the 2 combat damage is dealt to the Guard instead: player 0's life stays 20, the Guard
// has 2 damage.
#[test]
fn r614_9_kjeldoran_royal_guard_takes_the_unblocked_creatures_combat_damage() {
    let mut t = Board::new(2).fill(10).active(1).at(Part::PrecombatMain).battlefield(0, &["Kjeldoran Royal Guard"]).battlefield(1, &["Grizzly Bears"]).build();
    let (guard, bears) = (t.find_in_battlefield("Kjeldoran Royal Guard"), t.find_in_battlefield("Grizzly Bears"));
    for _ in 0..200 {
        match t.g.decision {
            Some(Decision::Attackers { player: 1 }) => { t.g.act(1, Move::Attack(vec![(bears, Target::Player(0))])).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); t.g.act(1, Move::Pass).unwrap(); break; }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    t.activate(0, "Kjeldoran Royal Guard", 0, vec![], mana_pool("")).unwrap();
    t.resolve();
    for _ in 0..50 {
        if t.g.part == Part::PostcombatMain { break; }
        t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap();
    }
    cite!(["614.9", "510.2"]; assert_eq!((t.g.players[0].life, damage(&t, guard)), (20, 2)));
}

#[test]
fn the_permanents_of_these_tests_run() {
    for name in ["Pariah", "Treacherous Link", "Palisade Giant", "Martyrs of Korlis", "Ornithopter"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0 casts an Aura from their hand on this creature, and it resolves.
fn enchant(t: &mut T, aura: &str, cost: &str, pool: &str, on_: Tgt<'_>) {
    t.mana(0, cost).cast(0, aura, vec![on_], mana_pool(pool)).unwrap();
    t.resolve();
}

// Rules: 614.9
// Given: player 0's Pariah enchants their Grizzly Bears.
// When: Hill Giant deals 1 damage to player 0.
// Expect: it is dealt to the Bears instead; player 0's life stays 20.
#[test]
fn r614_9_pariah_deals_the_damage_to_you_to_the_enchanted_creature() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Pariah"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    enchant(&mut t, "Pariah", "{2}{W}", "CCW", on(0, Zone::Battlefield, "Grizzly Bears"));
    t.g.damage(giant, Target::Player(0), 1);
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, bears)), (20, 1)));
}

// Rules: 614.9
// Given: player 0's Treacherous Link enchants player 1's Hill Giant.
// When: player 0's Grizzly Bears deals 2 damage to the Giant.
// Expect: it is dealt to the Giant's controller instead: player 1 loses 2 life.
#[test]
fn r614_9_treacherous_link_deals_the_damage_to_the_enchanted_creatures_controller() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Treacherous Link"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    enchant(&mut t, "Treacherous Link", "{1}{B}", "CB", on(1, Zone::Battlefield, "Hill Giant"));
    t.g.damage(bears, Target::Object(giant), 2);
    cite!(["614.9"]; assert_eq!((t.g.players[1].life, damage(&t, giant)), (18, 0)));
}

// Rules: 614.9, 614.5
// Given: player 0's Pariah and Treacherous Link both enchant their Grizzly Bears.
// When: Hill Giant deals 1 damage to player 0.
// Expect: Pariah deals it to the Bears instead, then the Link to their controller, player 0;
// Pariah has applied to it already and doesn't again: player 0 loses 1 life.
#[test]
fn r614_5_a_redirection_applies_once_to_the_same_damage() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Hill Giant"]).hand(0, &["Pariah", "Treacherous Link"]).build();
    let (bears, giant) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    enchant(&mut t, "Pariah", "{2}{W}", "CCW", on(0, Zone::Battlefield, "Grizzly Bears"));
    enchant(&mut t, "Treacherous Link", "{1}{B}", "CB", on(0, Zone::Battlefield, "Grizzly Bears"));
    t.g.damage(giant, Target::Player(0), 1);
    cite!(["614.9", "614.5"]; assert_eq!((t.g.players[0].life, damage(&t, bears)), (19, 0)));
}

// Rules: 614.9
// Given: player 0's Palisade Giant and Grizzly Bears.
// When: Hill Giant deals 2 damage to the Bears, then 3 to player 0.
// Expect: both are dealt to the Palisade Giant instead.
#[test]
fn r614_9_palisade_giant_takes_the_damage_to_you_and_your_other_permanents() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Palisade Giant", "Grizzly Bears"]).battlefield(1, &["Hill Giant"]).build();
    let (palisade, bears, giant) = (t.find_in_battlefield("Palisade Giant"), t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Hill Giant"));
    t.g.damage(giant, Target::Object(bears), 2);
    t.g.damage(giant, Target::Player(0), 3);
    cite!(["614.9"]; assert_eq!((t.g.players[0].life, damage(&t, bears), damage(&t, palisade)), (20, 0, 5)));
}

// Rules: 614.9, 611.3a
// Given: player 0's Martyrs of Korlis, untapped; player 1's Ornithopter (an artifact) and Hill
// Giant. And the same with the Martyrs tapped.
// When: the Ornithopter and the Giant each deal 1 damage to player 0.
// Expect: while untapped, the artifact's damage is dealt to the Martyrs, the Giant's to player 0;
// while tapped, both are dealt to player 0.
#[test]
fn r614_9_martyrs_of_korlis_while_untapped_takes_the_artifacts_damage() {
    for tapped in [false, true] {
        let board = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(1, &["Ornithopter", "Hill Giant"]);
        let mut t = if tapped { board.tapped(0, &["Martyrs of Korlis"]) } else { board.battlefield(0, &["Martyrs of Korlis"]) }.build();
        let (martyrs, thopter, giant) = (t.find_in_battlefield("Martyrs of Korlis"), t.find_in_battlefield("Ornithopter"), t.find_in_battlefield("Hill Giant"));
        t.g.damage(thopter, Target::Player(0), 1);
        t.g.damage(giant, Target::Player(0), 1);
        cite!(["614.9", "611.3a"]; case: format!("tapped: {tapped}");
            assert_eq!((t.g.players[0].life, damage(&t, martyrs)), if tapped { (18, 0) } else { (19, 1) }));
    }
}

// Rules: 615.7
// Given: player 0's Revered Elder ("{1}: Prevent the next 1 damage that would be dealt to this
// creature this turn."); a shield of this permanent, as a redirection's is.
// When: player 0 activates it; Hill Giant deals 2 damage to the Elder.
// Expect: 1 is prevented, the Elder is dealt 1.
#[test]
fn r615_7_a_shield_of_this_creature() {
    // Uncited (admission): the engine runs the card of this test.
    assert_eq!(game::play::check(&oracle("Revered Elder")).err().map(|u| u.0), None);
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Revered Elder"]).battlefield(1, &["Hill Giant"]).build();
    let (elder, giant) = (t.find_in_battlefield("Revered Elder"), t.find_in_battlefield("Hill Giant"));
    t.mana(0, "{1}").activate(0, "Revered Elder", 0, vec![], mana_pool("C")).unwrap();
    t.resolve();
    t.g.damage(giant, Target::Object(elder), 2);
    cite!(["615.7"]; assert_eq!(damage(&t, elder), 1));
}
