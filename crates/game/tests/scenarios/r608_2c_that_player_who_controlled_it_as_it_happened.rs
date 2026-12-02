//! "That player", the controller of what took part in the event a triggered ability triggered
//! on: who controlled it as the event happened (608.2c, 603.2). Michiko Konda, Truth Seeker:
//! "Whenever a source an opponent controls deals damage to you, that player sacrifices a
//! permanent of their choice." The source's controller is read as the damage is dealt, so
//! control of the source changing while the ability waits on the stack doesn't change who
//! sacrifices (#45). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Michiko Konda, Truth Seeker", "Prodigal Sorcerer", "Act of Aggression", "Grizzly Bears"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn drive_all(t: &mut T) {
    for _ in 0..30 {
        match t.settle() {
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::Order(abilities)) => { t.g.act(p, Move::Order((0..abilities.len()).collect())).unwrap(); }
            Boundary::Priority(_) | Boundary::Ended(_) => return,
            other => panic!("{other:?}"),
        }
    }
}
fn controls(t: &T, p: usize, name: &str) -> usize { t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == name && t.g.controller(**o) == p).count() }

/// Three players: player 0 controls Michiko; player 1 controls Prodigal Sorcerer and Grizzly
/// Bears; player 2 controls Grizzly Bears and holds Act of Aggression. Player 1's Sorcerer
/// deals 1 damage to player 0 and Michiko's ability triggers; then, if `steal`, player 2 gains
/// control of the Sorcerer with the ability on the stack.
fn ping_then_steal(steal: bool) -> (T, game::ObjId) {
    let mut t = Board::new(3).fill(5).at(Part::PrecombatMain).active(1).battlefield(0, &["Michiko Konda, Truth Seeker"]).battlefield(1, &["Prodigal Sorcerer", "Grizzly Bears"])
        .battlefield(2, &["Grizzly Bears"]).hand(2, &["Act of Aggression"]).build();
    let sorcerer = t.find_in_battlefield("Prodigal Sorcerer");
    t.g.act(1, Move::Activate { source: sorcerer, ability: 0, targets: vec![vec![Target::Player(0)]], paying: vec![] }).unwrap();
    // the ping resolves; Michiko's trigger goes on the stack
    for _ in 0..3 { if t.g.stack.len() == 1 && t.g.obj(t.g.stack[0]).card.is_none() && t.g.players[0].life == 19 { break; } t.g.act(t.g.priority, Move::Pass).unwrap(); }
    assert_eq!((t.g.players[0].life, t.g.stack.len()), (19, 1));
    if steal {
        while t.g.priority != 2 { t.g.act(t.g.priority, Move::Pass).unwrap(); }
        t.mana(2, "{3}{R}{R}").cast(2, "Act of Aggression", vec![Tgt::Object(sorcerer)], mana_pool("CCCRR")).unwrap();
    }
    drive_all(&mut t);
    (t, sorcerer)
}

// Rules: 608.2c, 603.2
// Given: as above; nobody gains control of the Sorcerer.
// Expect: player 1, who controls the Sorcerer, sacrifices one of their two permanents; player 2
// keeps their Bears and player 0 keeps Michiko.
#[test]
fn r608_2c_michiko_konda_the_sources_controller_sacrifices() {
    let (t, _) = ping_then_steal(false);
    let permanents = |p| t.g.battlefield.iter().filter(|o| t.g.controller(**o) == p).count();
    cite!(["608.2c"]; assert_eq!((permanents(0), permanents(1), permanents(2)), (1, 1, 1)));
}

// Rules: 608.2c, 603.2
// Given: as above; with Michiko's ability on the stack, player 2 casts Act of Aggression on the
// Sorcerer.
// Expect: "that player" is who controlled the source as it dealt the damage: player 1 sacrifices
// their Bears; player 2, the Sorcerer's controller now, sacrifices nothing.
#[test]
fn r608_2c_michiko_konda_after_the_source_changed_control() {
    let (t, sorcerer) = ping_then_steal(true);
    assert_eq!(t.g.controller(sorcerer), 2);
    cite!(["608.2c"]; assert_eq!((controls(&t, 1, "Grizzly Bears"), controls(&t, 2, "Grizzly Bears"), controls(&t, 2, "Prodigal Sorcerer")), (0, 1, 1)));
}
