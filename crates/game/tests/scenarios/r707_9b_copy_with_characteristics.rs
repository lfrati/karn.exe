//! "create a token that's a copy of that card, except it's a 4/4 black Zombie" (God-Pharaoh's
//! Gift), "… except it's not legendary and it's a 2/2 black Zombie in addition to its other
//! colors and types" (Ratadrabik of Urborg), "… except it's legendary" (Adagia): each
//! characteristic the exception names is one of the copy's copiable values (707.9b). A color
//! or creature type it names is instead of the others unless it says "in addition" (the cards'
//! rulings), and the copy doesn't have the abilities that would define what it names (707.9d).
use crate::support::{cite, mana_pool, oracle, paid};
use game::{CardDef, Game, Move, ObjId, Target, Zone};
use game::state::{Answer, Choice, Decision};
use ir::{CardType, Color, Part, Supertype};

fn subtypes(g: &Game, o: ObjId) -> Vec<String> {
    g.seen(o, None).subtypes.iter().map(|s| s.name().to_string()).collect()
}

/// The tokens player 0 controls.
fn tokens(g: &Game) -> Vec<ObjId> {
    g.battlefield.iter().copied().filter(|o| g.obj(*o).token()).filter(|o| g.controller(*o) == 0).collect()
}

/// Player 0 casts `text` as a sorcery at `target`; the token it made.
fn copied_by(text: &str, of: CardDef, zone: Zone) -> (Game, ObjId) {
    let spell = CardDef::new("Copier", "{0}", "Sorcery", text, None).expect("copier");
    let mut g = Game::new(vec![spell, of], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let original = g.put(0, 1, zone);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    let before = tokens(&g);
    g.act(0, Move::Cast { card, targets: vec![vec![Target::Object(original)]] }).unwrap();
    while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    let token = tokens(&g).into_iter().find(|t| !before.contains(t)).expect("a token");
    (g, token)
}

#[test]
fn r707_9b_a_4_4_black_zombie_is_black_and_a_zombie_instead() {
    let elf = CardDef::new("Elf Archer", "{1}{G}", "Creature — Elf Archer", "Reach", Some((1, 2))).expect("elf");
    let (g, token) = copied_by("Create a token that's a copy of target creature card in your graveyard, except it's a 4/4 black Zombie.", elf, Zone::Graveyard);
    cite!(["707.9b"]; assert_eq!((g.power(token), g.toughness(token)), (Some(4), Some(4))));
    cite!(["707.9b"]; assert_eq!(g.seen(token, None).colors, vec![Color::Black]));
    cite!(["707.9b"]; assert_eq!(subtypes(&g, token), vec!["Zombie".to_string()]));
    cite!(["707.2"]; assert!(g.has(token, "Reach") && g.is_a(token, CardType::Creature)));
    cite!(["707.2"]; assert_eq!(g.obj(token).chars.name, "Elf Archer"));
}

#[test]
fn r707_9d_the_copy_has_no_ability_defining_what_the_exception_names() {
    let shape = CardDef::new("Shapeshifter", "{2}{U}", "Creature — Shapeshifter", "Changeling\nThis creature's power and toughness are each equal to the number of cards in your hand.\nFlying", Some((0, 0))).expect("shape");
    let (g, token) = copied_by("Create a token that's a copy of target creature card in your graveyard, except it's a 4/4 black Zombie.", shape, Zone::Graveyard);
    cite!(["707.9d"]; assert_eq!((g.power(token), g.toughness(token)), (Some(4), Some(4))));
    cite!(["707.9d", "702.73a"]; assert_eq!(subtypes(&g, token), vec!["Zombie".to_string()]));
    cite!(["707.9d"]; assert!(!g.has(token, "Changeling") && g.has(token, "Flying")));
}

#[test]
fn r707_9b_in_addition_to_its_other_colors_and_types() {
    let lord = CardDef::new("Elf Lord", "{G}{W}", "Legendary Creature — Elf Noble", "Vigilance", Some((3, 3))).expect("lord");
    let (g, token) = copied_by("Create a token that's a copy of target creature you control, except it isn't legendary and it's a 2/2 black Zombie in addition to its other colors and types.", lord, Zone::Battlefield);
    cite!(["707.9b"]; assert_eq!((g.power(token), g.toughness(token)), (Some(2), Some(2))));
    let colors = g.seen(token, None).colors;
    cite!(["707.9b"]; assert!(colors.contains(&Color::Black) && colors.contains(&Color::Green) && colors.contains(&Color::White)));
    let types = subtypes(&g, token);
    cite!(["707.9b"]; assert!(["Elf", "Noble", "Zombie"].iter().all(|t| types.contains(&t.to_string())), "{types:?}"));
    cite!(["707.9b"]; assert!(!g.seen(token, None).supertypes.contains(&Supertype::Legendary)));
}

#[test]
fn r707_9b_except_its_legendary() {
    let relic = CardDef::new("Relic", "{2}", "Artifact", "{T}: You gain 1 life.", None).expect("relic");
    let (g, token) = copied_by("Create a token that's a copy of target artifact you control, except it's legendary.", relic, Zone::Battlefield);
    cite!(["707.9b"]; assert!(g.seen(token, None).supertypes.contains(&Supertype::Legendary) && g.is_a(token, CardType::Artifact)));
}

#[test]
fn r707_9b_ratadrabik_copies_a_legendary_creature_that_died_as_a_2_2_black_zombie() {
    let lord = CardDef::new("Elf Lord", "{G}", "Legendary Creature — Elf Noble", "", Some((3, 3))).expect("lord");
    let shock = CardDef::new("Shock", "{R}", "Instant", "Shock deals 2 damage to any target.", None).expect("shock");
    let mut g = Game::new(vec![oracle("Ratadrabik of Urborg"), lord, shock], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 2, Zone::Library); } }
    g.put(0, 0, Zone::Battlefield);
    let lord = g.put(0, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let before = tokens(&g);
    for _ in 0..2 {
        let card = g.put(0, 2, Zone::Hand);
        g.players[0].pool = mana_pool("R");
        g.act(0, paid("R", Move::Cast { card, targets: vec![vec![Target::Object(lord)]] })).unwrap();
        while !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
        if !g.battlefield.contains(&lord) { break; }
    }
    let token = tokens(&g).into_iter().find(|t| !before.contains(t)).expect("a token");
    cite!(["707.9b", "603.10a"]; assert_eq!((g.power(token), g.toughness(token)), (Some(2), Some(2))));
    cite!(["707.9b"]; assert!(!g.seen(token, None).supertypes.contains(&Supertype::Legendary)));
    let types = subtypes(&g, token);
    cite!(["707.9b"]; assert!(types.contains(&"Zombie".to_string()) && types.contains(&"Elf".to_string())));
}

#[test]
fn r707_9b_a_noncreature_copy_that_is_a_0_0_fractal_creature_in_addition() {
    let relic = CardDef::new("Relic", "{2}", "Artifact — Clue", "{T}: You gain 1 life.", None).expect("relic");
    let (g, token) = copied_by("Create a token that's a copy of target non-Aura permanent you control, except it's a 0/0 Fractal creature in addition to its other types. Put six +1/+1 counters on it.", relic, Zone::Battlefield);
    cite!(["707.9b"]; assert!(g.is_a(token, CardType::Creature) && g.is_a(token, CardType::Artifact)));
    let types = subtypes(&g, token);
    cite!(["707.9b"]; assert!(types.contains(&"Fractal".to_string()) && types.contains(&"Clue".to_string()), "{types:?}"));
    cite!(["707.9b", "122.1a"]; assert_eq!((g.power(token), g.toughness(token)), (Some(6), Some(6))));
}

#[test]
fn r707_9b_a_4_4_hero_in_addition_to_its_other_types_keeps_its_colors() {
    let lord = CardDef::new("Elf Lord", "{G}", "Legendary Creature — Elf Noble", "", Some((1, 1))).expect("lord");
    let (g, token) = copied_by("Create a token that's a copy of target creature you control, except it's not legendary and it's a 4/4 Hero in addition to its other types.", lord, Zone::Battlefield);
    cite!(["707.9b"]; assert_eq!((g.power(token), g.toughness(token)), (Some(4), Some(4))));
    cite!(["707.9b"]; assert_eq!(g.seen(token, None).colors, vec![Color::Green]));
    let types = subtypes(&g, token);
    cite!(["707.9b"]; assert!(["Elf", "Noble", "Hero"].iter().all(|t| types.contains(&t.to_string())), "{types:?}"));
}

#[test]
fn r707_9b_sakashimas_student_enters_as_a_copy_that_is_also_a_ninja() {
    let elf = CardDef::new("Elf Archer", "{G}", "Creature — Elf Archer", "Reach", Some((1, 2))).expect("elf");
    let mut g = Game::new(vec![oracle("Sakashima's Student"), elf], 2, 20);
    for p in 0..2 { for _ in 0..3 { g.put(p, 1, Zone::Library); } }
    let archer = g.put(1, 1, Zone::Battlefield);
    while g.part != Part::PrecombatMain { g.act(g.priority, Move::Pass).unwrap(); }
    let card = g.put(0, 0, Zone::Hand);
    g.players[0].pool = mana_pool("UUUU");
    g.act(0, paid("UUUU", Move::Cast { card, targets: vec![] })).unwrap();
    while g.decision.is_none() && !g.stack.is_empty() { g.act(g.priority, Move::Pass).unwrap(); }
    assert!(matches!(g.decision, Some(Decision::Choose { player: 0, choice: Choice::Select { .. } })), "{:?}", g.decision);
    g.act(0, Move::Choose(Answer::Objects(vec![archer]))).unwrap();
    let student = g.battlefield.iter().copied().find(|o| g.controller(*o) == 0).expect("student");
    cite!(["707.2"]; assert_eq!((g.obj(student).chars.name.as_str(), g.power(student)), ("Elf Archer", Some(1))));
    let types = subtypes(&g, student);
    cite!(["707.9b"]; assert!(["Elf", "Archer", "Ninja"].iter().all(|t| types.contains(&t.to_string())), "{types:?}"));
}
