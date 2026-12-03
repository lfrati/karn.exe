//! Review of pack tactics (e6dc9e2) past the r508_1_pack_tactics check, on the side that must
//! not change: the total power is of the creatures as they attacked, so a static bonus to
//! attacking creatures counts and a bonus from another attack trigger does not (Adventures in
//! the Forgotten Realms release notes); a Goblin token put onto the battlefield attacking by
//! Battle Cry Goblin was never declared (508.4); and "this combat" is the combat it attacks in,
//! not an earlier one of the turn. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Gnoll Hunter", "Battle Cry Goblin", "Brazen Wolves", "Goblin Oriflamme", "Relentless Assault", "Grizzly Bears", "Hill Giant",
        "Memnite"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Pass until player `p`'s `part` with the stack empty; `p` attacks with these whenever they
/// declare attackers, and no one blocks.
fn to(t: &mut T, p: usize, part: Part, attackers: &[&str]) {
    let attackers: Vec<(ObjId, Target)> = attackers.iter().map(|n| (t.find_in_battlefield(n), Target::Player(1))).collect();
    for _ in 0..3000 {
        if t.g.active == p && t.g.part == part && t.g.stack.is_empty() && matches!(t.g.asked(), Some((_, Asked::Priority))) { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { let with = if player == p { attackers.clone() } else { vec![] }; t.g.act(player, Move::Attack(with)).unwrap(); }
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); }
            _ => { t.g.act(t.g.decision_maker(t.g.priority), Move::Pass).unwrap(); }
        }
    }
    panic!("never reached player {p}'s {part:?}");
}

fn hunter_counters(t: &T) -> u32 { t.g.counters(t.find_in_battlefield("Gnoll Hunter")).get("+1/+1").copied().unwrap_or(0) }

// Rules: 508.1, 603.4
// Given: player 0 controls Gnoll Hunter (2/2: "Pack tactics — Whenever this creature attacks, if
// you attacked with creatures with total power 6 or greater this combat, put a +1/+1 counter on
// this creature."), Grizzly Bears and Memnite; on one board Brazen Wolves (2/3: "Whenever this
// creature attacks, it gets +2/+0 until end of turn.") too, on another Goblin Oriflamme
// ("Attacking creatures you control get +1/+0.").
// When: player 0 attacks with the Hunter, the Wolves and Memnite (2 + 2 + 1 = 5, 7 once the
// Wolves' trigger resolves); on the other board with the Hunter, the Bears and Memnite (5, 8
// as they attack under the Oriflamme).
// Expect: with the Wolves, no counter; with the Oriflamme, one.
#[test]
fn r508_1_pack_tactics_counts_a_static_bonus_but_not_another_attack_trigger() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Gnoll Hunter", "Brazen Wolves", "Memnite"]).build();
    to(&mut t, 0, Part::PostcombatMain, &["Gnoll Hunter", "Brazen Wolves", "Memnite"]);
    cite!(["508.1"]; assert_eq!(t.g.players[1].life, 13, "the Wolves dealt 4"));
    cite!(["508.1", "603.4"]; assert_eq!(hunter_counters(&t), 0));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Gnoll Hunter", "Grizzly Bears", "Memnite", "Goblin Oriflamme"]).build();
    to(&mut t, 0, Part::PostcombatMain, &["Gnoll Hunter", "Grizzly Bears", "Memnite"]);
    cite!(["508.1", "603.4"]; assert_eq!(hunter_counters(&t), 1));
    // 3 + 1 for the Hunter with its counter, 3 for the Bears, 2 for Memnite
    cite!(["508.1"]; assert_eq!(t.g.players[1].life, 11));
}

// Rules: 508.4, 603.4
// Given: player 0 controls Battle Cry Goblin (2/2: "Pack tactics — Whenever this creature
// attacks, if you attacked with creatures with total power 6 or greater this combat, create a
// 1/1 red Goblin creature token that's tapped and attacking."), Hill Giant and Memnite.
// When: player 0 attacks with all three (2 + 3 + 1 = 6); on another board with the Goblin and
// the Giant (5).
// Expect: with 6, one Goblin token attacks too, and player 1 takes 7; with 5, no token, and
// player 1 takes 5.
#[test]
fn r508_4_battle_cry_goblin_makes_one_attacking_token_only_at_six() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Battle Cry Goblin", "Hill Giant", "Memnite"]).build();
    to(&mut t, 0, Part::PostcombatMain, &["Battle Cry Goblin", "Hill Giant", "Memnite"]);
    let tokens = t.g.battlefield.iter().filter(|o| t.g.obj(**o).token()).count();
    cite!(["508.4", "603.4"]; assert_eq!((tokens, t.g.battlefield.len()), (1, 4)));
    cite!(["508.4"]; assert_eq!(t.g.players[1].life, 13));

    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Battle Cry Goblin", "Hill Giant", "Memnite"]).build();
    to(&mut t, 0, Part::PostcombatMain, &["Battle Cry Goblin", "Hill Giant"]);
    cite!(["603.4"]; assert_eq!(t.g.battlefield.len(), 3));
    cite!(["603.4"]; assert_eq!(t.g.players[1].life, 15));
}

// Rules: 508.1, 505.1a
// Given: player 0 controls Gnoll Hunter, Hill Giant and Grizzly Bears and holds Relentless
// Assault ("Untap all creatures that attacked this turn. After this main phase, there is an
// additional combat phase followed by an additional main phase.").
// When: all three attack (7); player 0 casts Relentless Assault; in the additional combat the
// Hunter attacks alone (3 with its counter).
// Expect: one counter from the first combat and none from the second: "this combat" is the
// one it attacks in.
#[test]
fn r508_1_pack_tactics_reads_this_combat_not_an_earlier_one() {
    let mut t = Board::new(2).fill(8).at(Part::PrecombatMain).battlefield(0, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"])
        .hand(0, &["Relentless Assault"]).build();
    to(&mut t, 0, Part::PostcombatMain, &["Gnoll Hunter", "Hill Giant", "Grizzly Bears"]);
    cite!(["508.1"]; assert_eq!(hunter_counters(&t), 1));
    t.mana(0, "{2}{R}{R}").cast(0, "Relentless Assault", vec![], mana_pool("CCRR")).unwrap();
    t.resolve();
    to(&mut t, 0, Part::DeclareBlockers, &["Gnoll Hunter"]);
    to(&mut t, 0, Part::PostcombatMain, &[]);
    cite!(["508.1", "603.4"]; assert_eq!(hunter_counters(&t), 1));
    // 8 in the first combat (the Hunter's counter resolves before damage), 3 in the second
    cite!(["505.1a"]; assert_eq!(t.g.players[1].life, 9));
}
