//! "If X is 5 or more, this spell can't be countered and the damage can't be prevented."
//! (Banefire), "Hellbent — If you have no cards in hand, this spell can't be countered and the
//! damage can't be prevented." (Demonfire): a static ability of the spell, functioning on the
//! stack (113.6g). While its condition holds, the spell can't be countered (701.6) and no
//! prevention effect applies to the damage it deals (615.12); when it does not, both are as
//! usual.
use crate::support;
use support::*;

/// Pass until the stack is empty.
fn resolve(t: &mut T) {
    for _ in 0..8 {
        if t.g.stack.is_empty() { return; }
        t.pass_all();
    }
}

/// Player 1's Craw Wurm (6/4) enchanted by player 0's Inviolability ("Prevent all damage that
/// would be dealt to enchanted creature."), with these cards in player 0's hand and Cancel in
/// player 1's.
fn shielded(hand: &[&str]) -> (T, ObjId) {
    let mut hand = hand.to_vec();
    hand.push("Inviolability");
    let mut t = Board::new(2).hand(0, &hand).hand(1, &["Cancel"]).battlefield(1, &["Craw Wurm"]).fill(10).build();
    let wurm = t.find_in_battlefield("Craw Wurm");
    t.mana(0, "{1}{W}").cast(0, "Inviolability", vec![Tgt::Object(wurm)], mana_pool("CW")).unwrap();
    resolve(&mut t);
    (t, wurm)
}

/// Player 0 casts `spell` with X at `target`, paying `pool`: the spell on the stack.
fn cast_x(t: &mut T, spell: &str, x: u32, pool: &str, target: Target) -> ObjId {
    let card = t.find_in(0, Zone::Hand, spell);
    t.mana(0, &pool.chars().map(|c| if c == 'C' { "{C}".to_string() } else { format!("{{{c}}}") }).collect::<String>());
    t.g.act(0, paid(pool, Move::WithX(x, Box::new(Move::Cast { card, targets: vec![vec![target]] })))).unwrap();
    *t.g.stack.last().expect("the spell is on the stack")
}

/// Player 1 casts Cancel at `spell`.
fn cancel(t: &mut T, spell: ObjId) {
    let cancel = t.find_in(1, Zone::Hand, "Cancel");
    t.mana(1, "{1}{U}{U}");
    t.g.act(0, Move::Pass).unwrap();
    t.g.act(1, paid("CUU", Move::Cast { card: cancel, targets: vec![vec![Target::Object(spell)]] })).unwrap();
}

// Rules: 615.12, 113.6g, 107.3a
// Given: player 1's Craw Wurm (6/4) enchanted with Inviolability.
// When: player 0 casts Banefire at it with X = 4, then with X = 5.
// Expect: X = 4: its damage is prevented and the Wurm lives; X = 5: its 5 damage can't be
// prevented and the Wurm dies.
#[test]
fn r615_12_banefire_with_x_5_deals_damage_that_cant_be_prevented() {
    for (x, pool, dies) in [(4, "CCCCR", false), (5, "CCCCCR", true)] {
        let (mut t, wurm) = shielded(&["Banefire"]);
        cast_x(&mut t, "Banefire", x, pool, Target::Object(wurm));
        resolve(&mut t);
        cite!(["615.12", "113.6g"]; case: format!("X = {x}"); assert_eq!(t.g.battlefield.contains(&wurm), !dies));
    }
}

// Rules: 701.6, 113.6g, 107.3a
// Given: Banefire in player 0's hand, Cancel ("Counter target spell.") in player 1's.
// When: player 0 casts Banefire at player 1 with X = 4, then with X = 5; player 1 casts Cancel
// targeting it.
// Expect: X = 4: Banefire is countered and player 1 keeps 20 life; X = 5: Cancel resolves
// without countering it, and Banefire deals 5 damage.
#[test]
fn r701_6_banefire_with_x_5_cant_be_countered() {
    for (x, pool, life) in [(4, "CCCCR", 20), (5, "CCCCCR", 15)] {
        let mut t = Board::new(2).hand(0, &["Banefire"]).hand(1, &["Cancel"]).fill(10).build();
        let banefire = cast_x(&mut t, "Banefire", x, pool, Target::Player(1));
        cancel(&mut t, banefire);
        resolve(&mut t);
        cite!(["701.6", "113.6g"]; case: format!("X = {x}"); assert_eq!(t.g.players[1].life, life));
    }
}

// Rules: 615.12, 701.6, 113.6g
// Given: player 1's Craw Wurm enchanted with Inviolability; Demonfire in player 0's hand, with
// one other card (Lightning Bolt) or none.
// When: player 0 casts Demonfire at the Wurm with X = 4; player 1 casts Cancel targeting it.
// Expect: with a card in hand, Demonfire is countered and the Wurm lives; hellbent, Cancel
// doesn't counter it, its 4 damage can't be prevented, and the Wurm is exiled rather than put
// into the graveyard ("If a creature dealt damage this way would die this turn, exile it
// instead.").
#[test]
fn r615_12_demonfire_hellbent_cant_be_countered_and_its_damage_cant_be_prevented() {
    for (hellbent, hand) in [(false, &["Demonfire", "Lightning Bolt"][..]), (true, &["Demonfire"][..])] {
        let (mut t, wurm) = shielded(hand);
        let demonfire = cast_x(&mut t, "Demonfire", 4, "CCCCR", Target::Object(wurm));
        cancel(&mut t, demonfire);
        resolve(&mut t);
        cite!(["615.12", "701.6"]; case: format!("hellbent {hellbent}"); assert_eq!(t.g.battlefield.contains(&wurm), !hellbent));
        if hellbent {
            t.expect().rules(["615.12", "614.1a"]).zone(1, Zone::Exile, &["Craw Wurm"]).zone(1, Zone::Graveyard, &["Cancel"]).check();
        }
    }
}
