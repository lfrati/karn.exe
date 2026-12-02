//! "The next time a red source of your choice would deal damage to you this turn, prevent that
//! damage." (Circle of Protection: Red), "Prevent all damage a red source of your choice would
//! deal this turn." (Burrenton Forge-Tender): the source is chosen as the effect is created,
//! among permanents, spells on the stack and objects referred to by what is on the stack
//! (609.7a); the shield prevents the damage of that source only, and a next-time shield is
//! spent once it has prevented an event's damage (609.7b, 615.7).
use crate::support::*;

fn board(p0: &[&str], p1: &[&str], hand1: &[&str]) -> T {
    Board::new(2).battlefield(0, p0).battlefield(1, p1).hand(1, hand1).fill(10).build()
}

/// Player 1 casts Lightning Bolt at `target`; player 1 then passes priority to player 0.
fn bolt(t: &mut T, target: Target) {
    t.mana(1, "{R}");
    let bolt = *t.g.players[1].hand.iter().find(|o| t.g.obj(**o).chars.name == "Lightning Bolt").expect("a Bolt in hand");
    if t.g.priority == 0 { t.g.act(0, Move::Pass).unwrap(); }
    t.g.act(1, paid("R", Move::Cast { card: bolt, targets: vec![vec![target]] })).unwrap();
    t.g.act(1, Move::Pass).unwrap();
}

/// Player 0 activates `source`'s ability `ability` paying `{C}`, and everything resolves,
/// player 0 choosing `choose` when asked for a source.
fn protect(t: &mut T, source: ObjId, ability: usize, mana: &str, choose: Option<ObjId>) -> Option<usize> {
    if !mana.is_empty() { t.mana(0, &format!("{{{mana}}}")); }
    let mv = Move::Activate { source, ability, targets: vec![], paying: vec![] };
    t.g.act(0, if mana.is_empty() { mv } else { paid(mana, mv) }).unwrap();
    let mut offered = None;
    for _ in 0..20 {
        match t.asked() {
            Some((0, Asked::Objects { among, .. })) => {
                offered = Some(among.len());
                t.answer(0, Answer::Objects(vec![choose.expect("a choice was expected")])).unwrap();
            }
            _ if t.g.stack.is_empty() => return offered,
            _ => { t.pass_all(); }
        }
    }
    panic!("the stack never emptied: {:?}", t.asked());
}

// Rules: 609.7a, 609.7b, 615.7
// Given: player 0's Circle of Protection: Red; two Lightning Bolts in player 1's hand.
// When: player 1 casts Lightning Bolt at player 0, who activates the Circle in response; then a
// second Bolt.
// Expect: the Bolt on the stack is the only red source, chosen without a question, and its 3
// damage is prevented; the shield is spent, and the second Bolt deals 3.
#[test]
fn r609_7a_circle_of_protection_prevents_the_next_damage_of_a_red_spell_on_the_stack() {
    let mut t = board(&["Circle of Protection: Red"], &[], &["Lightning Bolt", "Lightning Bolt"]);
    let circle = t.find_in_battlefield("Circle of Protection: Red");
    bolt(&mut t, Target::Player(0));
    let asked = protect(&mut t, circle, 0, "C", None);
    cite!(["609.7a"]; assert_eq!(asked, None));
    cite!(["609.7a", "615.1"]; assert_eq!(t.g.players[0].life, 20));
    bolt(&mut t, Target::Player(0));
    t.pass_all();
    cite!(["615.7"]; assert_eq!(t.g.players[0].life, 17));
}

// Rules: 609.7a, 609.7b
// Given: player 0's Circle of Protection: Red; player 1's Raging Goblin and Lightning Bolt.
// When: player 1 casts Lightning Bolt at player 0, who activates the Circle and chooses the
// Goblin, or the Bolt.
// Expect: both red sources are offered; the Goblin chosen, the Bolt deals 3; the Bolt chosen,
// nothing.
#[test]
fn r609_7a_the_shield_prevents_only_the_chosen_sources_damage() {
    for (choose_goblin, life) in [(true, 17), (false, 20)] {
        let mut t = board(&["Circle of Protection: Red"], &["Raging Goblin"], &["Lightning Bolt"]);
        let (circle, goblin) = (t.find_in_battlefield("Circle of Protection: Red"), t.find_in_battlefield("Raging Goblin"));
        bolt(&mut t, Target::Player(0));
        let spell = t.g.stack[0];
        let offered = protect(&mut t, circle, 0, "C", Some(if choose_goblin { goblin } else { spell }));
        cite!(["609.7a"]; case: format!("goblin {choose_goblin}"); assert_eq!(offered, Some(2)));
        cite!(["609.7b"]; case: format!("goblin {choose_goblin}"); assert_eq!(t.g.players[0].life, life));
    }
}

// Rules: 609.7a, 615.1
// Given: player 0's Burrenton Forge-Tender and Hill Giant (3/3); Lightning Bolt in player 1's
// hand.
// When: player 1 casts Lightning Bolt at the Giant; player 0 sacrifices the Forge-Tender in
// response, choosing the Bolt.
// Expect: the Bolt and the (red) Giant are offered; the Bolt's damage to a creature is
// prevented: the Giant lives, the Forge-Tender is in the graveyard.
#[test]
fn r609_7a_burrenton_forge_tender_prevents_all_damage_of_the_chosen_red_source() {
    let mut t = board(&["Burrenton Forge-Tender", "Hill Giant"], &[], &["Lightning Bolt"]);
    let (tender, giant) = (t.find_in_battlefield("Burrenton Forge-Tender"), t.find_in_battlefield("Hill Giant"));
    bolt(&mut t, Target::Object(giant));
    let spell = t.g.stack[0];
    let offered = protect(&mut t, tender, 1, "", Some(spell));
    cite!(["609.7a"]; assert_eq!(offered, Some(2)));
    cite!(["609.7a", "615.1"]; assert!(t.g.battlefield.contains(&giant)));
    t.expect().rules(["602.2"]).zone(0, Zone::Graveyard, &["Burrenton Forge-Tender"]).check();
}

// Rules: 609.7b
// Given: player 0's Circle of Protection: Red and Purelace in hand; Lightning Bolt in player
// 1's hand.
// When: player 1 casts Lightning Bolt at player 0; player 0 activates the Circle, which
// resolves choosing the Bolt; then, with or without casting Purelace on the Bolt (making it
// white), the Bolt resolves.
// Expect: still red, its damage is prevented; white, it is no longer a red source and deals 3.
#[test]
fn r609_7b_the_chosen_source_must_still_be_red_as_it_deals_damage() {
    for (whiten, life) in [(false, 20), (true, 17)] {
        let mut t = Board::new(2).battlefield(0, &["Circle of Protection: Red"]).hand(0, &["Purelace"]).hand(1, &["Lightning Bolt"]).fill(10).build();
        let circle = t.find_in_battlefield("Circle of Protection: Red");
        bolt(&mut t, Target::Player(0));
        let spell = t.g.stack[0];
        t.mana(0, "{C}");
        t.g.act(0, paid("C", Move::Activate { source: circle, ability: 0, targets: vec![], paying: vec![] })).unwrap();
        // the Circle's ability resolves; the Bolt waits
        t.pass_all();
        assert_eq!(t.g.stack, vec![spell]);
        if whiten {
            t.mana(0, "{W}");
            let purelace = t.find_in(0, Zone::Hand, "Purelace");
            t.g.act(0, paid("W", Move::Cast { card: purelace, targets: vec![vec![Target::Object(spell)]] })).unwrap();
            t.pass_all();
        }
        t.pass_all();
        assert!(t.g.stack.is_empty());
        cite!(["609.7b"]; case: format!("whitened {whiten}"); assert_eq!(t.g.players[0].life, life));
    }
}
