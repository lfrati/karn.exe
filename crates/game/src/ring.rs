//! The Ring tempts you (701.54): the player gets the emblem named The Ring if they have none,
//! then chooses a creature they control to be their Ring-bearer. The Ring's abilities grow
//! with how many times it has tempted that player (701.54c): its emblem's text is the one of
//! the [`level`] it has reached, read as any other text is.
use crate::event::Seq;
use crate::{Event, Game, ObjId, PlayerId, Zone};
use std::sync::OnceLock;

/// What the Ring is to one player: their emblem, how many times it has tempted them, and
/// their Ring-bearer with when it became theirs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ring {
    pub tempted: u32,
    pub(crate) emblem: ObjId,
    pub(crate) bearer: Option<(ObjId, Seq)>,
}

impl crate::retention::Trace for Ring {
    fn trace(&self, visit: &mut dyn FnMut(ObjId)) {
        visit(self.emblem);
        if let Some((bearer, _)) = self.bearer { visit(bearer); }
    }
}

/// The Ring's abilities, as 701.54c gives them, each from the number of times it has
/// tempted its player on.
const ABILITIES: [&str; 4] = [
    "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.",
    "Whenever your Ring-bearer attacks, draw a card, then discard a card.",
    "Whenever your Ring-bearer becomes blocked by a creature, that creature's controller sacrifices it at end of combat.",
    "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life.",
];

/// The Ring's text once it has tempted its player `tempted` times: its first ability from
/// the first time, each other from the second, third and fourth time on (701.54c).
pub(crate) fn level(tempted: u32) -> crate::ability::Template {
    static LEVELS: [OnceLock<crate::ability::Template>; 4] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let n = tempted.clamp(1, 4) as usize;
    *crate::token::init(&LEVELS[n - 1], || {
        // only an immutable definition: the emblem object is made by the player's Ring
        let def = crate::CardDef::new("The Ring", "", "", &ABILITIES[..n].join("\n"), None).expect("the Ring's text reads");
        crate::play::check(&def).expect("the Ring's abilities compile");
        crate::ability::Template::keep(def)
    })
}

impl Game {
    /// This player's Ring-bearer: the creature they last chose as the Ring tempted them, while
    /// it is on the battlefield under their control and no other player has gained control of
    /// it since (701.54a, 701.54e).
    pub fn ring_bearer(&self, player: PlayerId) -> Option<ObjId> {
        let (bearer, since) = self.players.get(player)?.ring.as_ref()?.bearer?;
        let object = self.get_object(bearer)?;
        (object.zone == Zone::Battlefield && self.controller(bearer) == player
            && !object.control_acquisitions.others_since(player, since)).then_some(bearer)
    }

    /// Is this permanent some player's Ring-bearer?
    pub(crate) fn is_ring_bearer(&self, object: ObjId) -> bool {
        (0..self.players.len()).any(|p| self.ring_bearer(p) == Some(object))
    }

    /// The creatures this player may choose as the Ring tempts them (701.54a).
    pub(crate) fn ring_bearer_candidates(&self, player: PlayerId) -> Vec<ObjId> {
        self.battlefield.iter().copied()
            .filter(|o| self.controller(*o) == player && self.is_a(*o, ir::CardType::Creature))
            .collect()
    }

    /// The emblem named The Ring, which a player the Ring tempts gets if they have none
    /// (701.54c).
    pub(crate) fn ring_emblem(&mut self, player: PlayerId) -> ObjId {
        if let Some(ring) = &self.players[player].ring { return ring.emblem; }
        let template = level(1);
        let first = self.clock + 1;
        let object = self.new_object(None, template.def().chars(), player, player, Zone::Command);
        self.obj_mut(object).emblem = Some(template);
        self.obj_mut(object).arrived = Some(self.log.end());
        self.log.push(Event::EmblemCreated { object });
        self.stamped_at_once(first);
        self.players[player].ring = Some(Ring { tempted: 0, emblem: object, bearer: None });
        object
    }

    /// The Ring tempts this player, who chose `chosen` (or had no creature to choose): their
    /// Ring-bearer is the chosen creature, and the Ring has tempted them once more, even if no
    /// creature could be chosen (701.54a, 701.54d).
    pub(crate) fn ring_tempts(&mut self, player: PlayerId, chosen: Option<ObjId>) {
        let emblem = self.ring_emblem(player);
        let at = self.log.end();
        let ring = self.players[player].ring.as_mut().expect("the Ring was just made");
        if let Some(chosen) = chosen { ring.bearer = Some((chosen, at)); }
        ring.tempted += 1;
        let tempted = ring.tempted;
        self.obj_mut(emblem).emblem = Some(level(tempted));
        self.log.push(Event::RingTempted { player, bearer: chosen });
    }
}
