//! Ten more cards of "past conditions and devotion" (6864a57) that no test named: devotion
//! counted for tokens, a cost, mana, cards drawn, a payment and damage, only of the player's own
//! permanents and with the card itself once it is one (700.5); and a condition in the past tense
//! read as the object last existed (608.2h): a land's supertype, whether a creature was
//! attacking, a sacrificed creature's toughness and a dead creature's power, each as a pump
//! left them. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Abhorrent Overlord", "Daybreak Chimera", "Karametra's Acolyte", "Sanguimancy", "Thassa's Rebuff", "Skyreaping", "Molten Rain", "Prophesied End",
        "Witch's Oven", "Deathknell Berserker", "Typhoid Rats", "Savannah Lions", "Llanowar Elves", "Wind Drake", "Serra Angel", "Tundra", "Murder", "Giant Growth"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn drive(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::Discard { among, count }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
fn count(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with(name) && t.g.controller(**o) == p).count() }

// Rules: 700.5
// Given: player 0 controls Typhoid Rats ({B}); player 1 controls Typhoid Rats; player 0 holds
// Abhorrent Overlord ({5}{B}{B}).
// When: it enters.
// Expect: devotion to black 3, the Overlord's own two and player 0's Rats, not player 1's: three
// Harpies.
#[test]
fn r700_5_abhorrent_overlord_counts_itself_and_only_its_controllers_permanents() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Typhoid Rats"]).battlefield(1, &["Typhoid Rats"]).hand(0, &["Abhorrent Overlord"]).build();
    t.mana(0, "{5}{B}{B}").cast(0, "Abhorrent Overlord", vec![], mana_pool("CCCCCBB")).unwrap();
    drive(&mut t);
    cite!(["700.5"]; assert_eq!(count(&t, 0, "Harpy"), 3));
}

// Rules: 700.5, 601.2f
// Given: player 0 controls two Savannah Lions ({W} each) and holds Daybreak Chimera ({3}{W}{W},
// "costs {X} less to cast, where X is your devotion to white").
// When: player 0 casts it.
// Expect: devotion 2, not counting the Chimera, not a permanent yet: it costs {1}{W}{W}; {W}{W}
// alone is refused.
#[test]
fn r601_2f_daybreak_chimera_costs_less_by_devotion_on_the_battlefield() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Savannah Lions", "Savannah Lions"]).hand(0, &["Daybreak Chimera"]).build();
    let chimera = t.find_in(0, Zone::Hand, "Daybreak Chimera");
    t.mana(0, "{W}{W}");
    cite!(["601.2f"]; refused("does not pay that cost"): t.g.clone().act(0, paid("WW", Move::Cast { card: chimera, targets: vec![] })));
    t.mana(0, "{1}");
    cite!(["700.5", "601.2f"]; ok: t.g.act(0, paid("CWW", Move::Cast { card: chimera, targets: vec![] })));
    drive(&mut t);
    assert_eq!(count(&t, 0, "Daybreak Chimera"), 1);
}

// Rules: 700.5, 106.1
// Given: player 0 controls Karametra's Acolyte ({3}{G}) and Llanowar Elves ({G}).
// When: player 0 taps the Acolyte for mana.
// Expect: devotion to green 2: {G}{G} in the pool.
#[test]
fn r700_5_karametras_acolyte_adds_its_devotion_in_green() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Karametra's Acolyte", "Llanowar Elves"]).build();
    let acolyte = t.find_in_battlefield("Karametra's Acolyte");
    t.g.act(0, Move::Activate { source: acolyte, ability: 0, targets: vec![], paying: vec![] }).unwrap();
    drive(&mut t);
    cite!(["700.5", "106.1"]; assert_eq!(t.g.players[0].pool, mana_pool("GG")));
}

// Rules: 700.5, 120.3
// Given: player 0 controls Typhoid Rats ({B}) and Vampire Nighthawk ({1}{B}{B}) and holds
// Sanguimancy ({4}{B}).
// When: player 0 casts it.
// Expect: devotion to black 3, the spell itself not a permanent: three cards drawn, 3 life lost.
#[test]
fn r700_5_sanguimancy_draws_and_loses_by_devotion() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Typhoid Rats", "Vampire Nighthawk"]).hand(0, &["Sanguimancy"]).build();
    t.mana(0, "{4}{B}").cast(0, "Sanguimancy", vec![], mana_pool("CCCCB")).unwrap();
    drive(&mut t);
    cite!(["700.5"]; assert_eq!((t.g.players[0].hand.len(), t.g.players[0].life), (3, 17)));
}

// Rules: 700.5, 118.12
// Given: player 0 controls two Wind Drakes ({2}{U} each) and holds Thassa's Rebuff; player 1 holds
// two Shocks.
// When: player 1 Shocks player 0 with {R}{C} in the pool; player 0 casts Thassa's Rebuff at it.
// Expect: devotion to blue 2, and player 1 can't pay {2} with {C}: the Shock is countered.
// Asked again for the second Shock with {C}{C}, player 1 pays and it resolves.
#[test]
fn r118_12_thassas_rebuff_asks_its_devotion_in_mana() {
    for (extra, life) in [("{C}", 20), ("{C}{C}", 18)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Wind Drake", "Wind Drake"]).hand(0, &["Thassa's Rebuff"]).hand(1, &["Shock"]).build();
        t.mana(1, &format!("{{R}}{extra}")).cast(1, "Shock", vec![Tgt::Player(0)], mana_pool("R")).unwrap();
        t.g.act(1, Move::Pass).unwrap();
        let shock = *t.g.stack.last().unwrap();
        t.mana(0, "{1}{U}").cast(0, "Thassa's Rebuff", vec![Tgt::Object(shock)], mana_pool("CU")).unwrap();
        for _ in 0..10 {
            match t.settle() {
                Boundary::Question(1, Asked::Pay { cost, .. }) => {
                    cite!(["700.5"]; assert_eq!(cost.0, vec![ir::mana::ManaSymbol::Generic(2)]));
                    let pay = Move::Choose(Answer::Pay { plan: vec![], with: Some(mana_pool("CC")), tapped: vec![] });
                    if extra == "{C}{C}" { t.g.act(1, pay).unwrap(); } else {
                        refused(t.g.clone().act(1, pay.clone()), "not in your mana pool");
                        t.g.act(1, Move::Choose(Answer::No)).unwrap();
                    }
                }
                Boundary::Priority(_) => break,
                other => panic!("{other:?}"),
            }
        }
        cite!(["118.12", "701.6"]; case: extra; assert_eq!(t.g.players[0].life, life));
    }
}

// Rules: 700.5, 702.9
// Given: player 0 controls Llanowar Elves ({G}) and Craw Wurm ({4}{G}{G}) and holds Skyreaping;
// player 1 controls Wind Drake (2/2, flying), Serra Angel (4/4, flying) and Grizzly Bears.
// When: player 0 casts Skyreaping.
// Expect: devotion to green 3 to each creature with flying: the Drake dies, the Angel is dealt 3;
// the Bears and player 0's creatures are untouched.
#[test]
fn r700_5_skyreaping_deals_devotion_to_each_flyer() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Llanowar Elves", "Craw Wurm"]).battlefield(1, &["Wind Drake", "Serra Angel", "Grizzly Bears"])
        .hand(0, &["Skyreaping"]).build();
    let (angel, bears) = (t.find_in_battlefield("Serra Angel"), t.find_in_battlefield("Grizzly Bears"));
    t.mana(0, "{1}{G}").cast(0, "Skyreaping", vec![], mana_pool("CG")).unwrap();
    drive(&mut t);
    cite!(["700.5", "702.9"]; assert_eq!((count(&t, 1, "Wind Drake"), t.g.obj(angel).damage, t.g.obj(bears).damage), (0, 3, 0)));
    assert!(t.g.battlefield.iter().filter(|o| t.g.controller(**o) == 0).all(|o| t.g.obj(*o).damage == 0));
}

// Rules: 608.2h, 205.4
// Given: player 1 controls Tundra (nonbasic) and Mountain (basic); player 0 holds two Molten Rains.
// When: player 0 destroys the Mountain, then the Tundra.
// Expect: the basic Mountain: no damage; the Tundra, nonbasic as it last existed: 2 to player 1.
#[test]
fn r608_2h_molten_rain_reads_the_destroyed_lands_supertype() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Mountain", "Tundra"]).hand(0, &["Molten Rain", "Molten Rain"]).build();
    for (land, life) in [("Mountain", 20), ("Tundra", 18)] {
        let on = t.find_in_battlefield(land);
        let card = *t.g.players[0].hand.first().unwrap();
        t.mana(0, "{1}{R}{R}");
        t.g.act(0, paid("CRR", Move::Cast { card, targets: vec![vec![Target::Object(on)]] })).unwrap();
        drive(&mut t);
        cite!(["608.2h"]; case: land; assert_eq!(t.g.players[1].life, life));
    }
}

// Rules: 608.2h, 506.4
// Given: player 0 controls Grizzly Bears and holds two Prophesied Ends; player 1 controls Grizzly
// Bears.
// When: player 0 destroys player 1's Bears in the main phase; then attacks with their own Bears
// and destroys it after blockers are declared.
// Expect: player 1's Bears weren't attacking: player 1 draws one. Player 0's were attacking as they
// last existed: player 0 draws none.
#[test]
fn r608_2h_prophesied_end_reads_whether_it_was_attacking() {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Grizzly Bears"]).battlefield(1, &["Grizzly Bears"]).hand(0, &["Prophesied End", "Prophesied End"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (ours, theirs) = (t.g.battlefield.iter().copied().find(|o| t.g.controller(*o) == 0).unwrap(), t.g.battlefield.iter().copied().find(|o| t.g.controller(*o) == 1).unwrap());
    let end = |t: &mut T, on: ObjId| {
        let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == "Prophesied End").unwrap();
        t.mana(0, "{1}{W}");
        t.g.act(0, paid("CW", Move::Cast { card, targets: vec![vec![Target::Object(on)]] })).unwrap();
        drive(t);
    };
    let hand = t.g.players[1].hand.len();
    end(&mut t, theirs);
    cite!(["608.2h"]; assert_eq!(t.g.players[1].hand.len(), hand + 1));
    t.pass_all();
    let mut cast = false;
    for _ in 0..200 {
        if t.g.part == Part::PostcombatMain { break; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![(ours, Target::Player(1))])).unwrap(); }
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((0, Asked::Priority)) if t.g.part == Part::DeclareBlockers && !cast => {
                    cast = true;
                    let hand = t.g.players[0].hand.len();
                    end(&mut t, ours);
                    cite!(["608.2h", "506.4"]; assert_eq!(t.g.players[0].hand.len(), hand - 1));
                }
                Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                other => panic!("unexpected {other:?}"),
            },
        }
    }
    assert!(cast);
    t.expect().rules(["608.2h"]).life(1, 20).zone(0, Zone::Graveyard, &["Grizzly Bears", "Prophesied End", "Prophesied End"]).check();
}

// Rules: 608.2h, 701.21a
// Given: player 0 controls Witch's Oven, Hill Giant (3/3) and Grizzly Bears, and holds Giant
// Growth.
// When: player 0 sacrifices the Giant to the Oven; next turn the Bears, given +3/+3.
// Expect: toughness 3: one Food. The Bears' toughness as they last existed, 5: two Foods.
#[test]
fn r608_2h_witchs_oven_reads_the_sacrificed_creatures_toughness() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Witch's Oven", "Hill Giant", "Grizzly Bears"]).hand(0, &["Giant Growth"]).build();
    let (oven, giant, bears) = (t.find_in_battlefield("Witch's Oven"), t.find_in_battlefield("Hill Giant"), t.find_in_battlefield("Grizzly Bears"));
    t.g.act(0, Move::Activate { source: oven, ability: 0, targets: vec![], paying: vec![vec![giant]] }).unwrap();
    drive(&mut t);
    cite!(["608.2h"]; assert_eq!(count(&t, 0, "Food"), 1));
    t.to_no_combat(1, Part::PrecombatMain);
    t.to_no_combat(0, Part::PrecombatMain);
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(bears)], mana_pool("G")).unwrap();
    drive(&mut t);
    t.g.act(0, Move::Activate { source: oven, ability: 0, targets: vec![], paying: vec![vec![bears]] }).unwrap();
    drive(&mut t);
    cite!(["608.2h"]; assert_eq!(count(&t, 0, "Food"), 3));
}

// Rules: 603.10a, 603.4
// Given: player 0 controls two Deathknell Berserkers (2/2) and holds Giant Growth and two
// Murders.
// When: player 0 destroys one; then gives the other +3/+3 and destroys it.
// Expect: power 2: no Zombie. Power 5 as it last existed: a 2/2 Zombie Berserker.
#[test]
fn r603_10a_deathknell_berserker_reads_its_power_as_it_died() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Deathknell Berserker", "Deathknell Berserker"])
        .hand(0, &["Giant Growth", "Murder", "Murder"]).build();
    let berserkers: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Deathknell Berserker").collect();
    let murder = |t: &mut T, on: ObjId| {
        let card = *t.g.players[0].hand.iter().find(|o| t.g.obj(**o).chars.name == "Murder").unwrap();
        t.mana(0, "{1}{B}{B}");
        t.g.act(0, paid("CBB", Move::Cast { card, targets: vec![vec![Target::Object(on)]] })).unwrap();
        drive(t);
    };
    murder(&mut t, berserkers[0]);
    cite!(["603.4"]; assert_eq!(count(&t, 0, "Zombie Berserker"), 0));
    t.mana(0, "{G}").cast(0, "Giant Growth", vec![Tgt::Object(berserkers[1])], mana_pool("G")).unwrap();
    drive(&mut t);
    murder(&mut t, berserkers[1]);
    cite!(["603.10a"]; assert_eq!(count(&t, 0, "Zombie Berserker"), 1));
}
