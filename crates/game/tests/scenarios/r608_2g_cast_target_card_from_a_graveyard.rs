//! "You may cast target instant or sorcery card from a graveyard without paying its mana cost.
//! If that spell would be put into a graveyard, exile it instead." (Impulsivity): the target
//! may be in any player's graveyard and is cast from there as the ability resolves (608.2g);
//! the spell, finished, would go to its owner's graveyard (608.2n, 404.2) and is exiled
//! instead (614.1a).
use crate::support::*;

// Rules: 608.2g, 614.1a
// Given: Impulsivity in player 0's hand; Lightning Bolt in player 0's or player 1's graveyard.
// When: player 0 casts Impulsivity; its enters trigger targets the Bolt, and player 0 casts it
// without paying its mana cost, at player 1.
// Expect: player 1 is dealt 3 damage; the Bolt is exiled, not put into its owner's graveyard.
#[test]
fn r608_2g_impulsivity_casts_a_card_from_either_graveyard_and_exiles_it() {
    for owner in [0, 1] {
        let mut t = Board::new(2).hand(0, &["Impulsivity"]).graveyard(owner, &["Lightning Bolt"]).fill(10).build();
        let bolt = t.find_in(owner, Zone::Graveyard, "Lightning Bolt");
        t.mana(0, "{6}{R}").cast(0, "Impulsivity", vec![], mana_pool("CCCCCCR")).unwrap();
        t.pass_all();
        t.g.act(0, Move::ChooseTargets(vec![vec![Target::Object(bolt)]])).unwrap();
        t.pass_all();
        let Some((0, Asked::Cast { cards, .. })) = t.asked() else { panic!("expected the cast offer: {:?}", t.asked()) };
        cite!(["608.2g"]; case: format!("owner {owner}"); assert_eq!(cards, vec![bolt]));
        t.g.act(0, Move::Cast { card: bolt, targets: vec![vec![Target::Player(1)]] }).unwrap();
        t.pass_all();
        assert!(t.g.stack.is_empty());
        cite!(["608.2g"]; case: format!("owner {owner}"); assert_eq!(t.g.players[1].life, 17));
        cite!(["614.1a"]; case: format!("owner {owner}"); assert!(t.g.players[owner].graveyard.is_empty()));
        cite!(["614.1a"]; case: format!("owner {owner}"); assert!(t.g.exile.iter().any(|o| t.g.obj(*o).chars.name == "Lightning Bolt")));
    }
}
