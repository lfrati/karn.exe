//! Review of "If you control an X and a Y" (83e245d) past
//! r608_2c_you_control_an_artifact_and_an_enchantment: an Urza's Mine that is a copy (Copy
//! Land) counts for the Tower and has the Mine's ability, while an opponent's Mine does not
//! count; the Sanctuary cycle's two thresholds, with one two-colored permanent reaching the
//! higher one (Necra Sanctuary ruling); and the three cards the lane left untested: Okiba
//! Salvage, When We Were Young and Naomi, Pillar of Order, whose trigger checks again as it
//! resolves (its ruling). Every card is read from its Oracle text.
use crate::support::*;
use game::state::Answer;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Urza's Tower", "Urza's Mine", "Urza's Power Plant", "Copy Land", "Ana Sanctuary", "Ceta Sanctuary", "Dega Sanctuary",
        "Necra Sanctuary", "Okiba Salvage", "When We Were Young", "Naomi, Pillar of Order", "Disenchant", "Ornithopter", "Glorious Anthem",
        "Hammer of Purphoros", "Grizzly Bears", "Savannah Lions", "Wind Drake", "Walking Corpse", "Raging Goblin", "Watchwolf",
        "Rakdos Shred-Freak", "Craw Wurm"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Answers every question with the first offered objects, or yes, until priority.
fn settle(t: &mut T, pick: Option<ObjId>) {
    for _ in 0..10 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => {
                let chosen = match pick { Some(o) if among.contains(&o) => vec![o], _ => among[..count.min(among.len())].to_vec() };
                t.answer(p, Answer::Objects(chosen)).unwrap();
            }
            Boundary::Question(p, Asked::OptionalObjects { among, .. } | Asked::Select { among, .. }) => {
                let chosen = match pick { Some(o) if among.contains(&o) => vec![o], _ => vec![among[0]] };
                t.answer(p, Answer::Objects(chosen)).unwrap();
            }
            Boundary::Question(p, other) => panic!("{p} {other:?}"),
            _ => return,
        }
    }
}

fn tap(t: &mut T, land: ObjId) -> u32 {
    let before = t.g.players[0].pool.colorless;
    t.g.act(0, Move::Activate { source: land, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    t.g.players[0].pool.colorless - before
}

// Rules: 608.2c, 707.2, 106.4
// Given: player 0 controls Urza's Tower ("{T}: Add {C}. If you control an Urza's Mine and an
// Urza's Power-Plant, add {C}{C}{C} instead.") and Urza's Power Plant; player 1 controls Urza's
// Mine; player 0 holds Copy Land ("You may have this enchantment enter as a copy of any land on
// the battlefield, except it's an enchantment in addition to its other types.").
// When: they tap the Tower; then cast Copy Land as a copy of player 1's Mine and tap the Tower
// and the copy.
// Expect: one from the Tower before (player 1's Mine is not theirs), three after, and two from
// the copy ("If you control an Urza's Power-Plant and an Urza's Tower, add {C}{C} instead.").
#[test]
fn r608_2c_a_copy_of_urzas_mine_completes_the_tron() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Urza's Tower", "Urza's Power Plant"])
        .battlefield(1, &["Urza's Mine"]).hand(0, &["Copy Land"]).build();
    let (tower, mine) = (t.find_in_battlefield("Urza's Tower"), t.find_in_battlefield("Urza's Mine"));
    cite!(["608.2c"]; case: "an opponent's Mine"; assert_eq!(tap(&mut t.clone(), tower), 1));
    t.mana(0, "{2}{U}").cast(0, "Copy Land", vec![], mana_pool("{2}{U}")).unwrap();
    settle(&mut t, Some(mine));
    let copy = *t.g.battlefield.iter().find(|o| **o != mine && t.g.obj(**o).chars.name == "Urza's Mine").expect("Copy Land is a Mine");
    cite!(["707.2"]; assert_eq!(t.g.obj(copy).controller, 0));
    cite!(["608.2c", "106.4"]; case: "the Tower"; assert_eq!(tap(&mut t, tower), 3));
    cite!(["707.2", "106.4"]; case: "the copy"; assert_eq!(tap(&mut t, copy), 2));
}

/// Player 0 controls `sanctuary` and `ours`; player 1 controls Craw Wurm (6/4). The game at
/// player 0's next upkeep, after the trigger (if any) resolved with these targets.
fn upkeep(sanctuary: &str, ours: &[&str], targets: fn(&T) -> Vec<Vec<Target>>) -> T {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &[sanctuary]).battlefield(0, ours)
        .battlefield(1, &["Craw Wurm"]).build();
    let turn = t.g.turn;
    for _ in 0..300 {
        if t.g.turn != turn && t.g.active == 0 && t.g.part == Part::Upkeep { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => t.g.act(player, Move::Attack(vec![])).unwrap(),
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    assert_eq!((t.g.active, t.g.part), (0, Part::Upkeep));
    if matches!(t.g.decision, Some(Decision::Targets { .. })) {
        let chosen = targets(&t);
        t.g.act(0, Move::ChooseTargets(chosen)).unwrap();
    }
    settle(&mut t, None);
    t
}
fn no_targets(_: &T) -> Vec<Vec<Target>> { vec![] }
fn the_wurm(t: &T) -> Vec<Vec<Target>> { vec![vec![Target::Object(t.find_in_battlefield("Craw Wurm"))]] }
fn player_1(_: &T) -> Vec<Vec<Target>> { vec![vec![Target::Player(1)]] }

// Rules: 608.2c, 603.4
// Given: player 0 controls Dega Sanctuary ("At the beginning of your upkeep, if you control a
// black or red permanent, you gain 2 life. If you control a black permanent and a red
// permanent, you gain 4 life instead.") with nothing, Walking Corpse (black), Walking Corpse
// and Raging Goblin (red), or Rakdos Shred-Freak (black and red).
// When: their upkeep begins.
// Expect: 20, 22, 24 and 24 life ("You can gain 2 or 4 life, but never 6").
#[test]
fn r608_2c_dega_sanctuary_gains_2_or_4_and_one_permanent_can_be_both() {
    let life = |ours: &[&str]| upkeep("Dega Sanctuary", ours, no_targets).g.players[0].life;
    cite!(["603.4"]; case: "neither"; assert_eq!(life(&[]), 20));
    cite!(["608.2c"]; case: "black"; assert_eq!(life(&["Walking Corpse"]), 22));
    cite!(["608.2c"]; case: "black and red"; assert_eq!(life(&["Walking Corpse", "Raging Goblin"]), 24));
    cite!(["608.2c"]; case: "one black and red permanent"; assert_eq!(life(&["Rakdos Shred-Freak"]), 24));
}

// Rules: 608.2c
// Given: player 0 controls Necra Sanctuary ("... if you control a green or white permanent,
// target player loses 1 life. If you control a green permanent and a white permanent, that
// player loses 3 life instead."), Ana Sanctuary ("... if you control a blue or black permanent,
// target creature gets +1/+1 until end of turn. If you control a blue permanent and a black
// permanent, that creature gets +5/+5 until end of turn instead.") or Ceta Sanctuary ("... if
// you control a red or green permanent, draw a card, then discard a card. If you control a red
// permanent and a green permanent, instead draw two cards, then discard a card.").
// When: their upkeep begins, Necra targeting player 1 and Ana the Wurm.
// Expect: Necra: 1 life with Grizzly Bears, 3 with Watchwolf (green and white: its ruling), never
// 4; Ana: the Wurm is 7 with Wind Drake, 11 with the Drake and Walking Corpse, never 12; Ceta: one
// card drawn and one discarded with the Bears, two and one with the Bears and Raging Goblin.
#[test]
fn r608_2c_necra_ana_and_ceta_sanctuaries_reach_one_threshold_or_the_other() {
    let lost = |ours: &[&str]| 20 - upkeep("Necra Sanctuary", ours, player_1).g.players[1].life;
    cite!(["608.2c"]; case: "Necra, green"; assert_eq!(lost(&["Grizzly Bears"]), 1));
    cite!(["608.2c"]; case: "Necra, green and white"; assert_eq!(lost(&["Grizzly Bears", "Savannah Lions"]), 3));
    cite!(["608.2c"]; case: "Necra, one green and white permanent"; assert_eq!(lost(&["Watchwolf"]), 3));
    let power = |ours: &[&str]| { let t = upkeep("Ana Sanctuary", ours, the_wurm); t.g.power(t.find_in_battlefield("Craw Wurm")) };
    cite!(["608.2c"]; case: "Ana, blue"; assert_eq!(power(&["Wind Drake"]), Some(7)));
    cite!(["608.2c"]; case: "Ana, blue and black"; assert_eq!(power(&["Wind Drake", "Walking Corpse"]), Some(11)));
    let cards = |ours: &[&str]| { let t = upkeep("Ceta Sanctuary", ours, no_targets); (t.g.players[0].hand.len(), t.g.players[0].graveyard.len()) };
    cite!(["608.2c"]; case: "Ceta, green"; assert_eq!(cards(&["Grizzly Bears"]), (0, 1)));
    cite!(["608.2c"]; case: "Ceta, red and green"; assert_eq!(cards(&["Grizzly Bears", "Raging Goblin"]), (1, 1)));
}

// Rules: 608.2c, 122.1
// Given: player 0 has Grizzly Bears in their graveyard and Okiba Salvage ("Return target
// creature or Vehicle card from your graveyard to the battlefield. Then put two +1/+1 counters
// on that permanent if you control an artifact and an enchantment.") in hand, and controls
// Hammer of Purphoros (an artifact enchantment), or Ornithopter alone.
// When: they cast it targeting the Bears.
// Expect: the Bears return with two +1/+1 counters with the Hammer, with none with the
// Ornithopter alone.
#[test]
fn r608_2c_okiba_salvage_adds_counters_only_with_an_artifact_and_an_enchantment() {
    let salvage = |ours: &[&str]| {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, ours).graveyard(0, &["Grizzly Bears"]).hand(0, &["Okiba Salvage"]).build();
        let bears = t.find_in(0, Zone::Graveyard, "Grizzly Bears");
        t.mana(0, "{4}{B}").cast(0, "Okiba Salvage", vec![Tgt::Object(bears)], mana_pool("{4}{B}")).unwrap();
        t.resolve();
        let bears = t.find_in_battlefield("Grizzly Bears");
        t.g.obj(bears).counters.get("+1/+1").copied().unwrap_or(0)
    };
    cite!(["608.2c", "122.1"]; case: "an artifact enchantment"; assert_eq!(salvage(&["Hammer of Purphoros"]), 2));
    cite!(["608.2c"]; case: "an artifact alone"; assert_eq!(salvage(&["Ornithopter"]), 0));
}

// Rules: 608.2c, 601.2c
// Given: player 0 controls Grizzly Bears and Savannah Lions with Ornithopter and Glorious
// Anthem, or Ornithopter alone, and holds When We Were Young ("Up to two target creatures each
// get +2/+2 until end of turn. If you control an artifact and an enchantment, those creatures
// also gain lifelink until end of turn.").
// When: they cast it targeting both.
// Expect: each gets +2/+2 either way; lifelink only with the artifact and the enchantment, and
// only on the targets, not on the Ornithopter (its ruling: "those creatures" are the targets).
#[test]
fn r608_2c_when_we_were_young_gives_lifelink_only_with_both() {
    let young = |ours: &[&str]| {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Grizzly Bears", "Savannah Lions"]).battlefield(0, ours)
            .hand(0, &["When We Were Young"]).build();
        let (bears, lions, thopter) = (t.find_in_battlefield("Grizzly Bears"), t.find_in_battlefield("Savannah Lions"), t.find_in_battlefield("Ornithopter"));
        let card = t.find_in(0, Zone::Hand, "When We Were Young");
        t.mana(0, "{3}{W}");
        t.g.act(0, Move::Paying(mana_pool("{3}{W}"), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(bears), Target::Object(lions)]] }))).unwrap();
        t.resolve();
        (t.g.power(bears), t.g.has(bears, "Lifelink"), t.g.has(lions, "Lifelink"), t.g.has(thopter, "Lifelink"))
    };
    cite!(["608.2c"]; case: "both"; assert_eq!(young(&["Ornithopter", "Glorious Anthem"]), (Some(5), true, true, false)));
    cite!(["608.2c"]; case: "an artifact alone"; assert_eq!(young(&["Ornithopter"]), (Some(4), false, false, false)));
}

fn samurai(t: &T) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).token()).count() }

// Rules: 603.4, 608.2c
// Given: player 0 holds Naomi, Pillar of Order ("Whenever Naomi enters or attacks, if you
// control an artifact and an enchantment, create a 2/2 white Samurai creature token with
// vigilance.") and controls Ornithopter with Glorious Anthem, or Ornithopter alone.
// When: they cast her; on another board, with her trigger on the stack, they cast Disenchant
// at the Anthem; on another, Naomi attacks.
// Expect: one Samurai with both, none with the Ornithopter alone, none once the Anthem is
// destroyed before the trigger resolves (its ruling: "it will check again as it tries to
// resolve"), and one when she attacks.
#[test]
fn r603_4_naomi_checks_on_entering_attacking_and_resolving() {
    let cast = |ours: &[&str]| {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, ours).hand(0, &["Naomi, Pillar of Order", "Disenchant"]).build();
        t.mana(0, "{3}{W}{B}").cast(0, "Naomi, Pillar of Order", vec![], mana_pool("{3}{W}{B}")).unwrap();
        t.g.act(0, Move::Pass).unwrap();
        t.g.act(1, Move::Pass).unwrap();
        t
    };
    let mut t = cast(&["Ornithopter", "Glorious Anthem"]);
    let mut destroyed = t.clone();
    t.resolve();
    cite!(["603.4"]; case: "both"; assert_eq!(samurai(&t), 1));
    let t = cast(&["Ornithopter"]);
    cite!(["603.4"]; case: "an artifact alone"; assert!(t.g.stack.is_empty()));
    assert_eq!(samurai(&t), 0);

    cite!(["603.4"]; assert_eq!(destroyed.g.stack.len(), 1));
    let anthem = destroyed.find_in_battlefield("Glorious Anthem");
    destroyed.mana(0, "{1}{W}").cast(0, "Disenchant", vec![Tgt::Object(anthem)], mana_pool("{1}{W}")).unwrap();
    destroyed.resolve();
    cite!(["603.4", "608.2c"]; case: "the Anthem destroyed"; assert_eq!(samurai(&destroyed), 0));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Naomi, Pillar of Order", "Ornithopter", "Glorious Anthem"]).build();
    let naomi = t.find_in_battlefield("Naomi, Pillar of Order");
    for _ in 0..20 {
        match t.g.decision.clone() {
            Some(Decision::Attackers { player: 0 }) => { t.g.act(0, Move::Attack(vec![(naomi, Target::Player(1))])).unwrap(); break; }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    t.resolve();
    cite!(["603.4"]; case: "attacks"; assert_eq!(samurai(&t), 1));
}
