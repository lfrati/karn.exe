//! Review of "a spell that targets" (72c5963): heroic triggers once for a spell that targets its
//! creature more than once, for an Aura spell, and not for a copy that is not cast (the heroic
//! rulings); "those creatures" are only the targets the description matches (115.9b); a cost
//! increase for spells that target a creature applies once (Icefall Regent's ruling); and a
//! spell whose target has left the battlefield no longer targets it (115.9b), so Hindering Light
//! aimed at it is countered on resolution. Every card is read from its Oracle text.
use crate::support::*;
use game::legal::Asked;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Akroan Crusader", "Seeds of Strength", "Rancor", "Titanic Growth", "Twincast", "Storm, Windrider", "Arc Lightning",
        "Icefall Regent", "Hindering Light", "Murder", "Unsummon", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn soldiers(t: &T) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Soldier Token").count() }

/// Cast the first card of this name in that player's hand at these targets, paying this mana.
fn cast(t: &mut T, p: usize, name: &str, targets: Vec<Vec<Target>>, cost: &str, pool: &str) -> Result<(), String> {
    let card = t.find_in(p, Zone::Hand, name);
    t.mana(p, cost);
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets }))).map(|_| ())
}

// Rules: 115.9b, 603.2
// Given: player 0 controls Akroan Crusader ("Heroic — Whenever you cast a spell that targets this
// creature, create a 1/1 red Soldier creature token with haste.") and Grizzly Bears.
// When: player 0 casts Seeds of Strength (three "Target creature gets +1/+1 until end of turn.")
// at the Crusader three times; or at the Crusader once and the Bears twice.
// Expect: one Soldier each time (its ruling: once per spell).
#[test]
fn r115_9b_heroic_triggers_once_for_a_spell_that_targets_its_creature_more_than_once() {
    for twice_bears in [false, true] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Seeds of Strength"]).battlefield(0, &["Akroan Crusader", "Grizzly Bears"]).build();
        let (crusader, bears) = (t.find_in_battlefield("Akroan Crusader"), t.find_in_battlefield("Grizzly Bears"));
        let other = if twice_bears { bears } else { crusader };
        let targets = vec![vec![Target::Object(crusader)], vec![Target::Object(other)], vec![Target::Object(other)]];
        cast(&mut t, 0, "Seeds of Strength", targets, "{G}{W}", "GW").unwrap();
        cite!(["603.2"]; case: format!("bears twice {twice_bears}"); assert_eq!(t.g.stack.len(), 2));
        t.resolve();
        t.resolve();
        cite!(["115.9b"]; case: format!("bears twice {twice_bears}"); assert_eq!(soldiers(&t), 1));
        assert_eq!(t.g.power(crusader), Some(if twice_bears { 2 } else { 4 }));
    }
}

// Rules: 303.4a, 115.9b
// Given: player 0 controls Akroan Crusader.
// When: player 0 casts Rancor (an Aura: "Enchant creature") at it.
// Expect: an Aura spell targets what it will enchant: one Soldier.
#[test]
fn r303_4a_an_aura_spell_triggers_heroic() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Rancor"]).battlefield(0, &["Akroan Crusader"]).build();
    let crusader = t.find_in_battlefield("Akroan Crusader");
    cast(&mut t, 0, "Rancor", vec![vec![Target::Object(crusader)]], "{G}", "G").unwrap();
    t.resolve();
    t.resolve();
    cite!(["303.4a", "115.9b"]; assert_eq!(soldiers(&t), 1));
}

// Rules: 707.10, 603.2
// Given: player 0 controls Akroan Crusader and Grizzly Bears; they hold Titanic Growth and
// Twincast ("Copy target instant or sorcery spell. You may choose new targets for the copy.").
// When: player 0 casts Titanic Growth at the Bears, then Twincast at it, the copy retargeted at
// the Crusader.
// Expect: the copy is not cast: no Soldier (its ruling); the Crusader gets +4/+4.
#[test]
fn r707_10_a_copy_that_is_not_cast_does_not_trigger_heroic() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Titanic Growth", "Twincast"]).battlefield(0, &["Akroan Crusader", "Grizzly Bears"]).build();
    let (crusader, bears) = (t.find_in_battlefield("Akroan Crusader"), t.find_in_battlefield("Grizzly Bears"));
    cast(&mut t, 0, "Titanic Growth", vec![vec![Target::Object(bears)]], "{1}{G}", "CG").unwrap();
    let growth = t.g.stack[0];
    cast(&mut t, 0, "Twincast", vec![vec![Target::Object(growth)]], "{U}{U}", "UU").unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, Move::Pass).unwrap();
    let Some((0, Asked::Retarget { .. })) = t.asked() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::Choose(Answer::Targets(vec![vec![Target::Object(crusader)]]))).unwrap();
    while !t.g.stack.is_empty() { t.pass_all(); }
    cite!(["707.10", "603.2"]; assert_eq!(soldiers(&t), 0));
    cite!(["707.10"]; assert_eq!(t.g.power(crusader), Some(5)));
}

// Rules: 115.9b, 603.2
// Given: player 0 controls Storm, Windrider ("Whenever you cast a spell that targets one or more
// creatures, those creatures gain flying until end of turn.") and player 1 Hill Giant.
// When: player 0 casts Arc Lightning ("deals 3 damage divided as you choose among one, two, or
// three targets") at the Giant (1) and player 1 (2).
// Expect: the Giant gains flying; player 1 is dealt 2.
#[test]
fn r115_9b_those_creatures_are_only_the_creature_targets() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Arc Lightning"]).battlefield(0, &["Storm, Windrider"]).battlefield(1, &["Hill Giant"]).build();
    let giant = t.find_in_battlefield("Hill Giant");
    let card = t.find_in(0, Zone::Hand, "Arc Lightning");
    t.mana(0, "{2}{R}");
    let cast = Move::WithDivision(vec![vec![1, 2]], Box::new(paid("CCR", Move::Cast { card, targets: vec![vec![Target::Object(giant), Target::Player(1)]] })));
    t.g.act(0, cast).unwrap();
    cite!(["603.2"]; assert_eq!(t.g.stack.len(), 2));
    t.resolve();
    t.resolve();
    cite!(["115.9b"]; assert!(t.g.has(giant, "Flying")));
    assert_eq!((t.g.obj(giant).damage, t.g.players[1].life), (1, 18));
}

// Rules: 601.2f, 115.9b
// Given: player 1 controls Icefall Regent ("Spells your opponents cast that target this creature
// cost {2} more to cast.").
// When: player 0 casts Seeds of Strength at the Regent twice and at Hill Giant, paying {G}{W};
// then paying {2}{G}{W}.
// Expect: it costs {2}{G}{W}, {2} more once however often it targets the Regent (its ruling):
// {G}{W} is refused, {2}{G}{W} pays it.
#[test]
fn r601_2f_icefall_regent_raises_the_cost_once_for_a_spell_that_targets_it_twice() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Seeds of Strength"]).battlefield(1, &["Icefall Regent", "Hill Giant"]).build();
    let (regent, giant) = (t.find_in_battlefield("Icefall Regent"), t.find_in_battlefield("Hill Giant"));
    let targets = vec![vec![Target::Object(regent)], vec![Target::Object(regent)], vec![Target::Object(giant)]];
    let before = t.g.clone();
    cite!(["601.2f"]; refused("does not pay that cost"): cast(&mut t, 0, "Seeds of Strength", targets.clone(), "{G}{W}", "GW"));
    t.g = before;
    cite!(["601.2f"]; ok: cast(&mut t, 0, "Seeds of Strength", targets, "{2}{G}{W}", "CCGW"));
}

// Rules: 115.9b, 608.2b
// Given: player 1 controls Grizzly Bears and holds Hindering Light ("Counter target spell that
// targets you or a permanent you control. Draw a card."); player 0 holds Murder and Unsummon.
// When: player 0 casts Murder at the Bears; player 1 casts Hindering Light at the Murder; player 0
// responds with Unsummon at the Bears.
// Expect: once the Bears have left the battlefield, the Murder no longer targets them (115.9b:
// the target is ignored), so Hindering Light's target is illegal and it doesn't resolve: player 1
// draws no card (Siren Stormtamer's ruling); the Murder doesn't resolve either.
#[test]
fn r115_9b_a_spell_whose_target_left_no_longer_targets_it() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Murder", "Unsummon"]).battlefield(1, &["Grizzly Bears"]).hand(1, &["Hindering Light"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast(&mut t, 0, "Murder", vec![vec![Target::Object(bears)]], "{1}{B}{B}", "CBB").unwrap();
    let murder = t.g.stack[0];
    t.g.act(0, Move::Pass).unwrap();
    cast(&mut t, 1, "Hindering Light", vec![vec![Target::Object(murder)]], "{W}{U}", "WU").unwrap();
    t.g.act(1, Move::Pass).unwrap();
    cast(&mut t, 0, "Unsummon", vec![vec![Target::Object(bears)]], "{U}", "U").unwrap();
    let hand = t.g.players[1].hand.len();
    while !t.g.stack.is_empty() { t.pass_all(); }
    t.expect().rules(["608.2b"]).contains(1, Zone::Hand, "Grizzly Bears").contains(0, Zone::Graveyard, "Murder").check();
    cite!(["115.9b", "608.2b"]; assert_eq!(t.g.players[1].hand.len(), hand + 1, "the Bears returned, no card drawn"));
}
