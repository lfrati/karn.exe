//! Turn scheduling (500.7) and decision authority (723). Neither changes object control.
//! Pending next-turn anchors name players, not source objects or predicted turn numbers.
use crate::{Game, PlayerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor(pub(crate) u32);

/// An extra turn created by an effect, independent of the ordinal of turns actually taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CreatedTurnId(pub(crate) u32);

#[derive(Debug, Clone)]
struct CreatedTurn {
    id: CreatedTurnId,
    player: PlayerId,
    rules: Vec<crate::restrict::Rule>,
}

#[derive(Debug, Clone)]
struct Pending {
    anchor: Anchor,
    player: PlayerId,
    controller: PlayerId,
    after: Vec<CreatedTurn>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Schedule {
    next: u32,
    normal_from: PlayerId,
    extra: bool,
    /// Stack order: the latest created extra turn is first (500.7).
    turns: Vec<CreatedTurn>,
    current: Option<CreatedTurn>,
    pending: Vec<Pending>,
    control: Option<(PlayerId, PlayerId)>,
}

impl Game {
    /// Verified ordinary future: allocator identities and an obsolete normal cursor
    /// are irrelevant; an extra turn in progress is not (500.7).
    pub(crate) fn ordinary_turn_schedule(&self) -> bool {
        let schedule=&self.turn_schedule;
        !schedule.extra && schedule.current.is_none() && schedule.turns.is_empty()
            && schedule.pending.is_empty() && schedule.control.is_none()
    }

    /// Actual player making choices, independently of whose resources/actions they are.
    pub fn decision_maker(&self, player: PlayerId) -> PlayerId {
        self.turn_schedule
            .control
            .filter(|(on, by)| *on == player && !self.players[*by].lost)
            .map_or(player, |(_, by)| by)
    }
    /// Visibility is shared with the controlled player, never transferred (723.4).
    pub fn shares_information(&self, viewer: PlayerId, player: PlayerId) -> bool {
        viewer == player || self.decision_maker(player) == viewer
    }
    /// Rules actor of the pending decision, or player with priority. No option search.
    pub fn decision_actor(&self) -> PlayerId {
        use crate::state::Decision;
        match &self.decision {
            Some(
                Decision::Targets { player, .. }
                | Decision::Announced { player, .. }
                | Decision::Modes { player, .. }
                | Decision::Order { player, .. }
                | Decision::Payment { player, .. }
                | Decision::Discard { player, .. }
                | Decision::Mulligan { player }
                | Decision::Bottom { player, .. }
                | Decision::Attackers { player }
                | Decision::Blockers { player }
                | Decision::Divide { player, .. }
                | Decision::Choose { player, .. },
            ) => *player,
            None => self.priority,
        }
    }
    pub(crate) fn control_next_turn(&mut self, player: PlayerId, controller: PlayerId) -> Anchor {
        let state = self.state_mut();
        let schedule = &mut state.turn_schedule;
        let anchor = Anchor(schedule.next);
        schedule.next = schedule.next.checked_add(1).expect("turn anchor identity exhausted");
        schedule.pending.push(Pending { anchor, player, controller, after: Vec::new() });
        anchor
    }
    pub(crate) fn extra_turn(&mut self, player: PlayerId, after: Option<Anchor>) -> Option<CreatedTurnId> {
        if self.players[player].lost { return None; }
        let schedule = &mut self.state_mut().turn_schedule;
        let id = CreatedTurnId(schedule.next);
        schedule.next = schedule.next.checked_add(1).expect("turn identity exhausted");
        let turn = CreatedTurn { id, player, rules: Vec::new() };
        if let Some(anchor) = after {
            schedule.pending.iter_mut().find(|p| p.anchor == anchor)?.after.push(turn);
        } else {
            schedule.turns.push(turn);
        }
        Some(id)
    }
    /// A resolved instruction names the exact created occurrence, not its player's next turn.
    pub(crate) fn rule_during_created_turn(&mut self, id: CreatedTurnId, rule: crate::restrict::Rule) {
        let schedule = &mut self.state_mut().turn_schedule;
        if let Some(turn) = schedule.turns.iter_mut().chain(schedule.pending.iter_mut().flat_map(|p| &mut p.after)).find(|t| t.id == id) {
            turn.rules.push(rule);
        }
    }
    pub(crate) fn created_turn_rules(&self) -> impl Iterator<Item = &crate::restrict::Rule> {
        self.turn_schedule.current.iter().flat_map(|t| &t.rules)
    }
    /// End the old control only when the next turn begins (723.1), then select an actual
    /// turn. Extra turns preserve the ordinary turn-order cursor, including multiplayer.
    /// None: the player whose turn it would be is choosing whether to skip it (614.10).
    pub(crate) fn next_scheduled_turn(&mut self) -> crate::Res<Option<PlayerId>> {
        let state = self.state_mut();
        let schedule = &mut state.turn_schedule;
        schedule.current = None;
        if !schedule.extra { schedule.normal_from = state.active; }
        // the players who have left the game whose turns would have begun here (800.4m)
        self.select_turn(Vec::new())
    }

    /// A turn that would begin is skipped: the next one is looked for after it (614.10a).
    pub(crate) fn turn_skipped(&mut self, candidate: PlayerId) {
        let schedule = &mut self.state_mut().turn_schedule;
        schedule.current = None;
        if !schedule.extra { schedule.normal_from = candidate; }
    }

    /// Its player chose not to skip this turn: what else replaces its beginning does.
    pub(crate) fn turn_declined(&mut self, candidate: PlayerId, passed: Vec<PlayerId>) -> crate::Res<Option<PlayerId>> {
        let extra = self.turn_schedule.extra;
        if self.turn_skips(candidate, extra).1 {
            self.turn_skipped(candidate);
            return self.select_turn(passed);
        }
        Ok(Some(self.turn_selected(candidate, passed)))
    }

    pub(crate) fn select_turn(&mut self, mut passed: Vec<PlayerId>) -> crate::Res<Option<PlayerId>> {
        let next = loop {
            let candidate = {
                let state = self.state_mut();
                let schedule = &mut state.turn_schedule;
                if let Some(turn) = schedule.turns.pop() {
                    if state.players[turn.player].lost { passed.push(turn.player); continue; }
                    schedule.extra = true;
                    let player = turn.player;
                    schedule.current = Some(turn);
                    player
                } else {
                    schedule.extra = false;
                    let n = state.players.len();
                    let from = schedule.normal_from;
                    passed.extend((1..=n).map(|i| (from + i) % n).take_while(|p| state.players[*p].lost));
                    (1..=n).map(|i| (from + i) % n)
                        .find(|p| !state.players[*p].lost).unwrap_or(state.active)
                }
            };
            // A skipped turn never begins: next-turn anchors remain waiting (614.10a).
            let extra = self.turn_schedule.extra;
            let (optional, skipped) = self.turn_skips(candidate, extra);
            if !optional.is_empty() {
                if self.skips.iter().any(|s| s.player == candidate && s.what == crate::turn::Occurrence::Turn) {
                    return crate::unsupported("a turn both a resolved skip effect and a permanent's replacement may skip: which applies is its player's choice (616.1)");
                }
                // "you may skip that turn instead": asked before it begins (614.10, 616.1)
                self.procedures.push(crate::procedure::Procedure::TurnSkip { player: candidate, among: optional.clone(), passed, answer: None });
                self.decision = Some(crate::state::Decision::Choose { player: candidate, choice: crate::state::Choice::Select { among: optional, min: 0, max: 1 } });
                return Ok(None);
            }
            if self.skip_turn_candidate(candidate) || skipped {
                self.turn_skipped(candidate);
                continue;
            }
            break candidate;
        };
        Ok(Some(self.turn_selected(next, passed)))
    }

    /// The turn that begins: control and the turns waiting for it (723.1, 500.7).
    fn turn_selected(&mut self, next: PlayerId, passed: Vec<PlayerId>) -> PlayerId {
        let state = self.state_mut();
        let schedule = &mut state.turn_schedule;
        schedule.control = None;
        // All effects waiting for this player's next actual turn apply to this same turn.
        // The last control wins; extra turns made by each effect remain independent.
        let mut remaining = Vec::new();
        for pending in std::mem::take(&mut schedule.pending) {
            if state.players[pending.player].lost { continue; }
            if pending.player == next {
                if !state.players[pending.controller].lost { schedule.control = Some((next, pending.controller)); }
                schedule.turns.extend(pending.after);
            } else { remaining.push(pending); }
        }
        schedule.pending = remaining;
        for player in passed { self.end_until_next_turn_of(player); }
        next
    }
}
