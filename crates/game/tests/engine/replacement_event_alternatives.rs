//! Replacement-event alternatives: every arm is lowered, or the replacement is refused.
use game::card::CardDef;

#[test]
fn correlated_replacement_events_are_lowered_arm_by_arm_or_refused() {
    let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
    let face = faces.iter().find(|face| face.face_name == "Anafenza, the Foremost").unwrap();
    let def = CardDef::from_face(face).expect("the complete pinned card reads");
    // Uncited (admission): both arms are lowered (scenarios::r614_1a_either_event_replaced).
    assert_eq!(game::play::check(&def).err().map(|u| u.0), None);
    // Uncited (admission): no replacement consumer may silently select or flatten one arm.
    let other = CardDef::new("Probe", "{0}", "Creature", "If a nontoken creature an opponent owns would die or a creature card not on the battlefield would be put into an opponent's graveyard, return that card to its owner's hand instead.", Some((1, 1))).unwrap();
    assert_eq!(game::play::check(&other).err().map(|u| u.0).as_deref(), Some("zone-destination replacement: what it does instead"));
}
