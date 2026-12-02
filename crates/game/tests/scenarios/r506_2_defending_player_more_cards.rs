//! Ten more cards of "defending player" in descriptions (e9fb3de) that no test named, each in a
//! three-player game where player 0 attacks player 2: the defending player is the one attacked,
//! not any opponent, so player 1's creatures, lands, artifacts and graveyard are left out (506.2,
//! 508.5). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Hellkite Whelp", "Master of Diversion", "Spring Splasher", "Jangling Automaton", "Swathcutter Giant", "Terra Ravager", "Killmonger, Ruthless Usurper",
        "Spectral Force", "Graven Abomination", "Skymark Roc", "Typhoid Rats", "Ornithopter", "Grizzly Bears", "Hill Giant"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's creatures named `attackers` attack player 2 unblocked, through to the second main
/// phase; `targets` answers each target question with the source asked for.
fn attack(t: &mut T, attackers: &[&str], targets: &mut dyn FnMut(&mut T, usize, Option<ObjId>)) {
    let ids: Vec<ObjId> = attackers.iter().map(|n| t.find_in_battlefield(n)).collect();
    for _ in 0..400 {
        if t.g.part == Part::PostcombatMain && t.g.stack.is_empty() { return; }
        match t.g.decision.clone() {
            Some(Decision::Attackers { player }) => { t.g.act(player, Move::Attack(ids.iter().map(|a| (*a, Target::Player(2))).collect())).unwrap(); }
            Some(Decision::Blockers { player }) => t.g.act(player, Move::Block(vec![])).unwrap(),
            _ => match t.asked() {
                Some((p, Asked::Priority)) => t.g.act(p, Move::Pass).unwrap(),
                Some((p, Asked::May)) => { t.answer(p, Answer::Yes).unwrap(); }
                Some((p, Asked::Order(abilities))) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
                Some((p, Asked::Objects { among, count, .. })) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
                Some((p, Asked::OrderCards { cards, .. })) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
                Some((p, Asked::Targets { source, .. })) => targets(t, p, source),
                other => panic!("unexpected {other:?}"),
            },
        }
    }
    panic!("combat did not end");
}
fn no_targets(_: &mut T, p: usize, source: Option<ObjId>) { panic!("player {p} asked targets for {source:?}") }
/// The one `name` player `p` controls.
fn of(t: &T, p: usize, name: &str) -> ObjId {
    let found: Vec<ObjId> = t.g.battlefield.iter().copied().filter(|o| t.g.obj(*o).chars.name == name && t.g.controller(*o) == p).collect();
    assert_eq!(found.len(), 1, "one {name} of player {p}");
    found[0]
}
fn board() -> Board { Board::new(3).fill(5) }
/// Tries the target of player 1 first, refused, then answers with player 2's.
fn players_two(t: &mut T, p: usize, theirs: ObjId, ours: ObjId) {
    cite!(["506.2", "115.1"]; refused("another player"): t.g.clone().act(p, Move::ChooseTargets(vec![vec![Target::Object(theirs)]])));
    t.g.act(p, Move::ChooseTargets(vec![vec![Target::Object(ours)]])).unwrap();
}

// Rules: 506.2, 508.5, 115.1
// Given: player 0 controls Hellkite Whelp, Master of Diversion and Spring Splasher; players 1 and
// 2 each control Hill Giant.
// When: all three attack player 2; each trigger targets a creature.
// Expect: player 1's Giant is never a legal target; player 2's is dealt 1, tapped, and 0/3.
#[test]
fn r506_2_a_trigger_targets_only_the_attacked_players_creatures() {
    let mut t = board().battlefield(0, &["Hellkite Whelp", "Master of Diversion", "Spring Splasher"]).battlefield(1, &["Hill Giant"]).battlefield(2, &["Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (theirs, ours) = (of(&t, 1, "Hill Giant"), of(&t, 2, "Hill Giant"));
    t.pass_all();
    let mut asked = 0;
    attack(&mut t, &["Hellkite Whelp", "Master of Diversion", "Spring Splasher"], &mut |t, p, _| { asked += 1; players_two(t, p, theirs, ours); });
    assert_eq!(asked, 3);
    cite!(["508.5"]; assert_eq!((t.g.obj(ours).damage, t.g.obj(ours).tapped, t.g.power(ours)), (1, true, Some(0))));
    cite!(["508.5"]; assert_eq!((t.g.obj(theirs).damage, t.g.obj(theirs).tapped, t.g.power(theirs)), (0, false, Some(3))));
    t.expect().rules(["506.2"]).life(2, 13).life(1, 20).check();
}

// Rules: 506.2, 508.5
// Given: player 0 controls Jangling Automaton and Swathcutter Giant; players 1 and 2 each control a
// tapped Grizzly Bears and an untapped Hill Giant.
// When: both attack player 2.
// Expect: player 2's Bears untap and each of player 2's creatures is dealt 1; player 1's Bears stay
// tapped and nothing of player 1's or player 0's is damaged.
#[test]
fn r508_5_untap_all_and_damage_each_reach_only_the_attacked_player() {
    let mut t = board().battlefield(0, &["Jangling Automaton", "Swathcutter Giant"]).tapped(1, &["Grizzly Bears"]).tapped(2, &["Grizzly Bears"])
        .battlefield(1, &["Hill Giant"]).battlefield(2, &["Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.pass_all();
    attack(&mut t, &["Jangling Automaton", "Swathcutter Giant"], &mut no_targets);
    let (bears1, bears2, giant1, giant2) = (of(&t, 1, "Grizzly Bears"), of(&t, 2, "Grizzly Bears"), of(&t, 1, "Hill Giant"), of(&t, 2, "Hill Giant"));
    cite!(["508.5"]; assert_eq!((t.g.obj(bears1).tapped, t.g.obj(bears2).tapped), (true, false)));
    cite!(["508.5"]; assert_eq!((t.g.obj(bears1).damage, t.g.obj(bears2).damage, t.g.obj(giant1).damage, t.g.obj(giant2).damage), (0, 1, 0, 1)));
    cite!(["508.5"]; assert_eq!((t.g.obj(of(&t, 0, "Jangling Automaton")).damage, t.g.obj(of(&t, 0, "Swathcutter Giant")).damage), (0, 0)));
    t.expect().rules(["506.2"]).life(2, 12).check();
}

// Rules: 506.2, 508.5
// Given: player 0 controls Terra Ravager (0/4) and Killmonger, Ruthless Usurper (3/3); player 1
// controls four Plains and two Ornithopters, player 2 three Plains and one Ornithopter.
// When: both attack player 2, unblocked.
// Expect: the Ravager +3/+0 and Killmonger +1/+0, counting player 2's: 7 damage, player 2 at 13.
// Killmonger's combat damage makes player 2 sacrifice their Ornithopter, and player 0 gets a
// Treasure; player 1 keeps both of theirs.
#[test]
fn r508_5_counts_read_the_attacked_players_permanents() {
    let mut t = board().battlefield(0, &["Terra Ravager", "Killmonger, Ruthless Usurper"]).battlefield(1, &["Plains", "Plains", "Plains", "Plains", "Ornithopter", "Ornithopter"])
        .battlefield(2, &["Plains", "Plains", "Plains", "Ornithopter"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    t.pass_all();
    attack(&mut t, &["Terra Ravager", "Killmonger, Ruthless Usurper"], &mut no_targets);
    let count = |t: &T, p: usize, name: &str| t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name.starts_with(name) && t.g.controller(**o) == p).count();
    cite!(["508.5"]; assert_eq!((t.g.power(of(&t, 0, "Terra Ravager")), t.g.power(of(&t, 0, "Killmonger, Ruthless Usurper"))), (Some(3), Some(4))));
    cite!(["508.5"]; assert_eq!((count(&t, 1, "Ornithopter"), count(&t, 2, "Ornithopter"), count(&t, 0, "Treasure")), (2, 0, 1)));
    t.expect().rules(["506.2"]).life(2, 13).life(1, 20).check();
}

// Rules: 506.2, 603.4, 502.3
// Given: player 0 controls Spectral Force ("Whenever this creature attacks, if defending player
// controls no black permanents, it doesn't untap during your next untap step."); player 1 controls
// Typhoid Rats (black); on another board player 2 controls them instead.
// When: the Force attacks player 2; the turns go round to player 0's next untap step.
// Expect: player 1's Rats don't count: the Force stays tapped. When player 2 controls them, the
// trigger's condition is false and the Force untaps.
#[test]
fn r603_4_spectral_force_reads_the_attacked_players_permanents() {
    for owner in [1, 2] {
        let mut t = board().battlefield(0, &["Spectral Force"]).battlefield(owner, &["Typhoid Rats"]).build();
        t.to_no_combat(0, Part::PrecombatMain);
        t.pass_all();
        attack(&mut t, &["Spectral Force"], &mut no_targets);
        let force = of(&t, 0, "Spectral Force");
        assert!(t.g.obj(force).tapped);
        t.to_no_combat(1, Part::PrecombatMain);
        t.to_no_combat(2, Part::PrecombatMain);
        t.to_no_combat(0, Part::PrecombatMain);
        cite!(["603.4", "502.3"]; case: owner; assert_eq!(t.g.obj(force).tapped, owner == 1));
    }
}

// Rules: 506.2, 115.1
// Given: player 0 controls Graven Abomination ("exile target card from defending player's
// graveyard") and Skymark Roc ("you may return target creature defending player controls with
// toughness 2 or less to its owner's hand"); players 1 and 2 each have Grizzly Bears in the
// graveyard and on the battlefield, and player 2 a Hill Giant.
// When: both attack player 2.
// Expect: player 1's cards and player 2's Giant (toughness 3) are refused as targets; player 2's
// Bears in the graveyard are exiled and on the battlefield returned to hand.
#[test]
fn r115_1_a_graveyard_card_and_a_small_creature_of_the_attacked_player() {
    let mut t = board().battlefield(0, &["Graven Abomination", "Skymark Roc"]).graveyard(1, &["Grizzly Bears"]).graveyard(2, &["Grizzly Bears"])
        .battlefield(1, &["Grizzly Bears"]).battlefield(2, &["Grizzly Bears", "Hill Giant"]).build();
    t.to_no_combat(0, Part::PrecombatMain);
    let (abomination, roc) = (of(&t, 0, "Graven Abomination"), of(&t, 0, "Skymark Roc"));
    let (grave1, grave2) = (t.find_in(1, Zone::Graveyard, "Grizzly Bears"), t.find_in(2, Zone::Graveyard, "Grizzly Bears"));
    let (bears1, bears2, giant2) = (of(&t, 1, "Grizzly Bears"), of(&t, 2, "Grizzly Bears"), of(&t, 2, "Hill Giant"));
    t.pass_all();
    attack(&mut t, &["Graven Abomination", "Skymark Roc"], &mut |t, p, source| {
        if source == Some(abomination) { players_two(t, p, grave1, grave2); }
        else {
            assert_eq!(source, Some(roc));
            cite!(["115.1"]; refused("toughness 2 or less"): t.g.clone().act(p, Move::ChooseTargets(vec![vec![Target::Object(giant2)]])));
            players_two(t, p, bears1, bears2);
        }
    });
    t.expect().rules(["506.2"]).zone(2, Zone::Exile, &["Grizzly Bears"]).zone(1, Zone::Graveyard, &["Grizzly Bears"])
        .contains(2, Zone::Hand, "Grizzly Bears").contains(1, Zone::Battlefield, "Grizzly Bears").check();
}
