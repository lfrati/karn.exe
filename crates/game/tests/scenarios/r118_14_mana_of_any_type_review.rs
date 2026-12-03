//! Review of "you may cast that card for as long as it remains exiled, and mana of any type can
//! be spent" (bac38c5) past the r118_14 check: Hostage Taker's rulings (a card cast from exile
//! stays its caster's when the Taker leaves; a Taker gone before its trigger resolves exiles
//! nothing; it can't take itself), Cruelclaw's Heist without the gift exiles a card no one may
//! cast and with it lets its caster spend any mana, Fiend of the Shadows lets its controller
//! play the card after it is gone but with the right mana (its rulings), and Savvy Trader
//! makes the card it exiled cost {1} less, and one in the hand not (its ruling). Every card is
//! read from its Oracle text.
use crate::support::*;

#[test]
fn the_cards_of_these_tests_run() {
    for name in ["Hostage Taker", "Cruelclaw's Heist", "Fiend of the Shadows", "Savvy Trader", "Grizzly Bears", "Murder", "Lightning Bolt", "Forest"] {
        // Uncited (admission): the engine runs each card of these tests.
        assert_eq!(game::play::check(&oracle(name)).err().map(|u| u.0), None, "{name}");
    }
}

/// The card of that name in exile.
fn exiled(t: &T, name: &str) -> ObjId { *t.g.exile.iter().find(|o| t.g.obj(**o).chars.name == name).unwrap_or_else(|| panic!("{name} is not exiled")) }

fn cast_card(t: &mut T, p: usize, card: ObjId, targets: Vec<Vec<Target>>, pool: &str) -> Result<(), String> {
    t.g.players[p].pool = mana_pool(pool);
    t.g.act(p, Move::Paying(mana_pool(pool), Box::new(Move::Cast { card, targets }))).map(|_| ())
}

/// Player 0 casts Hostage Taker; its trigger is put on the stack, its target not yet chosen.
fn taker(extra: &[&str]) -> (T, ObjId) {
    let mut hand = vec!["Hostage Taker"];
    hand.extend_from_slice(extra);
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &hand).battlefield(1, &["Grizzly Bears"]).hand(1, &["Murder"]).build();
    let bears = t.find_in_battlefield("Grizzly Bears");
    t.mana(0, "{2}{U}{B}").cast(0, "Hostage Taker", vec![], mana_pool("CCUB")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    (t, bears)
}

// Rules: 400.7, 611.2b, 610.3c
// Given: player 0's Hostage Taker exiled player 1's Grizzly Bears; player 1 holds Murder.
// When: player 0 casts the Bears with {U}{B}; player 1 Murders the Taker.
// Expect: the Bears, cast from exile, stay on player 0's side (its ruling); nothing returns.
#[test]
fn r400_7_bears_cast_from_hostage_taker_stay_when_it_leaves() {
    let (mut t, bears) = taker(&[]);
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.resolve();
    let (taker, exiled) = (t.find_in_battlefield("Hostage Taker"), *t.g.exile.last().unwrap());
    cite!(["118.14"]; ok: cast_card(&mut t, 0, exiled, vec![], "UB"));
    t.resolve();
    let mine = t.find_in_battlefield("Grizzly Bears");
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{1}{B}{B}").cast(1, "Murder", vec![Tgt::Object(taker)], mana_pool("CBB")).unwrap();
    t.resolve();
    cite!(["400.7"]; assert!(!t.g.battlefield.contains(&taker)));
    cite!(["400.7", "610.3c"]; assert_eq!((t.g.controller(mine), t.g.obj(mine).owner), (0, 1)));
    cite!(["610.3c"]; assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Grizzly Bears").count(), 1));
}

// Rules: 610.3c, 115.1
// Given: player 0 casts Hostage Taker ("When this creature enters, exile another target creature
// or artifact until this creature leaves the battlefield. ...") with player 1's Grizzly Bears
// on the battlefield; player 1 holds Murder.
// When: player 0 targets the Taker itself, refused; then the Bears; player 1 Murders the Taker
// in response.
// Expect: the Bears are never exiled (its ruling).
#[test]
fn r610_3c_a_hostage_taker_gone_before_its_trigger_exiles_nothing() {
    let (mut t, bears) = taker(&[]);
    let taker = t.find_in_battlefield("Hostage Taker");
    cite!(["115.1"]; refused("the target says \"another\""): t.g.clone().act(0, Move::ChooseTargets(vec![vec![Target::Object(taker)]])));
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bears)]])).unwrap();
    t.g.act(0, Move::Pass).unwrap();
    t.mana(1, "{1}{B}{B}").cast(1, "Murder", vec![Tgt::Object(taker)], mana_pool("CBB")).unwrap();
    t.resolve();
    cite!(["610.3c"]; assert!(t.g.battlefield.contains(&bears)));
    cite!(["610.3c"]; assert!(t.g.exile.is_empty()));
}

// Rules: 118.14, 601.3
// Given: player 0 holds Cruelclaw's Heist ("Gift a card ... Target opponent reveals their hand.
// You choose a nonland card from it. Exile that card. If the gift was promised, you may cast
// that card for as long as it remains exiled, and mana of any type can be spent to cast it.");
// player 1 holds Lightning Bolt and Forest.
// When: player 0 casts it without the gift and chooses the Bolt; then tries to cast the Bolt.
// On another board, with the gift, player 0 casts the Bolt with {B}.
// Expect: without the gift the Bolt stays exiled and can't be cast; with it, player 1 draws a
// card first and the Bolt is cast with {B}, dealing 3.
#[test]
fn r118_14_cruelclaws_heist_casts_only_if_the_gift_was_promised() {
    for gift in [false, true] {
        let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).hand(0, &["Cruelclaw's Heist"]).hand(1, &["Lightning Bolt", "Forest"]).build();
        let (heist, bolt) = (t.find_in(0, Zone::Hand, "Cruelclaw's Heist"), t.find_in(1, Zone::Hand, "Lightning Bolt"));
        let cast = Move::Cast { card: heist, targets: vec![vec![Target::Player(1)]] };
        t.mana(0, "{B}{B}");
        t.g.act(0, paid("BB", if gift { Move::GiftTo(1, Box::new(cast)) } else { cast })).unwrap();
        // the only nonland card is chosen, asked or not
        if let Boundary::Question(0, Asked::Objects { .. }) = t.settle() { t.answer(0, Answer::Objects(vec![bolt])).unwrap(); }
        t.resolve();
        let bolt = exiled(&t, "Lightning Bolt");
        cite!(["702.174b"]; case: if gift { "gift" } else { "no gift" }; assert_eq!(t.g.players[1].hand.len(), if gift { 2 } else { 1 }));
        if gift {
            cite!(["118.14"]; ok: cast_card(&mut t, 0, bolt, vec![vec![Target::Player(1)]], "B"));
            t.resolve();
            cite!(["118.14"]; assert_eq!(t.g.players[1].life, 17));
        } else {
            cite!(["601.3"]; refused("it is in exile, and no rule or effect lets you cast it from there"): cast_card(&mut t, 0, bolt, vec![vec![Target::Player(1)]], "R"));
        }
    }
}

// Rules: 601.3, 106.1
// Given: player 0 controls Fiend of the Shadows (3/3 flying; "Whenever this creature deals
// combat damage to a player, that player exiles a card from their hand. You may play that card
// for as long as it remains exiled.") and holds Murder; player 1 holds Lightning Bolt.
// When: the Fiend attacks; player 1 exiles the Bolt; player 0 Murders their own Fiend; then
// casts the Bolt with {B}, then with {R}.
// Expect: the Bolt, player 1's only card, is exiled; with {B} it is refused (no mana of any
// type); with {R} it is cast after the Fiend is gone (its ruling): player 1 at 14.
#[test]
fn r601_3_fiend_of_the_shadows_plays_the_card_after_it_is_gone() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).battlefield(0, &["Fiend of the Shadows"]).hand(0, &["Murder"]).hand(1, &["Lightning Bolt"]).build();
    let fiend = t.find_in_battlefield("Fiend of the Shadows");
    t.pass_all();
    for _ in 0..20 {
        match t.g.asked() {
            Some((0, Asked::Attackers(_))) => break,
            Some((p, Asked::Priority)) => { t.g.act(p, Move::Pass).unwrap(); }
            other => panic!("{other:?}"),
        }
    }
    t.g.act(0, Move::Attack(vec![(fiend, Target::Player(1))])).unwrap();
    // the Bolt, player 1's only card, is the one exiled
    t.to_no_combat(0, Part::PostcombatMain);
    let bolt = exiled(&t, "Lightning Bolt");
    t.mana(0, "{1}{B}{B}").cast(0, "Murder", vec![Tgt::Object(fiend)], mana_pool("CBB")).unwrap();
    t.resolve();
    cite!(["106.1"]; refused("the supplied mana does not pay that cost"): cast_card(&mut t.clone(), 0, bolt, vec![vec![Target::Player(1)]], "B"));
    cite!(["601.3"]; ok: cast_card(&mut t, 0, bolt, vec![vec![Target::Player(1)]], "R"));
    t.resolve();
    cite!(["601.3"]; assert_eq!(t.g.players[1].life, 14));
}

// Rules: 601.2f
// Given: Grizzly Bears is in player 0's graveyard; player 0 holds Savvy Trader ("When this
// creature enters, exile target permanent card from your graveyard. You may play that card for
// as long as it remains exiled. Spells you cast from anywhere other than your hand cost {1}
// less to cast.") and another Grizzly Bears.
// When: the Trader enters exiling the Bears; player 0 tries the Bears in hand for {G}, then
// casts the exiled Bears for {G}.
// Expect: the one in hand is refused at {G}; the exiled one is cast for {G}.
#[test]
fn r601_2f_savvy_trader_reduces_only_spells_not_from_the_hand() {
    let mut t = Board::new(2).fill(10).at(Part::PrecombatMain).graveyard(0, &["Grizzly Bears"]).hand(0, &["Savvy Trader", "Grizzly Bears"]).build();
    let (buried, held) = (t.find_in(0, Zone::Graveyard, "Grizzly Bears"), t.find_in(0, Zone::Hand, "Grizzly Bears"));
    t.mana(0, "{3}{G}").cast(0, "Savvy Trader", vec![], mana_pool("CCCG")).unwrap();
    let Boundary::Question(0, Asked::Targets { .. }) = t.settle() else { panic!("{:?}", t.asked()) };
    t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(buried)]])).unwrap();
    t.resolve();
    let exiled = *t.g.exile.last().unwrap();
    cite!(["601.2f"]; refused("the supplied mana does not pay that cost"): cast_card(&mut t.clone(), 0, held, vec![], "G"));
    cite!(["601.2f"]; ok: cast_card(&mut t, 0, exiled, vec![], "G"));
    t.resolve();
    cite!(["601.2f"]; assert_eq!(t.g.battlefield.iter().filter(|o| t.g.obj(**o).chars.name == "Grizzly Bears").count(), 1));
}
