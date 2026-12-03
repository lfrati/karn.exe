//! Alternative-cost spells create delayed consequences as they resolve: Warp exiles its
//! permanent (702.185a), Dash returns it to its owner's hand (702.109a), and Blitz has it
//! sacrificed (702.152a).
use crate::{Game,ObjId};
use crate::select::{Ctx,Support};
impl Game {
    /// Was this spell, or the permanent it became, cast for an alternative cost of this
    /// keyword (601.2b): "that creature was cast for its warp cost"? A copy of a spell, and
    /// the token it becomes, has the alternative cost of what it copies but was not cast
    /// (707.10): it has no caster.
    /// Was this spell, or the spell this permanent was, cast with escape (702.138b-c)?
    pub(crate) fn escaped(&self,object:ObjId) -> bool {
        self.obj(object).cast_announcement.as_ref().is_some_and(|a| a.route==crate::announcement::CastRoute::Escape)
    }
    pub(crate) fn cast_for(&self,object:ObjId,keyword:ir::Keyword) -> bool {
        self.obj(object).cast_by.is_some() && self.paid_for(object,keyword)
    }
    /// Is this object's alternative cost, paid or copied, one of this keyword (702.185a,
    /// 702.185c)? A copy of a spell cast for it has its cost paid too (707.10).
    fn paid_for(&self,object:ObjId,keyword:ir::Keyword) -> bool {
        let Some(row)=self.obj(object).alternative else { return false };
        // a row past those it prints is a warp cost an effect gave it ([`Game::given_alternatives`])
        let given=|def:&crate::CardDef| row>=given_base(def) && keyword==crate::keyword::carried().warp;
        // its rows are those its card prints, whatever it now is: a face-down spell's
        // definition prints none, its morph cost being a row of its card (702.37c)
        self.underlying(object).is_some_and(|def| crate::keyword::alternative_rows(def,keyword).contains(&row) || given(def))
    }
    /// The warp costs effects give this card in a hand (613.1f: "Artifact cards and red
    /// creature cards in your hand have warp {2}{R}"), each by a row past those its card
    /// prints, with the plan it is cast for. A warp cost it prints is its own row, not one of
    /// these, though an effect give it the same one too.
    pub(crate) fn given_alternatives(&self,card:ObjId,cast_as:crate::card::CastAs) -> Vec<(usize,crate::Res<crate::cost::Plan>)> {
        self.given_warps(card,cast_as).into_iter().map(|(row,_,plan)| (row,plan)).collect()
    }
    /// The warp ability an effect gives this card in a hand whose cost is this row (613.1f):
    /// what a spell cast for that cost has created its delayed exile, as it was (702.185a).
    pub(crate) fn given_alternative(&self,card:ObjId,cast_as:crate::card::CastAs,row:usize) -> Option<ir::token::KeywordInstance> {
        self.given_warps(card,cast_as).into_iter().find(|(at,_,_)| *at==row).map(|(_,item,_)| item)
    }
    fn given_warps(&self,card:ObjId,cast_as:crate::card::CastAs) -> Vec<(usize,ir::token::KeywordInstance,crate::Res<crate::cost::Plan>)> {
        let Some(def)=self.def(card) else { return Vec::new() };
        let warp=crate::keyword::carried().warp;
        let Ok(spell)=def.spell(cast_as) else { return Vec::new() };
        if self.obj(card).zone!=crate::Zone::Hand { return Vec::new() }
        let Some(seen)=self.cast_seen(card,cast_as) else { return Vec::new() };
        let mut printed:Vec<&ir::token::KeywordInstance>=crate::keyword::of_items(spell).filter(|i| i.keyword==warp).collect();
        let mut out=Vec::new();
        for held in seen.keywords.iter().filter(|h| h.keyword==warp) {
            let item=ir::token::KeywordInstance{keyword:held.keyword,param:held.param.clone()};
            if let Some(i)=printed.iter().position(|p| **p==item) { printed.remove(i); continue; }
            let Some(cost)=crate::keyword::alternative_cost(&item) else { continue };
            let plan=spell.costs.given(spell,&cost);
            out.push((given_base(spell)+out.len(),item,plan));
        }
        out
    }
    /// The resolving spell creates the delayed consequence of its paid alternative cost;
    /// it is independent of enters triggers and later ability loss (702.109a, 702.152a, 702.185a).
    pub(crate) fn alternative_resolved(&mut self,spell:ObjId,permanent:ObjId) {
        let carried = crate::keyword::carried();
        let Some(keyword) = [carried.warp, carried.dash, carried.blitz].into_iter().find(|keyword| self.paid_for(spell, *keyword)) else { return };
        let controller=self.obj(spell).controller;
        let mut ctx=Ctx::for_spell(controller,spell);
        // The paid alternative is the declaring keyword row, not a guessed ability
        // index on the resulting permanent. Granted alternatives have no printed row.
        if let Some(row)=self.obj(spell).alternative {
            let origin=self.copy_origin(spell);
            if self.definition(spell,&origin).is_some_and(|def| crate::keyword::alternative_rows(def,keyword).contains(&row)) {
                ctx=ctx.with_key(crate::binding::AbilityKey{origin,index:row});
            }
        }
        let pattern=crate::trigger::DelayedPattern::step(ir::Step::End,&ir::StepOwner::The{next:true},&Support::runtime(self,&ctx))
            .expect("alternative casting costs watch the next end step");
        let captured=if keyword == carried.warp { crate::program::warp_exile(self,ctx,permanent) }
            else if keyword == carried.blitz { crate::program::blitz_sacrifice(self,ctx,permanent) }
            else { crate::program::dash_return(self,ctx,permanent) };
        self.delayed.push(crate::state::Delayed{source:spell,controller,pattern,subjects:Vec::new(),
            captured,bound:Default::default(),lasts:crate::state::Lasts::Indefinite,once:true});
    }
}

/// The first row past every ability its card prints, its keyword abilities among them.
fn given_base(def:&crate::CardDef) -> usize { def.abilities().len()+def.keyword_abilities.len() }
