//! What the grammar reads but the engine does not run (CR 105.1): these cards say more after
//! "becomes" than the engine's layers know, and are refused.

use game::card::CardDef;
use game::play::check;

fn refused(name: &str, cost: &str, types: &str, text: &str, pt: Option<(i32, i32)>, reason: &str) {
    let d = CardDef::new(name, cost, types, text, pt).expect(name);
    // Uncited (admission contract): parsed text must name the unsupported mechanism.
    let error = check(&d).expect_err("this capability is explicitly unsupported");
    assert_eq!(error.0, reason, "{name}");
}

#[test]
fn r105_1_becoming_all_colors_is_refused() {
    refused("Basket", "{4}", "Artifact Creature — Scarecrow", "{1}: This creature becomes all colors until end of turn.", Some((3, 2)), "becomes: all colors");
}
