//! "Look at the top X cards of your library, where X is your devotion to blue. … If X is
//! greater than or equal to the number of cards in your library, you win the game." (Thassa's
//! Oracle): the one value the text defines is X wherever it says X, in a later sentence too
//! (107.3c, 107.3i). Every card is read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Thassa's Oracle", "Emergent Woodwurm", "Hatchery Spider", "Grizzly Bears", "Hill Giant", "Craw Wurm",
        "Centaur Courser", "Llanowar Elves", "Island"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

fn name(t: &T, o: ObjId) -> String { t.g.obj(o).chars.name.clone() }

fn names(t: &T, among: &[ObjId]) -> Vec<String> {
    let mut v: Vec<String> = among.iter().map(|o| name(t, *o)).collect();
    v.sort();
    v
}

/// Resolve the stack. The cards offered to be put onto the battlefield are returned, the card
/// named `pick` among them is taken, and other questions take what they offer.
fn resolve(t: &mut T, pick: &str) -> Option<Vec<String>> {
    let mut offered = None;
    while !t.g.stack.is_empty() || t.g.decision.is_some() {
        match t.settle() {
            Boundary::Priority(p) => { if t.g.stack.is_empty() { break } t.g.act(p, Move::Pass).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, .. }) if among.iter().any(|o| t.g.obj(*o).zone == Zone::Library) && offered.is_none() => {
                offered = Some(names(t, &among));
                let chosen: Vec<ObjId> = among.iter().copied().filter(|o| name(t, *o) == pick).collect();
                t.answer(p, Answer::Objects(chosen)).unwrap();
            }
            Boundary::Question(p, Asked::Select { among, min, .. }) => { t.answer(p, Answer::Objects(among[..min].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::Objects { among, count, .. }) => { t.answer(p, Answer::Objects(among[..count.min(among.len())].to_vec())).unwrap(); }
            Boundary::Question(p, Asked::OrderCards { cards, .. }) => { t.answer(p, Answer::Objects(cards)).unwrap(); }
            Boundary::Question(p, Asked::May) => { t.answer(p, Answer::Yes).unwrap(); }
            other => panic!("unexpected boundary {other:?}"),
        }
    }
    offered
}

// Rules: 107.3c, 107.3i, 104.2b
// Given: player 0 holds Thassa's Oracle ({U}{U}); their library is two Islands, then three.
// When: player 0 casts it and its trigger resolves; their devotion to blue is 2.
// Expect: X is 2 in the last sentence too: with two cards in the library player 0 wins, with
// three they don't.
#[test]
fn r107_3i_thassas_oracle_wins_when_x_is_at_least_the_library() {
    for (library, wins) in [(&["Island", "Island"][..], true), (&["Island", "Island", "Island"][..], false)] {
        let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Thassa's Oracle"]).library(0, library).build();
        if wins { t.expect_losses(&[1]); }
        t.mana(0, "{U}{U}").cast(0, "Thassa's Oracle", vec![], mana_pool("{U}{U}")).unwrap();
        resolve(&mut t, "");
        cite!(["107.3i", "104.2b"]; case: library.len(); assert_eq!(t.g.winner(), wins.then_some(0)));
        cite!(["107.3c"]; case: library.len(); assert_eq!(t.g.players[0].library.len(), library.len()));
    }
}

// Rules: 107.3c, 107.3i
// Given: player 0's graveyard holds two creature cards; the top of their library is Centaur
// Courser (mana value 3), then Llanowar Elves (mana value 1).
// When: player 0 casts Hatchery Spider and its cast trigger resolves.
// Expect: X is 2: the two cards are revealed, and only the Elves, of mana value 2 or less, may
// be put onto the battlefield. Player 0 says yes; with one card that fits there is nothing to
// choose between, so the Elves are put there and the Courser goes to the bottom.
#[test]
fn r107_3i_hatchery_spider_offers_green_permanents_of_mana_value_x_or_less() {
    let mut t = Board::new(2).at(Part::PrecombatMain).hand(0, &["Hatchery Spider"]).graveyard(0, &["Grizzly Bears", "Hill Giant"])
        .library(0, &["Centaur Courser", "Llanowar Elves", "Island"]).build();
    t.mana(0, "{5}{G}{G}").cast(0, "Hatchery Spider", vec![], mana_pool("{5}{G}{G}")).unwrap();
    let offered = resolve(&mut t, "Llanowar Elves");
    cite!(["107.3i"]; assert_eq!(offered, None, "the Courser is not offered beside the Elves"));
    cite!(["107.3c"]; assert_eq!(names(&t, &t.g.battlefield), ["Hatchery Spider", "Llanowar Elves"]));
    cite!(["107.3i"]; assert_eq!(names(&t, &t.g.players[0].library), ["Centaur Courser", "Island"]));
}

// Rules: 107.3c, 107.3i
// Given: player 0's Emergent Woodwurm (power 4); the top of their library is Grizzly Bears,
// Craw Wurm (mana value 6), Hill Giant (4) and an Island, then another Island.
// When: the Woodwurm attacks and its trigger resolves.
// Expect: X is 4: the top four are looked at; the Bears, Hill Giant and the Island may be put
// onto the battlefield, Craw Wurm may not. Hill Giant is put there.
#[test]
fn r107_3i_emergent_woodwurm_offers_permanents_of_mana_value_x_or_less() {
    let mut t = Board::new(2).at(Part::PrecombatMain).battlefield(0, &["Emergent Woodwurm"])
        .library(0, &["Grizzly Bears", "Craw Wurm", "Hill Giant", "Island", "Island"]).build();
    let wurm = t.find_in(0, Zone::Battlefield, "Emergent Woodwurm");
    while !matches!(&t.g.decision, Some(game::state::Decision::Attackers { .. })) { let p = t.g.priority; t.g.act(p, Move::Pass).unwrap(); }
    t.g.act(0, Move::Attack(vec![(wurm, Target::Player(1))])).unwrap();
    let offered = resolve(&mut t, "Hill Giant");
    cite!(["107.3i"]; assert_eq!(offered, Some(vec!["Grizzly Bears".to_string(), "Hill Giant".to_string(), "Island".to_string()])));
    cite!(["107.3c"]; assert_eq!(names(&t, &t.g.battlefield), ["Emergent Woodwurm", "Hill Giant"]));
}

