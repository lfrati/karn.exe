//! Review of "it" and "him" after a conditional naming the source, not the spell that triggered
//! it (232ca9e, Toolcraft Exemplar), on the two cards that already ran with the old reading:
//! The Emperor of Palamecia ("put a +1/+1 counter on The Emperor of Palamecia. Then if it has
//! three or more +1/+1 counters on it, transform it.") and Ral, Monsoon Mage ("If you win the
//! flip, you may exile Ral. If you do, return him to the battlefield transformed"). The Emperor's
//! trigger acts on the card itself and the spell is untouched. Ral's back face is not read, so
//! the card can't be built in a game: his program exiles and returns the source, not the spell.
//! Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["The Emperor of Palamecia", "Inspiration", "Divination", "Counterspell"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
    // Uncited (admission): Ral, Monsoon Mage's front face is read, but his back face is not, so
    // the whole card can't be put in a game; his "return him" is checked in the program instead.
    assert_eq!(game::play::check(&oracle_read("Ral, Monsoon Mage")).err().map(|u| u.0).as_deref(), Some("amount: Participants"));
}

fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}

// Rules: 608.2c, 701.27a, 603.4
// Given: player 0's The Emperor of Palamecia with two +1/+1 counters; Inspiration ({3}{U},
// "Target player draws two cards.") in player 0's hand.
// When: player 0 casts Inspiration on themselves spending four mana.
// Expect: the Emperor gets its third counter and transforms into The Lord Master of Hell; the
// spell is untouched: it resolves after the trigger, player 0 draws two and it is in the
// graveyard.
#[test]
fn r608_2c_the_emperor_transforms_itself_and_the_spell_resolves() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["The Emperor of Palamecia"]).hand(0, &["Inspiration"]).fill(10).build();
    let emperor = t.find_in_battlefield("The Emperor of Palamecia");
    t.g.put_counters(emperor, "+1/+1", 2);
    let hand = t.g.players[0].hand.len();
    t.mana(0, "{2}{U}{U}").cast(0, "Inspiration", vec![Tgt::Player(0)], mana_pool("CCUU")).unwrap();
    let spell = *t.g.stack.first().unwrap();
    t.pass_all();
    assert!(t.g.stack.contains(&spell));
    cite!(["608.2c", "701.27a"]; assert_eq!((t.g.obj(emperor).transformed, t.g.obj(emperor).chars.name.as_str()), (true, "The Lord Master of Hell")));
    cite!(["608.2c"]; assert_eq!(t.g.counters(emperor).get("+1/+1").copied(), Some(3)));
    drive(&mut t);
    cite!(["608.2c"]; assert_eq!(t.g.players[0].hand.len(), hand - 1 + 2));
    t.expect().rules(["608.2c"]).zone(0, Zone::Graveyard, &["Inspiration"]).check();
}

// Rules: 603.4, 608.2c
// Given: the Emperor with no counters; player 0 holds Divination ({2}{U}) and Inspiration;
// player 1 holds Counterspell.
// When: player 0 casts Divination with three mana; then Inspiration with four, which player 1
// counters with the trigger below it.
// Expect: three mana is not four: no counter. The ruling: the trigger resolves even if the spell is
// countered: one counter, and the Inspiration is countered, not transformed or moved by it.
#[test]
fn r603_4_the_emperor_needs_four_mana_and_ignores_a_countered_spell() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["The Emperor of Palamecia"]).hand(0, &["Divination", "Inspiration"]).hand(1, &["Counterspell"]).fill(10).build();
    let emperor = t.find_in_battlefield("The Emperor of Palamecia");
    t.mana(0, "{2}{U}").cast(0, "Divination", vec![], mana_pool("CCU")).unwrap();
    cite!(["603.4"]; assert_eq!(t.g.stack.len(), 1));
    drive(&mut t);
    cite!(["603.4"]; assert_eq!(t.g.counters(emperor).get("+1/+1").copied().unwrap_or(0), 0));
    t.mana(0, "{2}{U}{U}").cast(0, "Inspiration", vec![Tgt::Player(0)], mana_pool("CCUU")).unwrap();
    let spell = *t.g.stack.first().unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{U}{U}").cast(1, "Counterspell", vec![Tgt::Object(spell)], mana_pool("UU")).unwrap();
    drive(&mut t);
    cite!(["603.4", "608.2c"]; assert_eq!((t.g.counters(emperor).get("+1/+1").copied(), t.g.obj(emperor).transformed), (Some(1), false)));
    t.expect().rules(["608.2c"]).contains(0, Zone::Graveyard, "Inspiration").contains(1, Zone::Graveyard, "Counterspell").check();
}
