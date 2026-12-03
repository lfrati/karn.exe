//! Bounded changes to one proposed damage amount (614.1a), preserving source and recipient.
use super::*;
use ir::effect::Subject;
use ir::statics::{Static, StaticAct, Substitute};
use ir::{Action, Domain, EventAction, Filter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Source {
    filter: expr::Filter,
    controller: Option<expr::Controller>,
    other: bool,
}
impl Source {
    fn compile(s: &Selector, support: &Support<'_>) -> Res<Self> {
        if s.set.domain != Domain::Source
            || !matches!(s.quant, Quant::Indefinite(ir::Count::Exactly(Amount::Const(1))))
            || s.chooser.is_some()
            || s.random.is_some()
            || s.set.zone.is_some()
            || s.set.owner.is_some()
            || s.set.caster.is_some()
        {
            return unsupported("damage replacement: a bounded source description");
        }
        Ok(Self {
            filter: expr::Filter::compile(&s.set.filter, support, &mut linked(support))?,
            controller: s.set.controller.as_ref().map(expr::Controller::compile).transpose()?,
            other: s.set.other,
        })
    }
    pub(crate) fn matches(&self, game: &Game, ctx: &Ctx, source: ObjId) -> bool {
        (!self.other || ctx.source != Some(source))
            && self.controller.is_none_or(|c| c.matches(ctx, game.controller(source)))
            && self.filter.matches(game, ctx, &NoLocals, source.into())
    }
}

fn unqualified(s: &Selector) -> bool {
    s.chooser.is_none()
        && s.random.is_none()
        && s.set.controller.is_none()
        && s.set.owner.is_none()
        && s.set.caster.is_none()
        && s.set.zone.is_none()
        && !s.set.other
}
fn same_source(s: &Selector) -> bool {
    unqualified(s)
        && s.quant == Quant::Definite(Ref::Anaphor(ir::Anaphor::It))
        && s.set.filter == Filter::All(vec![])
        && matches!(s.set.domain, Domain::Object | Domain::Source)
}
fn same_recipient(s: &Selector, to: &[Selector]) -> bool {
    if !unqualified(s) || !matches!(s.quant, Quant::Definite(Ref::Anaphor(ir::Anaphor::That))) {
        return false;
    }
    to.iter().any(|original| s.set == original.set)
}

/// How many counters a damage prevention removes from its permanent afterward (615.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Removed {
    /// "remove a +1/+1 counter from it": one, however much is prevented
    One,
    /// "remove that many +1/+1 counters from it": as many as the damage prevented
    ThatMany,
}

/// What else a permanent's prevention of the damage dealt to it does, immediately afterward
/// (615.5), also when the damage can't be prevented (615.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Absorbed {
    /// "remove a +1/+1 counter (that many +1/+1 counters) from it"
    Remove { counter: String, count: Removed },
    /// "exile that many cards from the top of your library": its controller's
    ExileTop,
}

/// "If damage would be dealt to this creature[ while it has a +1/+1 counter on it], prevent
/// that damage and remove a +1/+1 counter (or that many +1/+1 counters) from it", in one
/// sentence or two. The permanent's own: of no other recipient, by any source.
pub(super) fn absorb(a: &Ability) -> Option<Replacement> {
    use ir::condition::{Condition, Predicate};
    let Ability::Text(Effect(sentences)) = a else { return None };
    let (statement, after) = match sentences.as_slice() {
        [Sentence::Static(statement)] => (statement, None),
        [Sentence::Static(statement), Sentence::Do(after)] => (statement, Some(after)),
        _ => return None,
    };
    let Static::Replacement(r) = statement.as_ref() else { return None };
    let event = r.single_event()?;
    if r.next_time || r.this_turn || r.instead_first || event.counted() || event.during.is_some()
        || event.condition.is_some() || event.cause.is_some() || event.nth_each_turn.is_some()
        || event.except_nth_in_step.is_some() { return None; }
    let [EventAction::IsDealtDamage { kind, excess: false, by }] = event.actions.as_slice() else { return None };
    let this = |s: &Selector| unqualified(s) && s.quant == Quant::Definite(Ref::This);
    let it = |s: &Selector| this(s) || same_source(s);
    let [subject] = event.subjects.as_slice() else { return None };
    if !by.is_empty() || !this(subject) { return None; }
    // "while it has a +1/+1 counter on it"
    let while_counter = match &r.while_ {
        None => None,
        Some(Condition::Is { what, pred: Predicate::Has(Filter::Atom(ir::Atom::Counters { kind: Some(kind), count: ir::Count::AtLeast(Amount::Const(1)) })), negated: false })
            if it(what) => Some(kind.0.clone()),
        Some(_) => return None,
    };
    let Substitute::Body(body) = &r.with else { return None };
    let first = &body.first;
    if !body.rest.is_empty() || first.subject.is_some() || first.may || first.also || first.first.may || !first.first.mods.is_empty() { return None; }
    let Action::Prevent(prevention) = &first.first.action else { return None };
    if *prevention != (ir::Prevention { amount: ir::Prevented::That, kind: ir::event::DamageKind::Any, to: None, by: None, to_or_by: false, this_turn: None }) { return None; }
    let removal = match (first.rest.as_slice(), after) {
        ([(ir::effect::Join::And, act)], None) => act,
        ([], Some(after)) if after.rest.is_empty() && after.first.subject.is_none() && !after.first.may && !after.first.also
            && after.first.rest.is_empty() => &after.first.first,
        _ => return None,
    };
    if removal.may || !removal.mods.is_empty() { return None; }
    let after = match &removal.action {
        Action::RemoveCounters { count: ir::CounterCount::Exactly(count), kind: Some(counter), from: Some(from), among: false } if it(from) => {
            let count = match count {
                Amount::Const(1) => Removed::One,
                Amount::That { many: true } => Removed::ThatMany,
                _ => return None,
            };
            Absorbed::Remove { counter: counter.0.clone(), count }
        }
        // "exile that many cards from the top of your library"
        Action::Exile(cards) => {
            let [top] = cards.items.as_slice() else { return None };
            let zone = top.set.zone.as_ref()?;
            if top.quant != Quant::The || top.set.domain != ir::Domain::Card || top.set.filter != Filter::All(Vec::new())
                || top.set.controller.is_some() || top.set.owner.is_some() || top.set.caster.is_some() || top.set.other
                || top.chooser.is_some() || top.random.is_some()
                || zone.zones.items != [ir::Zone::Library] || !zone.owner.as_deref().is_some_and(crate::select::is_you)
                || zone.slice != Some(ir::Slice::Top(Amount::That { many: true })) { return None; }
            Absorbed::ExileTop
        }
        _ => return None,
    };
    Some(Replacement::Absorb { kind: *kind, while_counter, after })
}

pub(super) fn compile(a: &Ability, support: &Support<'_>) -> Option<Res<Replacement>> {
    let Ability::Text(Effect(sentences)) = a else { return None };
    let [Sentence::Static(statement)] = sentences.as_slice() else { return None };
    let Static::Replacement(r) = statement.as_ref() else { return None };
    let event = r.single_event()?;
    let [EventAction::DealsDamage { kind, amount: None, to: Some(to) }] = event.actions.as_slice() else {
        return None;
    };
    Some((|| {
        if r.next_time
            || r.this_turn
            || r.instead_first
            || r.while_.is_some()
            || event.counted()
            || event.during.is_some()
            || event.condition.is_some()
            || event.cause.is_some()
        {
            return unsupported("damage replacement: only unconditional amount changes");
        }
        let [source] = event.subjects.as_slice() else {
            return unsupported("damage replacement: one source");
        };
        let Substitute::Body(body) = &r.with else {
            return unsupported("damage replacement: preserve the damage recipient");
        };
        let clause = &body.first;
        if !body.rest.is_empty()
            || clause.may
            || clause.also
            || !clause.rest.is_empty()
            || clause.first.may
            || clause.first.mods.as_slice() != [ir::Modifier::Instead]
        {
            return unsupported("damage replacement: one amount change");
        }
        let Some(Subject::Selector(actor)) = &clause.subject else {
            return unsupported("damage replacement: same source");
        };
        if !same_source(actor) {
            return unsupported("damage replacement: same source");
        }
        let amount = match &clause.first.action {
            Action::Static(act) => match act.as_ref() {
                StaticAct::DealsToSame(n) => n,
                _ => return unsupported("damage replacement: amount only"),
            },
            Action::DealDamage(hits) => {
                let [hit] = hits.as_slice() else {
                    return unsupported("damage replacement: one hit");
                };
                if hit.amount_after_targets || hit.to.items.len() != 1 || !same_recipient(&hit.to.items[0], &to.items) {
                    return unsupported("damage replacement: same recipient");
                }
                &hit.amount
            }
            _ => return unsupported("damage replacement: amount only"),
        };
        let that = |n: &Amount| matches!(n, Amount::That { many: false });
        let change = match amount {
            Amount::Plus(a, b) if that(a) => match b.as_ref() {
                Amount::Const(n) => CounterChange::Plus(*n),
                _ => return unsupported("damage replacement: constant addition"),
            },
            Amount::Multiple(k, n) if that(n) => CounterChange::Times(*k),
            _ => return unsupported("damage replacement: constant plus or multiple of that damage"),
        };
        if to.items.is_empty() {
            return unsupported("damage replacement: recipient");
        }
        let to = to
            .items
            .iter()
            .map(|s| {
                crate::event::damage_recipient_ok(&s.set)?;
                Noun::compile(s, support)
            })
            .collect::<Res<Vec<_>>>()?;
        Ok(Replacement::Damage { from: Source::compile(source, support)?, to, kind: *kind, change })
    })())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_full_cards_lower_damage_amount_replacements() {
        for name in ["Embermaw Hellion", "Torbran, Thane of Red Fell", "Furnace of Rath"] {
            let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
            let def = CardDef::from_faces(CardDef::catalog(&faces).get(name).unwrap()).unwrap();
            assert!(
                def.replacements.iter().any(|r| matches!(r.result, Ok(Replacement::Damage { .. }))),
                "{name}: {:?} {:?}",
                def.replacements,
                def.abilities
            );
        }
    }
    #[test]
    fn source_applicability_uses_lki_controller_color_and_another() {
        let faces = oracle::corpus::load(&oracle::corpus::default_path()).unwrap();
        let hellion = CardDef::from_faces(CardDef::catalog(&faces).get("Embermaw Hellion").unwrap()).unwrap();
        let red = CardDef::new("Red", "{R}", "Creature", "", Some((3, 3))).unwrap();
        let blue = CardDef::new("Blue", "{U}", "Creature", "", Some((3, 3))).unwrap();
        let mut g = Game::new(vec![hellion, red, blue], 2, 20);
        let provider = g.put(0, 0, crate::Zone::Battlefield);
        let source = g.put(0, 1, crate::Zone::Battlefield);
        let wrong_controller = g.put(1, 1, crate::Zone::Battlefield);
        let wrong_color = g.put(0, 2, crate::Zone::Battlefield);
        let Replacement::Damage { from, .. } = g.defs[0].replacements[0].result.as_ref().unwrap() else {
            panic!("modifier");
        };
        let from = from.clone();
        let ctx = Ctx::new(0, provider);
        assert!(from.matches(&g, &ctx, source));
        assert!(!from.matches(&g, &ctx, provider));
        assert!(!from.matches(&g, &ctx, wrong_controller));
        assert!(!from.matches(&g, &ctx, wrong_color));
        g.move_to(source, crate::Zone::Graveyard, 0);
        assert_eq!(g.obj(source).zone, crate::Zone::Gone);
        assert!(from.matches(&g, &ctx, source), "departed incarnation keeps its red/controller facts");
    }
    #[test]
    fn unsupported_damage_substitutions_are_not_admitted() {
        for (text, reason) in [
            ("If a source would deal damage to a player, it deals that much damage plus X instead.", "damage replacement: constant addition"),
            ("If a source would deal damage to a player, it deals 3 damage instead.", "damage replacement: constant plus or multiple of that damage"),
            ("If a source would deal damage to a player, it deals that much damage plus 1 to target creature instead.", "damage replacement: same recipient"),
            ("If a source would deal damage to a player, it deals that much damage plus 1 to that creature instead.", "damage replacement: same recipient"),
            ("If a source would deal damage to a player this turn, it deals double that damage instead.", "damage replacement: only unconditional amount changes"),
        ] {
            let def = CardDef::new("Bound", "{0}", "Enchantment", text, None).unwrap_or_else(|error| panic!("{text}: {error}"));
            assert_eq!(crate::play::check(&def).unwrap_err().0, reason, "{text}");
        }
    }
}
