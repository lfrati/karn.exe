//! Day and night (731): designations the game gains through the daybound and nightbound
//! keywords and changes in each untap step, and the permanents those keywords turn over as it
//! does (702.145).
use crate::event::Event;
use crate::{Game, ObjId, PlayerId};

/// The game's day/night designation: once it has one, it always has exactly one (731.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Time { Day, Night }
impl Time {
    pub fn name(self) -> &'static str { match self { Self::Day => "day", Self::Night => "night" } }
}

/// The designation, and the spells the active player has cast this turn: what the next untap
/// step asks of the turn before it (502.2, 731.2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayNight {
    pub now: Option<Time>,
    /// The turn the casts were counted in, and how many the active player cast in it.
    casts: (u32, u32),
}

/// Does a definition print this keyword: daybound on a front face, nightbound on a back face?
pub(crate) fn prints(def: &crate::CardDef, keyword: &str) -> bool {
    crate::keyword::of_items(def).any(|item| item.keyword.name() == keyword)
}

impl Game {
    pub fn day_night(&self) -> Option<Time> { self.day_night.now }

    /// A spell was cast: the active player's casts are counted for the next untap step (731.2).
    pub(crate) fn count_cast(&mut self, by: PlayerId) {
        if by != self.active { return; }
        let (turn, count) = self.day_night.casts;
        self.day_night.casts = (self.turn, if turn == self.turn { count + 1 } else { 1 });
    }

    /// The untap step's second part (502.2): day becomes night when the previous turn's active
    /// player cast no spells that turn, and night becomes day when they cast two or more. With
    /// neither, nothing is checked (731.2c).
    pub(crate) fn untap_step_day_night(&mut self) {
        let (turn, count) = self.day_night.casts;
        let casts = if turn + 1 == self.turn { count } else { 0 };
        match self.day_night.now {
            Some(Time::Day) if casts == 0 => { self.becomes(Time::Night); }
            Some(Time::Night) if casts >= 2 => { self.becomes(Time::Day); }
            _ => {}
        }
    }

    /// It becomes day or night (731.1). As it does, daybound permanents front face up turn
    /// over at night, and nightbound ones back face up at day (702.145b, e).
    pub(crate) fn becomes(&mut self, time: Time) -> bool {
        if self.day_night.now == Some(time) { return false; }
        let was = self.day_night.now.replace(time);
        self.event_log_mut().push(Event::DayNight { now: time, was });
        self.turn_bound();
        true
    }

    /// Each permanent its keyword says is on the wrong face is transformed by its controller
    /// at once, not as a state-based action (702.145c, f).
    fn turn_bound(&mut self) -> bool {
        let keyword = match self.day_night.now { Some(Time::Night) => "Daybound", Some(Time::Day) => "Nightbound", None => return false };
        let back = keyword == "Nightbound";
        let turning: Vec<ObjId> = self.battlefield.iter().copied()
            .filter(|o| self.obj(*o).transformed == back && self.has(*o, keyword)).collect();
        let mut any = false;
        for o in turning { any |= self.turn_over(o); }
        any
    }

    /// Whenever a player controls a daybound permanent and it is neither day nor night, it
    /// becomes day; with a nightbound one and no daybound one, night (702.145d, g); and the
    /// permanents on the wrong face turn over (702.145c, f). Checked with the state-based
    /// actions; it is not one of them.
    pub(crate) fn day_night_check(&mut self) -> bool {
        if self.day_night.now.is_none() {
            // no effect gives either keyword, so with no definition of this game printing one
            // (a copy's too is one of them), no permanent has one: the abilities of every
            // permanent are not asked, at each check of the state-based actions
            let printed = |k: &str| self.defs.iter().any(|d| prints(d, k) || d.back().is_some_and(|b| prints(b, k)));
            if !printed("Daybound") && !printed("Nightbound") { return false; }
            let with = |k: &str| self.battlefield.iter().any(|o| self.has(*o, k));
            if with("Daybound") { return self.becomes(Time::Day); }
            if with("Nightbound") { return self.becomes(Time::Night); }
            return false;
        }
        self.turn_bound()
    }

    /// Does a double-faced card or token entering front face up enter transformed instead,
    /// because it is night and its front face has daybound (702.145b)?
    pub(crate) fn enters_at_night(&self, front: Option<&crate::CardDef>, double: bool) -> bool {
        self.day_night.now == Some(Time::Night) && double && front.is_some_and(|def| prints(def, "Daybound"))
    }
}
