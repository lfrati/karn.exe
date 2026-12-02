//! Squad (702.157): "As an additional cost to cast this spell, you may pay [cost] any number of
//! times" and "When this creature enters, if its squad cost was paid, create a token that's a
//! copy of it for each time its squad cost was paid" (702.157a). Every card is read from its
//! Oracle text.
use crate::support::{Board, T, cite, mana_pool};
use game::event::Event;
use game::{Move, ObjId, Zone};

/// Galadhrim Brigade ({2}{G}, 2/2): "Squad {1}{G}" and "Other Elves you control get +1/+1."
fn brigade() -> T {
    Board::new(2).fill(5).hand(0, &["Galadhrim Brigade", "Lightning Bolt"]).build()
}
/// Player 0 casts Galadhrim Brigade paying its squad cost `times` times, with exactly the mana
/// that pays it all.
fn cast_brigade(t: &mut T, times: u32) -> Result<(), String> {
    let mana = format!("{{{}}}{}", 2 + times, "{G}".repeat(1 + times as usize));
    t.mana(0, &mana);
    let card = t.find_in(0, Zone::Hand, "Galadhrim Brigade");
    t.g.act(0, Move::Paying(mana_pool(&mana), Box::new(Move::WithSquad(times, Box::new(Move::Cast { card, targets: vec![] })))))?;
    Ok(())
}
fn brigades(t: &T) -> Vec<ObjId> {
    t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Galadhrim Brigade").collect()
}
fn casts(t: &T) -> usize { t.g.log.iter().filter(|e| matches!(e, Event::Cast { .. })).count() }

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Galadhrim Brigade", "Wasteland Raider", "Securitron Squadron", "Powder Ganger", "Gary Clone", "Lightning Bolt"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

#[test]
fn r702_157a_each_payment_of_the_squad_cost_is_a_token_copy() {
    let mut t = brigade();
    cast_brigade(&mut t, 2).unwrap();
    // the squad cost is paid twice on top of the mana cost: {4}{G}{G}{G} in all (601.2f)
    cite!(["702.157a", "601.2f"]; assert_eq!(t.g.players[0].pool.total(), 0));
    t.pass_all();
    // the creature has entered; its squad ability triggers on its entering
    cite!(["702.157a"]; assert_eq!(t.g.stack.len(), 1));
    t.resolve();
    let all = brigades(&t);
    cite!(["702.157a"]; assert_eq!(all.len(), 3));
    let tokens: Vec<_> = all.iter().copied().filter(|o| t.g.obj(*o).token()).collect();
    cite!(["702.157a", "707.2"]; assert_eq!(tokens.len(), 2));
    // the copies entered together, each an Elf the other two pump
    for o in &all { cite!(["702.157a", "613.4c"]; assert_eq!(t.g.power(*o).zip(t.g.toughness(*o)), Some((4, 4)))); }
    // a token copy was not cast: its own squad cost was never paid, so it doesn't trigger
    cite!(["702.157a", "603.4"]; assert!(t.g.stack.is_empty()));
    cite!(["702.157a"]; assert_eq!(casts(&t), 1));
}

#[test]
fn r702_157a_squad_unpaid_does_not_trigger() {
    let mut t = brigade();
    cast_brigade(&mut t, 0).unwrap();
    t.pass_all();
    // the intervening "if its squad cost was paid" is false as it enters (603.4)
    cite!(["702.157a", "603.4"]; assert!(t.g.stack.is_empty()));
    cite!(["702.157a"]; assert_eq!(brigades(&t).len(), 1));
}

#[test]
fn r702_157a_the_copies_are_made_after_the_creature_has_left() {
    // ruling: "If the spell resolves but the creature with squad leaves the battlefield before
    // its squad ability resolves, you'll still create the token copies."
    let mut t = brigade();
    cast_brigade(&mut t, 1).unwrap();
    t.pass_all();
    cite!(["702.157a"]; assert_eq!(t.g.stack.len(), 1));
    t.mana(0, "{R}");
    let original = brigades(&t)[0];
    t.cast(0, "Lightning Bolt", vec![crate::support::on(0, Zone::Battlefield, "Galadhrim Brigade")], mana_pool("{R}")).unwrap();
    t.pass_all();
    cite!(["704.5g"]; assert!(!t.g.battlefield.contains(&original)));
    t.resolve();
    let all = brigades(&t);
    cite!(["702.157a", "707.4"]; assert_eq!(all.len(), 1));
    cite!(["702.157a"]; assert!(t.g.obj(all[0]).token()));
}

#[test]
fn r702_157a_a_countered_squad_spell_makes_no_tokens() {
    // ruling: "If the spell is countered, the squad ability will not trigger, and no tokens will
    // be created."
    let mut t = brigade();
    cast_brigade(&mut t, 2).unwrap();
    let spell = t.g.stack[0];
    assert!(t.g.counter(spell));
    t.resolve();
    cite!(["702.157a"]; assert!(brigades(&t).is_empty()));
    cite!(["702.157a"]; assert!(t.g.stack.is_empty()));
}

#[test]
fn r702_157a_the_squad_cost_is_paid_in_full_and_announced_once() {
    let mut t = brigade();
    let card = t.find_in(0, Zone::Hand, "Galadhrim Brigade");
    t.mana(0, "{3}{G}{G}");
    let cast = |times| Move::WithSquad(times, Box::new(Move::Cast { card, targets: vec![] }));
    // twice is {4}{G}{G}{G}; {3}{G}{G} pays it once only
    cite!(["601.2h"]; refused("the supplied mana does not pay that cost, all of it and no more (601.2h, 118.3a)"):
        t.g.act(0, Move::Paying(mana_pool("{3}{G}{G}"), Box::new(cast(2)))));
    cite!(["601.2b"]; refused("announce squad payments once (601.2b)"):
        t.g.act(0, Move::Paying(mana_pool("{3}{G}{G}"), Box::new(Move::WithSquad(1, Box::new(cast(1)))))));
    // a spell without squad has no squad cost to pay
    let mut t = Board::new(2).fill(5).hand(0, &["Grizzly Bears"]).build();
    t.mana(0, "{3}{G}");
    let card = t.find_in(0, Zone::Hand, "Grizzly Bears");
    cite!(["702.157a"]; refused("that spell has no squad cost (702.157a)"):
        t.g.act(0, Move::Paying(mana_pool("{3}{G}"), Box::new(Move::WithSquad(1, Box::new(Move::Cast { card, targets: vec![] }))))));
}

#[test]
fn r702_157a_a_squad_cost_that_is_not_mana_alone_is_refused() {
    // Ruthless Radrat: "Squad—Exile four cards from your graveyard." Its repeated payment of
    // an action is not implemented, so the card is refused rather than run without it.
    let refused = game::play::check(&crate::support::oracle_read("Ruthless Radrat")).err().map(|u| u.0);
    cite!(["702.157a"]; assert!(refused.as_deref().is_some_and(|r| r.contains("keyword: Squad")), "{refused:?}"));
}
