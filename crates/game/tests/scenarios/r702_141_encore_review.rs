//! Review of Encore (5ae00c8) past the r702_141 checks: only as a sorcery; a token whose attack
//! trigger reads the defending player (Coastline Marauders' and Rakshasa Debaser's rulings); and
//! a token sacrificed at the end step dies (701.21a, 700.4). Every card is read from its Oracle
//! text.
use crate::support::*;
use game::legal::Asked;
use ir::Ability;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Coastline Marauders", "Rakshasa Debaser", "Phyrexian Triniform", "Grizzly Bears", "Hill Giant", "Mountain"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Activates the encore of player 0's `name` in their graveyard, paying `mana` with `units`.
fn encore(t: &mut T, name: &str, mana: &str, units: &str) -> Result<(), String> {
    let card = t.find_in(0, Zone::Graveyard, name);
    let ability = t.g.abilities(card).iter().position(|a| matches!(&**a, Ability::Activated { .. })).expect("encore");
    t.mana(0, mana);
    t.g.act(0, paid(units, Move::Activate { source: card, ability, targets: vec![], paying: vec![] }))
}
fn token(t: &T, name: &str) -> ObjId {
    *t.g.battlefield.iter().find(|o| t.g.obj(**o).card.is_none() && t.g.obj(**o).chars.name == name).unwrap_or_else(|| panic!("a {name} token"))
}
/// Passes priority until `done`; any question but priority fails.
fn until(t: &mut T, done: impl Fn(&T) -> bool) {
    for _ in 0..400 {
        if done(t) { return; }
        match t.g.decision {
            Some(Decision::Blockers { player }) => { t.g.act(player, Move::Block(vec![])).unwrap(); continue; }
            _ => {}
        }
        match t.g.asked() {
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("never reached");
}
fn attackers(t: &T) -> bool { matches!(t.g.decision, Some(Decision::Attackers { .. })) }

// Rules: 702.141a, 602.5d, 307.5
// Given: Coastline Marauders (Encore {4}{R}{R}) in player 0's graveyard.
// When: player 0 activates its encore in their beginning of combat step; then in their main phase.
// Expect: "Activate only as a sorcery": refused in combat, done in the main phase.
#[test]
fn r602_5d_encore_only_as_a_sorcery() {
    let mut t = Board::new(2).fill(10).graveyard(0, &["Coastline Marauders"]).build();
    t.to_no_combat(0, Part::BeginningOfCombat);
    cite!(["702.141a", "602.5d"]; refused("that ability is activated only as a sorcery: in a main phase of your own turn with the stack empty"): encore(&mut t, "Coastline Marauders", "{4}{R}{R}", "CCCCRR"));
    let mut t = Board::new(2).fill(10).graveyard(0, &["Coastline Marauders"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    cite!(["702.141a", "602.5d"]; ok: encore(&mut t, "Coastline Marauders", "{4}{R}{R}", "CCCCRR"));
}

// Rules: 702.141a, 508.5
// Given: Coastline Marauders (0/3, trample; "Whenever this creature attacks, it gets +1/+0 until
// end of turn for each land defending player controls.") in player 0's graveyard; player 0
// controls a Mountain, player 1 three.
// When: player 0 encores it and the token attacks player 1, unblocked.
// Expect: the token counts player 1's lands: 3/3; player 1 is at 17.
#[test]
fn r702_141a_a_coastline_marauders_token_counts_the_defending_players_lands() {
    let mut t = Board::new(2).fill(10).graveyard(0, &["Coastline Marauders"]).battlefield(0, &["Mountain"]).battlefield(1, &["Mountain", "Mountain", "Mountain"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    encore(&mut t, "Coastline Marauders", "{4}{R}{R}", "CCCCRR").unwrap();
    t.resolve();
    let marauders = token(&t, "Coastline Marauders");
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(marauders, Target::Player(1))])).unwrap();
    t.resolve();
    cite!(["702.141a", "508.5"]; assert_eq!(t.g.power(marauders), Some(3)));
    until(&mut t, |t| t.g.part == Part::PostcombatMain);
    t.expect().rules(["510.2"]).life(1, 17).check();
}

// Rules: 702.141a, 508.5, 508.4
// Given: Rakshasa Debaser ("Whenever this creature attacks, put target creature card from
// defending player's graveyard onto the battlefield under your control.") and Hill Giant in player
// 0's graveyard; Grizzly Bears in player 1's.
// When: player 0 encores the Debaser and the token attacks player 1.
// Expect: only player 1's Bears is offered; it enters under player 0's control, not attacking.
#[test]
fn r702_141a_a_rakshasa_debaser_token_takes_from_the_defending_players_graveyard() {
    let mut t = Board::new(2).fill(10).graveyard(0, &["Rakshasa Debaser", "Hill Giant"]).graveyard(1, &["Grizzly Bears"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let bears = t.find_in(1, Zone::Graveyard, "Grizzly Bears");
    encore(&mut t, "Rakshasa Debaser", "{6}{B}{B}", "CCCCCCBB").unwrap();
    t.resolve();
    let debaser = token(&t, "Rakshasa Debaser");
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(debaser, Target::Player(1))])).unwrap();
    let Some((0, Asked::Targets { slots, .. })) = t.g.asked() else { panic!("{:?}", t.g.asked()) };
    cite!(["508.5", "115.1"]; assert_eq!(slots[0].among, vec![Target::Object(bears)]));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.resolve();
    let entered = t.find_in_battlefield("Grizzly Bears");
    cite!(["508.5"]; assert_eq!(t.g.controller(entered), 0));
    cite!(["508.4"]; assert_eq!(game::combat::status(&t.g, entered, ir::Status::Attacking), Some(false)));
}

// Rules: 702.141a, 701.21a, 700.4
// Given: Phyrexian Triniform (9/9; "When this creature dies, create three 3/3 colorless Phyrexian
// Golem artifact creature tokens." Encore {12}) in player 0's graveyard.
// When: player 0 encores it, the token attacks player 1 unblocked, and the end step begins.
// Expect: the token is sacrificed, so it dies: three Golems; player 1 is at 11.
#[test]
fn r700_4_an_encore_token_sacrificed_at_the_end_step_dies() {
    let mut t = Board::new(2).fill(10).graveyard(0, &["Phyrexian Triniform"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    encore(&mut t, "Phyrexian Triniform", "{12}", "CCCCCCCCCCCC").unwrap();
    t.resolve();
    let triniform = token(&t, "Phyrexian Triniform");
    until(&mut t, attackers);
    t.g.act(0, Move::Attack(vec![(triniform, Target::Player(1))])).unwrap();
    until(&mut t, |t| t.g.part == Part::End && t.g.stack.is_empty() && t.g.obj(triniform).zone != Zone::Battlefield);
    let golems = t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with("Phyrexian Golem") && t.g.controller(**o) == 0).count();
    cite!(["702.141a", "701.21a", "700.4"]; assert_eq!(golems, 3));
    assert_eq!(t.g.players[1].life, 11);
}
