//! The Olympus Gazette: Olympus's yearly newspaper about Poseidon's sea. Each issue is put
//! together from the world's history (`crate::history`) for one finished year: what moved in,
//! what died out, who pranked whom and who struck back. This module picks the stories and
//! ranks them; the game writes the words (and the jokes) in every language.
//!
//! Nothing here is saved: an issue is rebuilt from the history whenever it is read, so every
//! past year with records can be read again.

use crate::history::{Mark, Sample};
use crate::{Power, Sim, Start};

/// One story in an issue. The first story of an issue is its front-page lead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Story {
    /// Olympus conceded an endgame, by index.
    Endgame(usize),
    /// The first species of this tier settled.
    NewTier(u8),
    /// The world was made this year.
    Began(Start),
    /// The year's most notable newcomer (highest tier) settled.
    Settled(usize),
    /// A species died out (the highest tier one, if several did).
    DiedOut(usize),
    /// A species fell below what it needs.
    Collapsed(usize),
    /// A species that had died out came back.
    Returned(usize),
    /// The first whale fall.
    WhaleFall,
    /// The god pranked most this year, and how often.
    Pranked {
        god: usize,
        count: u32,
    },
    /// The god whose revenge landed most this year, and how often.
    Meddled {
        god: usize,
        count: u32,
    },
    /// Offerings Poseidon made this year, and the Glory they cost.
    Offerings {
        count: u32,
        glory: f64,
    },
    /// Visits that ended with nobody pranked.
    Snubbed {
        count: u32,
    },
    /// A challenge done, by goal index.
    Challenge(usize),
    PowerUnlocked(Power),
    HeatWaves(u32),
    /// Vents that went cold.
    VentsDied(u32),
    /// A species whose numbers grew most over the year, by this many percent.
    Boom {
        species: usize,
        pct: u32,
    },
    /// Nothing at all worth printing.
    Quiet,
}

/// What one god went through this year.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GodYear {
    pub god: usize,
    pub pranked: u32,
    pub meddled: u32,
    pub offerings: u32,
}

/// One year's paper.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub year: u32,
    /// Lead story first, then the rest by how newsworthy they are.
    pub stories: Vec<Story>,
    /// Gods that were pranked, struck back or were paid off this year, most pranked first.
    pub grudges: Vec<GodYear>,
    /// The year's best prank, for the quote box: a first-time prank if there was one.
    pub quote: Option<usize>,
    /// Species that settled for the first time this year (not the world's founders).
    pub moved_in: Vec<usize>,
    /// Species that died out this year.
    pub died_out: Vec<usize>,
    pub heat_waves: u32,
    /// Glory earned over the year.
    pub glory: f64,
}

/// Most stories in one issue, lead included.
pub const MAX_STORIES: usize = 5;
/// A species must at least double over the year to make the news.
const BOOM_RATIO: f32 = 2.0;
/// ... from at least this much biomass at the start.
const BOOM_MIN: f32 = 0.5;

impl Sim {
    /// Ticks in one year.
    pub fn ticks_per_year(&self) -> u64 {
        self.ticks_per_season() * 4
    }

    /// The year a history entry at `tick` belongs to. Entries are stamped with the tick
    /// count *after* the step that made them, so the year's last step lands on the next
    /// year's first tick and is counted with the year it finished.
    pub fn year_of(&self, tick: u64) -> u32 {
        (tick.saturating_sub(1) / self.ticks_per_year().max(1)) as u32 + 1
    }

    /// The newest year with a paper out (the last finished year), if any.
    pub fn latest_issue_year(&self) -> Option<u32> {
        let y = self.year().saturating_sub(1);
        self.gazette(y).map(|_| y)
    }

    /// The paper for a finished year, or None if the year isn't over yet or came before the
    /// world's records begin.
    pub fn gazette(&self, year: u32) -> Option<Issue> {
        let per = self.ticks_per_year().max(1);
        let end = year as u64 * per;
        let start = end.checked_sub(per)?;
        let h = &self.history;
        if year == 0 || self.tick < end || end <= h.start_tick {
            return None;
        }
        let marks: Vec<(u64, Mark)> = h
            .milestones
            .iter()
            .filter(|m| self.year_of(m.tick) == year)
            .map(|m| (m.tick, m.mark))
            .collect();

        let gods = self.data.gods.gods.len();
        let mut tally: Vec<GodYear> = (0..gods)
            .map(|god| GodYear {
                god,
                ..Default::default()
            })
            .collect();
        let mut snubbed = 0;
        // (prank, first time in this world)
        let mut quote: Option<(usize, bool)> = None;
        let mut moved_in = Vec::new();
        let mut died_out = Vec::new();
        let mut heat_waves = 0;
        let mut vents = 0;
        let mut stories: Vec<(u32, Story)> = Vec::new();
        let tier = |s: usize| self.data.species.get(s).map_or(0, |d| d.tier) as u32;

        for &(tick, m) in &marks {
            match m {
                Mark::Prank(p) => {
                    if let Some(g) = self.prank_god(p) {
                        tally[g].pranked += 1;
                    }
                    // A prank first pulled this year beats a repeat for the quote box.
                    let first = !h
                        .milestones
                        .iter()
                        .any(|e| e.mark == Mark::Prank(p) && self.year_of(e.tick) < year);
                    if quote.is_none_or(|q| first && !q.1) {
                        quote = Some((p, first));
                    }
                }
                Mark::Meddle(g) if g < gods => tally[g].meddled += 1,
                Mark::Offering(g) if g < gods => tally[g].offerings += 1,
                Mark::Snubbed(_) => snubbed += 1,
                // The world's founders came with it: they aren't news.
                Mark::Settled(s) if tick > 0 => moved_in.push(s),
                Mark::DiedOut(s) => died_out.push(s),
                Mark::HeatWave => heat_waves += 1,
                Mark::VentDied(_) => vents += 1,
                Mark::Endgame(e) => stories.push((100, Story::Endgame(e))),
                Mark::NewTier(t) => stories.push((90 + t as u32, Story::NewTier(t))),
                Mark::Began(start) => stories.push((70, Story::Began(start))),
                Mark::WhaleFall(_) => stories.push((75, Story::WhaleFall)),
                Mark::Challenge(g) => stories.push((55, Story::Challenge(g))),
                Mark::PowerUnlocked(p) => stories.push((45, Story::PowerUnlocked(p))),
                Mark::Returned(s) => stories.push((42 + tier(s), Story::Returned(s))),
                Mark::Collapsed(s) => stories.push((30 + tier(s), Story::Collapsed(s))),
                _ => {}
            }
        }
        dedup(&mut moved_in);
        dedup(&mut died_out);

        if let Some(&s) = moved_in.iter().max_by_key(|&&s| tier(s)) {
            stories.push((50 + tier(s), Story::Settled(s)));
        }
        if let Some(&s) = died_out.iter().max_by_key(|&&s| tier(s)) {
            stories.push((80 + tier(s), Story::DiedOut(s)));
        }
        if let Some(g) = tally
            .iter()
            .filter(|g| g.pranked > 0)
            .max_by_key(|g| g.pranked)
        {
            let score = if g.pranked >= 2 { 60 + g.pranked } else { 38 };
            stories.push((
                score,
                Story::Pranked {
                    god: g.god,
                    count: g.pranked,
                },
            ));
        }
        if let Some(g) = tally
            .iter()
            .filter(|g| g.meddled > 0)
            .max_by_key(|g| g.meddled)
        {
            stories.push((
                65,
                Story::Meddled {
                    god: g.god,
                    count: g.meddled,
                },
            ));
        }
        let offerings: u32 = tally.iter().map(|g| g.offerings).sum();
        if offerings > 0 {
            stories.push((
                36,
                Story::Offerings {
                    count: offerings,
                    glory: offerings as f64 * self.data.gods.offering_cost,
                },
            ));
        }
        if snubbed >= 2 {
            stories.push((20, Story::Snubbed { count: snubbed }));
        }
        if heat_waves > 0 {
            stories.push((30, Story::HeatWaves(heat_waves)));
        }
        if vents > 0 {
            stories.push((28, Story::VentsDied(vents)));
        }
        let (s0, s1) = (sample_at(&h.samples, start), sample_at(&h.samples, end));
        // Only species already settled before the year began: a newcomer always "booms".
        let old_hands: Vec<usize> = h
            .milestones
            .iter()
            .filter(|m| m.tick < start || m.tick == 0)
            .filter_map(|m| match m.mark {
                Mark::Settled(s) | Mark::Returned(s) => Some(s),
                _ => None,
            })
            .collect();
        if let (Some(a), Some(b)) = (s0, s1)
            && let Some(boom) = boom(a, b, &old_hands, &moved_in)
        {
            stories.push((40, boom));
        }
        let glory = match (s0, s1) {
            (Some(a), Some(b)) if b.tick > a.tick => (b.earned - a.earned).max(0.0) as f64,
            _ => 0.0,
        };

        // Most newsworthy first; ties keep the order things happened in.
        stories.sort_by_key(|s| std::cmp::Reverse(s.0));
        let mut out: Vec<Story> = Vec::new();
        for (_, s) in stories {
            // One story per kind: the best of each.
            if out
                .iter()
                .any(|o| std::mem::discriminant(o) == std::mem::discriminant(&s))
            {
                continue;
            }
            out.push(s);
            if out.len() == MAX_STORIES {
                break;
            }
        }
        if out.is_empty() {
            out.push(Story::Quiet);
        }
        let mut grudges: Vec<GodYear> = tally
            .into_iter()
            .filter(|g| g.pranked + g.meddled + g.offerings > 0)
            .collect();
        grudges.sort_by(|a, b| b.pranked.cmp(&a.pranked).then(b.meddled.cmp(&a.meddled)));
        Some(Issue {
            year,
            stories: out,
            grudges,
            quote: quote.map(|q| q.0),
            moved_in,
            died_out,
            heat_waves,
            glory,
        })
    }

    fn prank_god(&self, prank: usize) -> Option<usize> {
        let id = &self.data.gods.pranks.get(prank)?.god;
        self.god_index(id)
    }
}

fn dedup(v: &mut Vec<usize>) {
    let mut seen = Vec::new();
    v.retain(|s| {
        let new = !seen.contains(s);
        seen.push(*s);
        new
    });
}

/// The last sample taken at or before `tick`.
fn sample_at(samples: &[Sample], tick: u64) -> Option<&Sample> {
    samples.iter().rev().find(|s| s.tick <= tick)
}

/// The settled species that grew most over the year.
fn boom(a: &Sample, b: &Sample, settled: &[usize], newcomers: &[usize]) -> Option<Story> {
    let mut best: Option<(usize, f32)> = None;
    for (s, (&p0, &p1)) in a.pop.iter().zip(&b.pop).enumerate() {
        if p0 < BOOM_MIN || !settled.contains(&s) || newcomers.contains(&s) {
            continue;
        }
        let ratio = p1 / p0;
        if ratio >= BOOM_RATIO && best.is_none_or(|(_, r)| ratio > r) {
            best = Some((s, ratio));
        }
    }
    best.map(|(species, r)| Story::Boom {
        species,
        pct: ((r - 1.0) * 100.0).round().min(99_999.0) as u32,
    })
}
