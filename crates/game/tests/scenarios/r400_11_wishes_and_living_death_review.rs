//! Review of batch 46's outside-the-game wishes (53ca70e) and "all cards they exiled this way"
//! (8ccc1d6), with real cards and their rulings, on the side that must not change: Death Wish's
//! life loss also when nothing is found, each wish's own kind of card, Living Death's sacrificed
//! creatures (one controlled but not owned, one exiled by Leyline of the Void) not returned, and
//! Scrap Mastery leaving what isn't an artifact alone. Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Death Wish", "Living Wish", "Golden Wish", "Glittering Wish", "Living Death", "Scrap Mastery", "Act of Treason", "Leyline of the Void",
        "Grizzly Bears", "Hill Giant", "Craw Wurm", "Ornithopter", "Sol Ring", "Pacifism", "Rakdos Cackler", "Lightning Bolt", "Divination", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Player 0's sideboard: one card of each kind the wishes below ask about.
const SIDEBOARD: [&str; 8] = ["Grizzly Bears", "Forest", "Divination", "Lightning Bolt", "Ornithopter", "Pacifism", "Rakdos Cackler", "Sol Ring"];

fn names(t: &T, objects: &[ObjId]) -> Vec<String> {
    let mut names: Vec<String> = objects.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect();
    names.sort();
    names
}
/// Player 0 casts `wish` with `pool`, says yes, and is offered these cards of the sideboard; with
/// one card that fits, it is put into their hand without a question.
fn offered(wish: &str, pool: &str) -> (T, Vec<ObjId>) {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &[wish]).outside(0, &SIDEBOARD).build();
    t.mana(0, pool).cast(0, wish, vec![], mana_pool(pool)).unwrap();
    match t.settle() {
        Boundary::Question(0, Asked::May) => { t.answer(0, Answer::Yes).unwrap(); }
        other => panic!("{other:?}"),
    }
    let among = match t.settle() {
        Boundary::Question(0, Asked::Objects { among, .. }) => among,
        Boundary::Priority(_) => t.g.players[0].hand.clone(),
        other => panic!("{other:?}"),
    };
    (t, among)
}

// Rules: 400.11b, 105.2, 205.2a
// Given: player 0's sideboard: Grizzly Bears, Forest, Divination, Lightning Bolt, Ornithopter
// (artifact creature), Pacifism, Rakdos Cackler ({B/R}, black and red) and Sol Ring.
// When: player 0 casts Living Wish, Golden Wish and Glittering Wish.
// Expect: a creature or land card: the Bears, the Cackler, the Forest and the Ornithopter. An
// artifact or enchantment card: the Ornithopter, Pacifism and Sol Ring. A multicolored card: the
// Cackler alone; the colorless Ring and Ornithopter are not.
#[test]
fn r400_11b_each_wish_offers_only_its_own_kind_of_card() {
    for (wish, pool, kinds) in [("Living Wish", "{1}{G}", vec!["Forest", "Grizzly Bears", "Ornithopter", "Rakdos Cackler"]),
        ("Golden Wish", "{3}{W}{W}", vec!["Ornithopter", "Pacifism", "Sol Ring"]), ("Glittering Wish", "{G}{W}", vec!["Rakdos Cackler"])] {
        let (t, among) = offered(wish, pool);
        cite!(["400.11b", "205.2a", "105.2"]; case: wish; assert_eq!(names(&t, &among), kinds));
    }
}

// Rules: 400.11b, 119.3
// Given: player 0 at 19 and at 20 life, with the sideboard above; Death Wish ("You may put a card
// you own from outside the game into your hand. You lose half your life, rounded up.").
// When: player 0 casts it at 19 and declines; at 20 and takes Lightning Bolt.
// Expect: the ruling: declining still loses half, rounded up: 9. Taking the Bolt: 10, the Bolt in
// hand and Death Wish exiled.
#[test]
fn r119_3_death_wish_loses_half_your_life_whatever_you_take() {
    for (life, take, after) in [(19, false, 9), (20, true, 10)] {
        let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).hand(0, &["Death Wish"]).outside(0, &SIDEBOARD).build();
        t.g.players[0].life = life;
        t.mana(0, "{1}{B}{B}").cast(0, "Death Wish", vec![], mana_pool("{1}{B}{B}")).unwrap();
        let Boundary::Question(0, Asked::OptionalObjects { among, .. }) = t.settle() else { panic!("{:?}", t.asked()) };
        cite!(["400.11b"]; assert_eq!(among.len(), SIDEBOARD.len()));
        let bolt = *among.iter().find(|o| t.g.obj(**o).chars.name == "Lightning Bolt").unwrap();
        t.answer(0, Answer::OptionalObjects(take.then(|| vec![bolt]))).unwrap();
        t.resolve();
        cite!(["119.3"]; case: life; assert_eq!(t.g.players[0].life, after));
        cite!(["400.11b"]; case: life; assert_eq!(t.g.players[0].hand.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt"), take));
        t.find_in(0, Zone::Exile, "Death Wish");
    }
}

// Rules: 608.2c, 614.1a, 400.3
// Given: player 1 controls Grizzly Bears and Leyline of the Void ("If a card would be put into an
// opponent's graveyard from anywhere, exile it instead."), with Craw Wurm in their graveyard;
// player 0 controls Hill Giant, with Ornithopter in their graveyard, and holds Act of Treason and
// Living Death.
// When: player 0 takes the Bears with Act of Treason, then casts Living Death.
// Expect: only cards exiled by its first instruction return (ruling): the Ornithopter under
// player 0's control and the Wurm under player 1's. The Bears, sacrificed by player 0, go to
// player 1's graveyard (their owner's) and stay there. The Giant, exiled instead by the Leyline,
// doesn't return; so are player 0's two spells.
#[test]
fn r608_2c_living_death_returns_only_what_it_exiled_from_graveyards() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(1, &["Grizzly Bears", "Leyline of the Void"]).graveyard(1, &["Craw Wurm"])
        .battlefield(0, &["Hill Giant"]).graveyard(0, &["Ornithopter"]).hand(0, &["Act of Treason", "Living Death"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{R}").cast(0, "Act of Treason", vec![Tgt::Object(bears)], mana_pool("{2}{R}")).unwrap();
    t.resolve();
    assert_eq!(t.g.controller(bears), 0);
    t.mana(0, "{3}{B}{B}").cast(0, "Living Death", vec![], mana_pool("{3}{B}{B}")).unwrap();
    t.resolve();
    t.expect().rules(["608.2c", "400.3", "614.1a"])
        .zone(0, Zone::Battlefield, &["Ornithopter"]).zone(1, Zone::Battlefield, &["Craw Wurm", "Leyline of the Void"])
        .zone(1, Zone::Graveyard, &["Grizzly Bears"]).zone(0, Zone::Exile, &["Act of Treason", "Hill Giant", "Living Death"]).check();
    let (ornithopter, wurm) = (t.find_in_battlefield("Ornithopter"), t.find_in_battlefield("Craw Wurm"));
    cite!(["110.2a"]; assert_eq!((t.g.controller(ornithopter), t.g.controller(wurm)), (0, 1)));
}

// Rules: 608.2c
// Given: player 0 controls Sol Ring and Grizzly Bears, with Ornithopter and Hill Giant in their
// graveyard; player 1 controls Ornithopter.
// When: player 0 casts Scrap Mastery.
// Expect: the artifacts swap: player 0's Ornithopter returns and both Sol Ring and player 1's
// Ornithopter go to the graveyards; the Bears (no artifact) stay and the Giant stays in the
// graveyard.
#[test]
fn r608_2c_scrap_mastery_swaps_only_artifacts() {
    let mut t = Board::new(2).fill(5).at(Part::PrecombatMain).battlefield(0, &["Sol Ring", "Grizzly Bears"]).graveyard(0, &["Ornithopter", "Hill Giant"])
        .battlefield(1, &["Ornithopter"]).hand(0, &["Scrap Mastery"]).build();
    t.mana(0, "{3}{R}{R}").cast(0, "Scrap Mastery", vec![], mana_pool("{3}{R}{R}")).unwrap();
    t.resolve();
    t.expect().rules(["608.2c"])
        .zone(0, Zone::Battlefield, &["Grizzly Bears", "Ornithopter"]).zone(1, Zone::Battlefield, &[])
        .zone(0, Zone::Graveyard, &["Hill Giant", "Scrap Mastery", "Sol Ring"]).zone(1, Zone::Graveyard, &["Ornithopter"]).check();
}
