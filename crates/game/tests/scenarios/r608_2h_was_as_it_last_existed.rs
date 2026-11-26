//! "If that land was nonbasic", "if its mana value was 3 or less", "if the creature had power 4
//! or greater": asked of the object named, as it last existed where it was, once it has left
//! (608.2h, 400.7).
use crate::support;
use support::*;

/// Cast the first card of this name in that player's hand at one object, paying this mana.
fn cast_at(t: &mut T, p: usize, name: &str, at: ObjId, cost: &str, pool: &str) {
    let card = *t.g.players[p].hand.iter().find(|o| t.g.obj(**o).chars.name == name).expect("in hand");
    t.mana(p, cost);
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets: vec![vec![Target::Object(at)]] }))).unwrap();
}

// Rules: 608.2h, 400.7, 120.3
// Given: player 1 controls Tundra (a nonbasic Plains Island) and a Plains; player 0 holds two
// Choking Sands ("Destroy target non-Swamp land. If that land was nonbasic, Choking Sands deals
// 2 damage to the land's controller.").
// When: player 0 destroys the Tundra, then the Plains.
// Expect: player 1 is dealt 2 damage once: for the Tundra, not for the Plains.
#[test]
fn r608_2h_choking_sands_asks_the_destroyed_land() {
    let mut t = Board::new(2).hand(0, &["Choking Sands", "Choking Sands"]).battlefield(1, &["Tundra", "Plains"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let tundra = t.find_in_battlefield("Tundra");
    cast_at(&mut t, 0, "Choking Sands", tundra, "{1}{B}{B}", "CBB");
    t.resolve();
    cite!(["608.2h", "400.7"]; assert_eq!(t.g.players[1].life, 18));
    let plains = t.find_in_battlefield("Plains");
    cast_at(&mut t, 0, "Choking Sands", plains, "{1}{B}{B}", "CBB");
    t.resolve();
    t.expect().rules(["608.2h"]).contains(1, Zone::Graveyard, "Plains").check();
    cite!(["608.2h"]; assert_eq!(t.g.players[1].life, 18));
}

// Rules: 608.2h, 701.22
// Given: player 1 controls Hill Giant ({3}{R}) and Grizzly Bears ({1}{G}); player 0 holds two
// Fading Hope ("Return target creature to its owner's hand. If its mana value was 3 or less,
// scry 1.").
// When: player 0 returns the Giant, then the Bears.
// Expect: no scry for the Giant; a scry for the Bears.
#[test]
fn r608_2h_fading_hope_asks_the_returned_creature() {
    let mut t = Board::new(2).hand(0, &["Fading Hope", "Fading Hope"]).battlefield(1, &["Hill Giant", "Grizzly Bears"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let giant = t.find_in_battlefield("Hill Giant");
    cast_at(&mut t, 0, "Fading Hope", giant, "{U}", "U");
    cite!(["608.2h"]; assert!(matches!(t.settle(), Boundary::Priority(_)), "no scry for a mana value of 4"));
    let bears = t.find_in_battlefield("Grizzly Bears");
    cast_at(&mut t, 0, "Fading Hope", bears, "{U}", "U");
    cite!(["608.2h", "701.22"]; assert!(matches!(t.settle(), Boundary::Question(0, _)), "a scry for a mana value of 2"));
}

// Rules: 603.10a, 608.2h
// Given: player 0 controls Anax, Hardened in the Forge ("Whenever Anax or another nontoken
// creature you control dies, create a 1/1 red Satyr creature token with \"This token can't
// block.\" If the creature had power 4 or greater, create two of those tokens instead."), Craw
// Wurm (6/4) and Grizzly Bears; player 1 holds Murder and Doom Blade.
// When: player 1 destroys the Wurm, then the Bears.
// Expect: two Satyrs for the Wurm, one for the Bears.
#[test]
fn r603_10a_anax_asks_the_power_the_creature_had() {
    let mut t = Board::new(2).battlefield(0, &["Anax, Hardened in the Forge", "Craw Wurm", "Grizzly Bears"]).hand(1, &["Murder", "Doom Blade"]).fill(10).build();
    t.to_no_combat(1, Part::PrecombatMain);
    let satyrs = |t: &T| t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Satyr Token").count();
    let wurm = t.find_in_battlefield("Craw Wurm");
    t.mana(1, "{1}{B}{B}").cast(1, "Murder", vec![Tgt::Object(wurm)], mana_pool("CBB")).unwrap();
    t.resolve();
    cite!(["603.10a", "608.2h"]; assert_eq!(satyrs(&t), 2));
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(1, "{1}{B}").cast(1, "Doom Blade", vec![Tgt::Object(bears)], mana_pool("CB")).unwrap();
    t.resolve();
    cite!(["603.10a", "608.2h"]; assert_eq!(satyrs(&t), 3));
}

/// Pass until that player is asked to declare attackers or blockers.
fn until_declare(t: &mut T, blockers: bool) {
    for _ in 0..200 {
        match t.g.decision.clone() {
            Some(Decision::Attackers { .. }) if !blockers => return,
            Some(Decision::Blockers { .. }) if blockers => return,
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(vec![])).unwrap(); }
            _ => { let p = t.g.decision_maker(t.g.priority); t.g.act(p, Move::Pass).unwrap(); }
        }
    }
    panic!("never asked to declare");
}

// Rules: 608.2h, 506.4, 603.10a
// Given: player 1 controls two Guildsworn Prowlers (2/1 deathtouch; "When this creature dies, if
// it wasn't blocking, draw a card."); player 0 controls Hill Giant (3/3) and holds Murder.
// When: the Giant attacks and one Prowler blocks it; both die. Then player 0 murders the other.
// Expect: no card for the blocking Prowler (it was blocking as it last existed, though leaving
// removed it from combat); one card for the murdered one.
#[test]
fn r608_2h_guildsworn_prowler_asks_whether_it_was_blocking() {
    let mut t = Board::new(2).hand(0, &["Murder"]).battlefield(0, &["Hill Giant"]).battlefield(1, &["Guildsworn Prowler", "Guildsworn Prowler"]).fill(10).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let giant = t.find_in_battlefield("Hill Giant");
    let prowlers: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == "Guildsworn Prowler").collect();
    let hand = t.g.players[1].hand.len();
    t.pass_all();
    until_declare(&mut t, false);
    t.g.act(0, Move::Attack(vec![(giant, Target::Player(1))])).unwrap();
    until_declare(&mut t, true);
    t.g.act(1, Move::Block(vec![(prowlers[0], giant)])).unwrap();
    t.to_no_combat(0, Part::PostcombatMain);
    cite!(["510.2", "702.2b"]; assert!(!t.g.battlefield.contains(&giant) && !t.g.battlefield.contains(&prowlers[0])));
    cite!(["608.2h", "506.4"]; assert_eq!(t.g.players[1].hand.len(), hand));
    cast_at(&mut t, 0, "Murder", prowlers[1], "{1}{B}{B}", "CBB");
    t.resolve();
    cite!(["608.2h"]; assert_eq!(t.g.players[1].hand.len(), hand + 1));
}
