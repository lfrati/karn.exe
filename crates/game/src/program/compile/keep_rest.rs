//! "Each player chooses a number of lands they control equal to the number of lands controlled
//! by the player who controls the fewest, then sacrifices the rest. Players discard cards and
//! sacrifice creatures the same way." (Balance): each player in turn order chooses what they
//! keep, knowing the choices made before (101.4); only then is all the rest sacrificed, or
//! discarded, at once (608.2e). Each part is counted as it begins: cards in hand after the
//! lands are gone.
use super::*;

/// What each player keeps, and what is done to the rest.
#[derive(Debug, Clone)]
pub(super) struct Keep {
    /// The kind kept, without whose it is.
    what: ObjectSet,
    /// Of cards in the player's hand, discarding the rest; else of permanents they control,
    /// sacrificing the rest.
    hand: bool,
    many: Many,
    /// "an artifact, a creature, an enchantment, and a land" from among them: one of each, the
    /// same permanent maybe as more than one (Cataclysm's ruling). Empty: of the kind itself.
    each: Vec<ObjectSet>,
}

#[derive(Debug, Clone)]
enum Many {
    Exactly(Amount),
    UpTo(Amount),
    /// "equal to the number of lands controlled by the player who controls the fewest"
    Fewest,
}

fn they(who: &Selector) -> bool {
    who.quant == Quant::Definite(Ref::Anaphor(ir::Anaphor::They)) && who.set == ObjectSet::of(Domain::Player)
        && who.chooser.is_none() && who.random.is_none()
}

fn a_player() -> Selector { Selector::new(Quant::Indefinite(Count::Exactly(Amount::Const(1))), ObjectSet::of(Domain::Player)) }

/// Of these players: the kind, with whose it is.
fn of_whose(what: &ObjectSet, hand: bool, whose: Option<Selector>) -> ObjectSet {
    if hand {
        ObjectSet { zone: Some(ir::ZoneSpec::of(ir::Zone::Hand, Some(whose.unwrap_or_else(|| Selector::new(Quant::All, ObjectSet::of(Domain::Player)))))), ..what.clone() }
    } else {
        ObjectSet { controller: whose.map(|who| ir::Relation { who: Box::new(who), negated: false, past: false }), ..what.clone() }
    }
}

/// "lands they control", "cards in their hand": the kind, and whether it is of a hand.
fn theirs(set: &ObjectSet) -> Option<(ObjectSet, bool)> {
    if set.owner.is_some() || set.caster.is_some() || set.other { return None; }
    match set.domain {
        Domain::Permanent if set.zone.is_none() => {
            let relation = set.controller.as_ref()?;
            (!relation.negated && !relation.past && they(&relation.who)).then(|| (ObjectSet { controller: None, ..set.clone() }, false))
        }
        Domain::Card if set.controller.is_none() => {
            let zone = set.zone.as_ref()?;
            zone.owner_of(ir::Zone::Hand).filter(|who| they(who)).map(|_| (ObjectSet { zone: None, ..set.clone() }, true))
        }
        _ => None,
    }
}

impl Keep {
    /// "Each player chooses three permanents they control, then sacrifices the rest."
    pub(super) fn read(clause: &ir::effect::Clause) -> Option<Keep> {
        clause.subject.as_ref()?;
        let act = &clause.first;
        if clause.may || act.may || !act.mods.is_empty() { return None; }
        let Action::Choose(ir::action::Choice::Objects(objects)) = &act.action else { return None };
        if objects.items.iter().any(|s| s.chooser.is_some() || s.random.is_some()) { return None; }
        let [(_, rest)] = clause.rest.as_slice() else { return None };
        if rest.may || !rest.mods.is_empty() { return None; }
        let (Action::Sacrifice(those) | Action::Discard(those)) = &rest.action else { return None };
        let [those] = those.items.as_slice() else { return None };
        if mention(those)?.taking != Taking::Remainder { return None; }
        if let [_, _, ..] = objects.items.as_slice() {
            return Self::one_of_each(&objects.items).filter(|_| matches!(rest.action, Action::Sacrifice(_)));
        }
        let [kept] = objects.items.as_slice() else { return None };
        let (what, hand) = theirs(&kept.set)?;
        if hand != matches!(rest.action, Action::Discard(_)) { return None; }
        let many = match &kept.quant {
            Quant::Indefinite(Count::Exactly(Amount::LeastCount(of))) =>
                (**of == Amount::Count(Box::new(of_whose(&what, hand, Some(a_player()))))).then_some(Many::Fewest)?,
            Quant::Indefinite(Count::Exactly(n)) => Many::Exactly(n.clone()),
            Quant::Indefinite(Count::UpTo(n)) => Many::UpTo(n.clone()),
            _ => return None,
        };
        Some(Keep { what, hand, many, each: Vec::new() })
    }

    /// "an artifact, a creature, an enchantment, and a land from among the permanents they
    /// control": one of each kind, all from among the same permanents.
    fn one_of_each(items: &[Selector]) -> Option<Keep> {
        let mut among = None;
        let mut each = Vec::new();
        for item in items {
            if item.quant != Quant::Indefinite(Count::Exactly(Amount::Const(1))) || item.set.domain != Domain::Permanent
                || item.set.controller.is_some() || item.set.owner.is_some() || item.set.caster.is_some() || item.set.zone.is_some() || item.set.other {
                return None;
            }
            let ir::Filter::All(parts) = &item.set.filter else { return None };
            let (from, kind): (Vec<_>, Vec<_>) = parts.iter().partition(|f| matches!(f, ir::Filter::Atom(Atom::Among(_))));
            let [ir::Filter::Atom(Atom::Among(from))] = from.as_slice() else { return None };
            if !matches!(from.quant, Quant::Definite(Ref::Anaphor(ir::Anaphor::The { .. }))) || from.chooser.is_some() || from.random.is_some() { return None; }
            if *among.get_or_insert(&from.set) != &from.set { return None; }
            let ir::Filter::All(also) = &from.set.filter else { return None };
            each.push(ObjectSet { filter: ir::Filter::All(kind.into_iter().chain(also).cloned().collect()), ..ObjectSet::of(Domain::Permanent) });
        }
        let (what, false) = theirs(among?)? else { return None };
        Some(Keep { what, hand: false, many: Many::Exactly(Amount::Const(1)), each })
    }

    /// "Players discard cards and sacrifice creatures the same way.": each, as the one
    /// before was done, of this kind.
    pub(super) fn same_way(&self, verb: ir::Verb, set: &ObjectSet) -> Res<Keep> {
        let hand = match verb {
            ir::Verb::Discard => true,
            ir::Verb::Sacrifice => false,
            _ => return unsupported("the same way: of other than discarding or sacrificing the rest"),
        };
        let plain = set.controller.is_none() && set.owner.is_none() && set.caster.is_none() && set.zone.is_none() && !set.other;
        if !self.each.is_empty() { return unsupported("the same way: of one of each kind"); }
        if !plain || set.domain != if hand { Domain::Card } else { Domain::Permanent } {
            return unsupported("the same way: of a kind said with whose it is");
        }
        let many = match &self.many {
            Many::Fewest => Many::Fewest,
            Many::Exactly(n @ Amount::Const(_)) => Many::Exactly(n.clone()),
            Many::UpTo(n @ Amount::Const(_)) => Many::UpTo(n.clone()),
            _ => return unsupported("the same way: of a number said of the kind before"),
        };
        Ok(Keep { what: set.clone(), hand, many, each: Vec::new() })
    }

    pub(super) fn lower(&self, subject: &Subject, support: &Support<'_>, e: &mut Emit, binder: &mut Binder) -> Res<()> {
        // every player, or the one player the text names
        let whose = match subject {
            Subject::Set(set) if *set == ObjectSet::of(Domain::Player) => None,
            Subject::Selector(s) | Subject::Each(s) if matches!(s.quant, Quant::Each | Quant::All) && s.set == ObjectSet::of(Domain::Player) => None,
            Subject::Selector(s) if matches!(s.quant, Quant::Definite(_) | Quant::Target(_)) && s.set.domain == Domain::Player => Some(s.clone()),
            _ => return unsupported("keep and sacrifice the rest: of other than every player or one player"),
        };
        let players = e.subject(Some(subject), support, binder)?;
        let count = match &self.many {
            Many::Exactly(n) => choice::Count::Exactly(quantity(n, support, binder)?),
            Many::UpTo(n) => choice::Count::UpTo(quantity(n, support, binder)?),
            Many::Fewest => choice::Count::Exactly(quantity(&Amount::LeastCount(Box::new(Amount::Count(Box::new(of_whose(&self.what, self.hand, Some(a_player())))))), support, binder)?),
        };
        let action = if !self.each.is_empty() {
            choice::Action::together(self.each.iter().map(|kind| Ok(choice::Action::choose(players.clone(),
                expr::Set::compile(kind, support, &mut binder.scope(support))?, choice::Count::Exactly(expr::Amount::constant(1))))).collect::<Res<_>>()?)?
        } else if self.hand {
            choice::Action::choose_own(players.clone(), Zone::Hand, binder.selection(&self.what, support)?, count)
        } else {
            choice::Action::choose(players.clone(), expr::Set::compile(&self.what, support, &mut binder.scope(support))?, count)
        };
        let (paid, possible, chosen, cards, kept) = (e.slot(), e.slot(), e.slot(), e.slot(), e.slot());
        e.instrs.push(Instr::Choice { action, optional: false, payment: false, paid, possible, chosen: Some(chosen), outcomes: None, actual: None, discarded_before: None });
        e.instrs.push(Instr::Gather { objects: action::Operand::Reference(chosen), out: cards });
        e.instrs.push(Instr::Subjects { cards, out: kept, still_in: None });
        // the rest: each player's own of the kind, but what they chose (701.9a, 701.21a)
        let all = expr::Set::compile(&of_whose(&self.what, self.hand, whose), support, &mut binder.scope(support))?;
        let rest = action::Operand::Except { of: Box::new(action::Operand::All(all)), minus: vec![action::Operand::Reference(kept)] };
        let action = if self.hand { choice::Action::discard_named(players, vec![rest]) } else { choice::Action::sacrifice_named(players, vec![rest]) };
        let (paid, possible) = (e.slot(), e.slot());
        e.instrs.push(Instr::Choice { action, optional: false, payment: false, paid, possible, chosen: None, outcomes: None, actual: None, discarded_before: None });
        Ok(())
    }
}
