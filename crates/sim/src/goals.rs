//! Olympus's challenges: optional goals that guide a new Poseidon and pay out Glory.

use crate::defs::Branch;
use crate::engine::{Power, Sim, SimEvent, SpeciesState, Start};
use serde::{Deserialize, Serialize};

/// What a goal asks for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GoalKind {
    /// At least this many species established at once.
    Established(usize),
    /// Any species of this tier established.
    Tier(u8),
    /// This species established.
    Species(String),
    /// At least this many active vents at once.
    ActiveVents(usize),
    /// At least this many species established in each of the two deep-water branches.
    BothBranches(usize),
    /// At least this many species established in every branch.
    AllBranches(usize),
    /// Every power used at least once.
    AllPowers,
    /// This power used at least once.
    UsePower(Power),
    /// At least this many species established in one branch.
    Branch(Branch, usize),
    /// Creatures pranked the gods this many times this game.
    Pranks(usize),
    /// This many offerings made to calm a god.
    Offerings(usize),
}

/// One goal from `goals.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoalDef {
    pub id: String,
    pub title: String,
    pub text: String,
    pub kind: GoalKind,
    pub reward: f64,
    /// What Triton says when it is done.
    pub done_line: String,
    /// Starts this goal applies to. Empty means every start.
    #[serde(default)]
    pub starts: Vec<Start>,
}

/// File layout of `goals.ron`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GoalsFile {
    pub goals: Vec<GoalDef>,
}

/// How many unfinished goals are shown at once.
pub const ACTIVE_GOALS: usize = 3;

impl Sim {
    fn goal_met(&self, kind: &GoalKind) -> bool {
        let est = |s: usize| self.rules[s].state == SpeciesState::Established;
        let n = self.data.species.len();
        match kind {
            GoalKind::Established(k) => self.established_count() >= *k,
            GoalKind::Tier(t) => (0..n).any(|s| est(s) && self.data.species[s].tier == *t),
            GoalKind::Species(id) => self.species_index(id).is_some_and(est),
            GoalKind::ActiveVents(k) => self.world.vents.iter().filter(|v| v.active).count() >= *k,
            GoalKind::BothBranches(k) => [Branch::Vents, Branch::OpenOcean].iter().all(|b| {
                (0..n)
                    .filter(|&s| est(s) && self.data.species[s].branch == *b)
                    .count()
                    >= *k
            }),
            GoalKind::AllBranches(k) => Branch::CLASSIC.iter().all(|b| {
                (0..n)
                    .filter(|&s| est(s) && self.data.species[s].branch == *b)
                    .count()
                    >= *k
            }),
            GoalKind::AllPowers => Power::BASIC.iter().all(|p| self.powers_used[p.index()]),
            GoalKind::UsePower(p) => self.powers_used[p.index()],
            GoalKind::Branch(b, k) => {
                (0..n)
                    .filter(|&s| est(s) && self.data.species[s].branch == *b)
                    .count()
                    >= *k
            }
            GoalKind::Pranks(k) => self.pranks_played() >= *k,
            GoalKind::Offerings(k) => self.olympus.offerings as usize >= *k,
        }
    }

    /// Pranks played this game.
    pub fn pranks_played(&self) -> usize {
        self.olympus.pranks_done.iter().map(|&n| n as usize).sum()
    }

    /// How far along a goal is, as (have, need), for a progress bar.
    pub fn goal_progress(&self, g: usize) -> (usize, usize) {
        let est = |s: usize| self.rules[s].state == SpeciesState::Established;
        let n = self.data.species.len();
        let count_in = |b: Branch| {
            (0..n)
                .filter(|&s| est(s) && self.data.species[s].branch == b)
                .count()
        };
        let Some(def) = self.data.goals.get(g) else {
            return (0, 1);
        };
        if self.goals_done.get(g).copied().unwrap_or(false) {
            return (1, 1);
        }
        match &def.kind {
            GoalKind::Established(k) => (self.established_count().min(*k), *k),
            GoalKind::Tier(_) | GoalKind::Species(_) | GoalKind::UsePower(_) => {
                (usize::from(self.goal_met(&def.kind)), 1)
            }
            GoalKind::ActiveVents(k) => (
                self.world.vents.iter().filter(|v| v.active).count().min(*k),
                *k,
            ),
            GoalKind::BothBranches(k) => {
                let have: usize = [Branch::Vents, Branch::OpenOcean]
                    .iter()
                    .map(|b| count_in(*b).min(*k))
                    .sum();
                (have, k * 2)
            }
            GoalKind::AllBranches(k) => {
                let have: usize = Branch::CLASSIC.iter().map(|b| count_in(*b).min(*k)).sum();
                (have, k * Branch::CLASSIC.len())
            }
            GoalKind::Branch(b, k) => (count_in(*b).min(*k), *k),
            GoalKind::Pranks(k) => (self.pranks_played().min(*k), *k),
            GoalKind::Offerings(k) => ((self.olympus.offerings as usize).min(*k), *k),
            GoalKind::AllPowers => (
                Power::BASIC
                    .iter()
                    .filter(|p| self.powers_used[p.index()])
                    .count(),
                Power::BASIC.len(),
            ),
        }
    }

    /// Does this goal apply to the start this game began on?
    pub fn goal_applies(&self, g: usize) -> bool {
        self.data
            .goals
            .get(g)
            .is_some_and(|d| d.starts.is_empty() || d.starts.contains(&self.start))
    }

    /// Indices of the goals currently shown (the first few unfinished ones for this start).
    pub fn active_goals(&self) -> Vec<usize> {
        (0..self.data.goals.len())
            .filter(|&g| self.goal_applies(g))
            .filter(|&g| !self.goals_done.get(g).copied().unwrap_or(false))
            .take(ACTIVE_GOALS)
            .collect()
    }

    /// Complete any goal for this start whose condition holds. Called at season end and after powers.
    pub(crate) fn check_goals(&mut self) {
        if self.goals_done.len() != self.data.goals.len() {
            self.goals_done.resize(self.data.goals.len(), false);
        }
        // Every goal for this start counts as soon as it is met, even before it is shown, so
        // one hard goal can't hold up the rest. They are still shown in order.
        for g in 0..self.data.goals.len() {
            if !self.goal_applies(g) || self.goals_done[g] {
                continue;
            }
            let def = &self.data.goals[g];
            if self.goal_met(&def.kind) {
                self.goals_done[g] = true;
                self.glory += def.reward;
                self.events.push(SimEvent::GoalCompleted { goal: g });
            }
        }
        self.check_unlocks();
        self.check_endgames();
    }
}
