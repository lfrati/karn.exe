//! "You may cast that card", "You may cast the copy": a spell cast as an effect is applied,
//! for its ordinary costs, or not at all (608.2g, 601.2f-h). Every card is read from its
//! Oracle text.
use crate::support::{Board, T, cite, mana_pool};
use game::legal::Asked;
use game::state::Answer;
use game::{Move, ObjId, Zone};

fn offered(t: &mut T, player: usize) -> Vec<ObjId> {
    match t.g.asked() { Some((p, Asked::Cast { cards })) if p == player => cards, other => panic!("not an offer to cast: {other:?}") }
}
fn life(t: &T, p: usize) -> i32 { t.g.players[p].life }

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Chandra, Torch of Defiance", "Kaervek, the Punisher", "Sign in Blood", "Lightning Bolt", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&crate::support::oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// Chandra, Torch of Defiance (loyalty 4): "+1: Exile the top card of your library. You may
/// cast that card. If you don't, Chandra deals 2 damage to each opponent."
fn chandra(top: &str) -> T {
    let mut t = Board::new(2).fill(5).battlefield(0, &["Chandra, Torch of Defiance"]).library(0, &[top])
        .counters("Chandra, Torch of Defiance", "loyalty", 4).build();
    t.activate(0, "Chandra, Torch of Defiance", 0, vec![], mana_pool("")).unwrap();
    t.pass_all();
    t
}

#[test]
fn r608_2g_the_exiled_card_is_cast_paying_its_mana_cost() {
    let mut t = chandra("Lightning Bolt");
    let bolt = offered(&mut t, 0);
    cite!(["608.2g"]; assert_eq!(bolt.len(), 1));
    cite!(["608.2g"]; assert_eq!(t.g.obj(bolt[0]).zone, Zone::Exile));
    // it is cast for its costs: {R}, which the player pays (601.2g-h)
    cite!(["601.2h"]; refused("the supplied mana does not pay that cost, all of it and no more (601.2h, 118.3a)"):
        t.g.act(0, Move::Paying(mana_pool(""), Box::new(Move::Cast { card: bolt[0], targets: vec![vec![game::Target::Player(1)]] }))));
    t.mana(0, "{R}");
    cite!(["608.2g", "601.2h"]; ok: t.g.act(0, Move::Paying(mana_pool("{R}"), Box::new(Move::Cast { card: bolt[0], targets: vec![vec![game::Target::Player(1)]] }))));
    // a spell was cast: Chandra deals no damage
    cite!(["608.2c"]; assert_eq!(life(&t, 1), 20));
    t.resolve();
    cite!(["608.2g"]; assert_eq!(life(&t, 1), 17));
}

#[test]
fn r608_2c_if_you_dont_cast_it_chandra_deals_2_damage_to_each_opponent() {
    let mut t = chandra("Lightning Bolt");
    let _ = offered(&mut t, 0);
    t.g.act(0, Move::Choose(Answer::No)).unwrap();
    cite!(["608.2c"]; assert_eq!(life(&t, 1), 18));
    // the card stays in exile
    cite!(["608.2g"]; assert_eq!(t.g.exile.iter().map(|o| t.g.obj(*o).chars.name.clone()).collect::<Vec<_>>(), ["Lightning Bolt"]));
}

#[test]
fn r608_2g_a_land_card_cannot_be_cast_so_chandra_deals_damage() {
    let mut t = chandra("Forest");
    // nothing can be cast: no offer, and the damage is dealt (608.2c)
    cite!(["608.2g"]; assert!(!matches!(t.g.asked(), Some((_, Asked::Cast { .. })))));
    cite!(["608.2c"]; assert_eq!(life(&t, 1), 18));
}

#[test]
fn r707_12_the_copy_is_cast_paying_its_costs_and_then_its_rider() {
    // Kaervek, the Punisher: "Whenever you commit a crime, exile up to one target black card
    // from your graveyard and copy it. You may cast the copy. If you do, you lose 2 life."
    let mut t = Board::new(2).fill(5).battlefield(0, &["Kaervek, the Punisher"]).graveyard(0, &["Sign in Blood"])
        .hand(0, &["Lightning Bolt"]).build();
    let sign = t.find_in(0, Zone::Graveyard, "Sign in Blood");
    t.mana(0, "{R}");
    // targeting an opponent is a crime (700.13)
    t.cast(0, "Lightning Bolt", vec![crate::support::player(1)], mana_pool("{R}")).unwrap();
    t.g.act(0, Move::ChooseTargets(vec![vec![game::Target::Object(sign)]])).unwrap();
    cite!(["700.13", "603.2"]; assert_eq!(t.g.stack.len(), 2));
    t.pass_all();
    let copy = offered(&mut t, 0);
    cite!(["707.12"]; assert_eq!(copy.len(), 1));
    cite!(["707.12"]; assert_eq!(t.g.obj(copy[0]).chars.name, "Sign in Blood"));
    t.mana(0, "{B}{B}");
    // targeting its own caster, which is no crime: Kaervek doesn't trigger again (700.13)
    cite!(["707.12", "601.2h"]; ok: t.g.act(0, Move::Paying(mana_pool("{B}{B}"), Box::new(Move::Cast { card: copy[0], targets: vec![vec![game::Target::Player(0)]] }))));
    // the copy was cast: Kaervek's controller loses 2 life
    cite!(["608.2c"]; assert_eq!(life(&t, 0), 18));
    t.resolve();
    // the copy, then the Bolt
    cite!(["707.12"]; assert_eq!((life(&t, 0), t.g.players[0].hand.len()), (16, 2)));
    cite!(["707.12"]; assert_eq!(life(&t, 1), 17));
}
