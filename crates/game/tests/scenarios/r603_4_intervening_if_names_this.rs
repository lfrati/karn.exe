//! An intervening "if" said of the ability's own object names it for the effect: "if this
//! creature wasn't kicked, sacrifice it" sacrifices this creature (603.4).
use crate::support;
use support::*;

// Rules: 603.4, 702.33d
// Given: player 0 holds two Skizzik ("At the beginning of the end step, if this creature wasn't
// kicked, sacrifice it.").
// When: player 0 casts one unkicked and one kicked, and the turn reaches its end step.
// Expect: the unkicked Skizzik is sacrificed; the kicked one stays.
#[test]
fn r603_4_skizzik_sacrifices_itself_unless_kicked() {
    let mut t = Board::new(2).hand(0, &["Skizzik", "Skizzik"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (first, second) = (t.g.players[0].hand[0], t.g.players[0].hand[1]);
    t.mana(0, "{3}{R}");
    t.g.act(0, Move::Paying(mana_pool("CCCR"), Box::new(Move::Cast { card: first, targets: vec![] }))).unwrap();
    t.resolve();
    t.mana(0, "{3}{R}{R}");
    t.g.act(0, Move::Paying(mana_pool("CCCRR"), Box::new(Move::WithKicks(1, Box::new(Move::Cast { card: second, targets: vec![] }))))).unwrap();
    t.resolve();
    cite!(["702.33d"]; assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Skizzik").count(), 2));
    t.to_no_combat(0, Part::End);
    let left: Vec<_> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Skizzik").collect();
    cite!(["603.4"]; assert_eq!(left.len(), 1));
    cite!(["603.4"]; assert_eq!(t.g.obj(left[0]).kicked, 1));
    t.expect().rules(["603.4"]).contains(0, Zone::Graveyard, "Skizzik").check();
}

// Rules: 603.4, 120.3
// Given: player 0 controls Whirling Dervish ("At the beginning of each end step, if this
// creature dealt damage to an opponent this turn, put a +1/+1 counter on it.").
// When: it attacks player 1 unblocked, and the turn reaches its end step.
// Expect: player 1 is at 19 and the Dervish is 2/2.
#[test]
fn r603_4_whirling_dervish_grows_after_dealing_damage() {
    let mut t = Board::new(2).battlefield(0, &["Whirling Dervish"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let dervish = t.find_in_battlefield("Whirling Dervish");
    t.pass_all();
    for _ in 0..200 {
        if let Some(Decision::Attackers { .. }) = t.g.decision { break; }
        let p = t.g.decision_maker(t.g.priority);
        t.g.act(p, Move::Pass).unwrap();
    }
    t.g.act(0, Move::Attack(vec![(dervish, Target::Player(1))])).unwrap();
    t.to_no_combat(0, Part::End);
    cite!(["120.3"]; assert_eq!(t.g.players[1].life, 19));
    t.expect().rules(["603.4"]).pt("Whirling Dervish", 2, 2).check();
}

// Rules: 608.2c, 702.33d
// Given: player 0 holds Gift of Growth ("Untap target creature. It gets +2/+2 until end of
// turn. If this spell was kicked, that creature gets +4/+4 until end of turn instead.") and
// controls a tapped Grizzly Bears.
// When: player 0 casts it unkicked at the Bears.
// Expect: "it" is the target, not the spell: the Bears untap and are 4/4.
#[test]
fn r608_2c_gift_of_growth_gives_its_target_the_bonus_not_the_spell() {
    let mut t = Board::new(2).hand(0, &["Gift of Growth"]).tapped(0, &["Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{1}{G}");
    t.cast(0, "Gift of Growth", vec![on(0, Zone::Battlefield, "Grizzly Bears")], mana_pool("CG")).unwrap();
    t.resolve();
    t.expect().rules(["608.2c"]).tapped("Grizzly Bears", false).pt("Grizzly Bears", 4, 4).check();
}

// Rules: 702.34a, 712.14, 608.2c
// Given: Esper Origins in player 0's graveyard ("Surveil 2. You gain 2 life. If this spell was
// cast from a graveyard, exile it, then put it onto the battlefield transformed under its
// owner's control with a finality counter on it."; flashback {3}{G}).
// When: player 0 casts it with flashback and it resolves (surveil keeping both cards on top).
// Expect: "it" is this spell: it enters transformed as Summon: Esper Maduin with a finality
// counter, and player 0 gained 2 life.
#[test]
fn r608_2c_esper_origins_cast_from_a_graveyard_enters_transformed() {
    let mut t = Board::new(2).graveyard(0, &["Esper Origins // Summon: Esper Maduin"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let card = t.g.players[0].graveyard[0];
    t.mana(0, "{3}{G}");
    t.g.act(0, paid("CCCG", Move::CastVia(game::announcement::CastRoute::Flashback, Box::new(Move::Cast { card, targets: vec![] })))).unwrap();
    for _ in 0..20 {
        match t.asked() {
            Some((p, Asked::Priority)) if !t.g.stack.is_empty() => { t.g.act(p, Move::Pass).unwrap(); }
            Some((p, Asked::Arrange { cards, .. })) => { t.g.act(p, Move::Choose(Answer::Arrange { top: cards.clone(), away: vec![] })).unwrap(); }
            _ => break,
        }
    }
    let maduin = *t.g.battlefield.iter().find(|o| t.g.obj(**o).chars.name == "Summon: Esper Maduin").expect("transformed on the battlefield");
    cite!(["712.14"]; assert_eq!(t.g.counters(Target::Object(maduin)).get("finality").copied(), Some(1)));
    t.expect().rules(["608.2c"]).life(0, 22).check();
}
