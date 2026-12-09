//! The night run's report (design document, section 12: "Ulus başına kazanma oranı, ortalama maç
//! süresi ve çağ geçiş dakikaları raporlanır. Hedef: her ulus %45–55 kazanma oranı"), written as
//! `report.md` beside the records. A match with no winner counts half a win to each side. Beside
//! the nations: the seats, the personalities and the maps, to tell a nation's strength from theirs.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::MatchRecord;
use crate::data::Age;

/// The win rate the design document aims every nation at, and the band the vertical slice's gate
/// allows (phase 5: "hiçbir ulus %40'ın altında veya %60'ın üstünde değil").
const AIM: (f32, f32) = (0.45, 0.55);
const GATE: (f32, f32) = (0.40, 0.60);

/// Wins, counting a match no one won half to each side, over the matches played.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub played: u32,
    pub wins: f32,
}

impl Tally {
    fn add(&mut self, won: Option<bool>) {
        self.played += 1;
        self.wins += match won {
            Some(true) => 1.0,
            Some(false) => 0.0,
            None => 0.5,
        };
    }

    pub fn rate(&self) -> f32 {
        if self.played == 0 {
            0.0
        } else {
            self.wins / self.played as f32
        }
    }
}

/// The report's numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub matches: u32,
    pub undecided: u32,
    /// How the decided matches were won, and how many each way.
    pub how: BTreeMap<String, u32>,
    /// The mean length of every match, and of the decided ones, minutes.
    pub mean_minutes: f32,
    pub mean_decided: f32,
    pub nations: BTreeMap<String, Tally>,
    /// The first seat's and the second's.
    pub seats: BTreeMap<u8, Tally>,
    pub personalities: BTreeMap<String, Tally>,
    pub templates: BTreeMap<String, BTreeMap<String, Tally>>,
    /// By nation and age: how many of its players reached it, and their mean minute.
    pub ages: BTreeMap<String, BTreeMap<Age, (u32, f32)>>,
    /// At each sample (every `SAMPLE_MINUTES`), of the players still playing: how many, the mean
    /// regions they held and the mean points they had.
    pub samples: Vec<(u32, f32, f32)>,
}

impl Summary {
    pub fn of(records: &[MatchRecord]) -> Self {
        let mut s = Summary {
            matches: records.len() as u32,
            ..Default::default()
        };
        let mut minutes = Vec::new();
        let mut decided = Vec::new();
        let mut age_minutes: BTreeMap<String, BTreeMap<Age, Vec<f32>>> = BTreeMap::new();
        for r in records {
            minutes.push(r.minutes);
            match &r.how {
                Some(how) => {
                    decided.push(r.minutes);
                    *s.how.entry(how.clone()).or_default() += 1;
                }
                None => s.undecided += 1,
            }
            for p in &r.players {
                let won = r.winner.map(|w| w == p.seat);
                s.nations.entry(p.nation.clone()).or_default().add(won);
                s.seats.entry(p.seat).or_default().add(won);
                s.personalities
                    .entry(p.personality.clone())
                    .or_default()
                    .add(won);
                s.templates
                    .entry(r.template.clone())
                    .or_default()
                    .entry(p.nation.clone())
                    .or_default()
                    .add(won);
                let by_age = age_minutes.entry(p.nation.clone()).or_default();
                for (age, minute) in &p.ages {
                    by_age.entry(*age).or_default().push(*minute);
                }
            }
        }
        let longest = records
            .iter()
            .flat_map(|r| r.players.iter().map(|p| p.held.len()))
            .max()
            .unwrap_or(0);
        s.samples = (0..longest)
            .map(|k| {
                let at: Vec<(u8, u32)> = records
                    .iter()
                    .flat_map(|r| r.players.iter())
                    .filter_map(|p| Some((*p.held.get(k)?, *p.points_at.get(k)?)))
                    .collect();
                let n = at.len().max(1) as f32;
                (
                    at.len() as u32,
                    at.iter().map(|(h, _)| f32::from(*h)).sum::<f32>() / n,
                    at.iter().map(|(_, q)| *q as f32).sum::<f32>() / n,
                )
            })
            .collect();
        let mean = |v: &[f32]| {
            if v.is_empty() {
                0.0
            } else {
                v.iter().sum::<f32>() / v.len() as f32
            }
        };
        s.mean_minutes = mean(&minutes);
        s.mean_decided = mean(&decided);
        s.ages = age_minutes
            .into_iter()
            .map(|(n, a)| {
                (
                    n,
                    a.into_iter()
                        .map(|(age, m)| (age, (m.len() as u32, mean(&m))))
                        .collect(),
                )
            })
            .collect();
        s
    }

    /// The nations whose win rate is outside the gate's band.
    pub fn outside_gate(&self) -> Vec<&str> {
        self.nations
            .iter()
            .filter(|(_, t)| !(GATE.0..=GATE.1).contains(&t.rate()))
            .map(|(n, _)| n.as_str())
            .collect()
    }

    /// The report, in Markdown.
    pub fn markdown(&self, minutes_cap: u32) -> String {
        let pct = |t: &Tally| format!("{:.0}%", t.rate() * 100.0);
        let mut out = String::new();
        let _ = writeln!(out, "# Night AI–AI report\n");
        let _ = writeln!(
            out,
            "{} matches, 1v1, computer against computer, at most {minutes_cap} minutes each; {} decided ({}), {} with no winner (half a win to each side).\n",
            self.matches,
            self.matches - self.undecided,
            self.how.iter().map(|(h, n)| format!("{n} by {h}")).collect::<Vec<_>>().join(", "),
            self.undecided
        );
        let _ = writeln!(
            out,
            "Mean match length: {:.1} min ({:.1} min for the decided ones).\n",
            self.mean_minutes, self.mean_decided
        );

        let _ = writeln!(out, "## Win rate by nation\n");
        let _ = writeln!(
            out,
            "Aim {:.0}–{:.0}%; the gate allows {:.0}–{:.0}%.\n",
            AIM.0 * 100.0,
            AIM.1 * 100.0,
            GATE.0 * 100.0,
            GATE.1 * 100.0
        );
        let _ = writeln!(
            out,
            "| nation | played | wins | win rate | |\n|---|---:|---:|---:|---|"
        );
        for (n, t) in &self.nations {
            let mark = if !(GATE.0..=GATE.1).contains(&t.rate()) {
                "outside the gate"
            } else if !(AIM.0..=AIM.1).contains(&t.rate()) {
                "outside the aim"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "| {n} | {} | {} | {} | {mark} |",
                t.played,
                t.wins,
                pct(t)
            );
        }

        let ages: Vec<Age> = {
            let mut all: Vec<Age> = self.ages.values().flat_map(|a| a.keys().copied()).collect();
            all.sort();
            all.dedup();
            all
        };
        let _ = writeln!(out, "\n## Age minutes by nation\n");
        let _ = writeln!(
            out,
            "The mean minute each age was reached, and by how many of the nation's players.\n"
        );
        let _ = writeln!(
            out,
            "| nation | {} |\n|---|{}",
            ages.iter()
                .map(|a| format!("{a:?}"))
                .collect::<Vec<_>>()
                .join(" | "),
            "---:|".repeat(ages.len())
        );
        for (n, by_age) in &self.ages {
            let played = self.nations.get(n).map_or(0, |t| t.played);
            let cells: Vec<String> = ages
                .iter()
                .map(|a| {
                    by_age
                        .get(a)
                        .map_or("—".into(), |(k, m)| format!("{m:.1} ({k}/{played})"))
                })
                .collect();
            let _ = writeln!(out, "| {n} | {} |", cells.join(" | "));
        }

        let _ = writeln!(out, "\n## Regions held and points, by the minute\n");
        let _ = writeln!(out, "Of the players whose match was still on: the mean regions held (their start region among them) and the mean sovereignty points.\n");
        let _ = writeln!(
            out,
            "| minute | players | regions | points |\n|---:|---:|---:|---:|"
        );
        for (k, (n, regions, points)) in self.samples.iter().enumerate() {
            let _ = writeln!(
                out,
                "| {} | {n} | {regions:.1} | {points:.0} |",
                (k as u64 + 1) * super::SAMPLE_MINUTES
            );
        }
        let _ = writeln!(out, "\n## Win rate by seat and by personality\n");
        let _ = writeln!(out, "| seat | played | win rate |\n|---|---:|---:|");
        for (seat, t) in &self.seats {
            let _ = writeln!(out, "| {} | {} | {} |", seat + 1, t.played, pct(t));
        }
        let _ = writeln!(
            out,
            "\n| personality | played | win rate |\n|---|---:|---:|"
        );
        for (p, t) in &self.personalities {
            let _ = writeln!(out, "| {p} | {} | {} |", t.played, pct(t));
        }

        let _ = writeln!(out, "\n## Win rate by map and nation\n");
        let nations: Vec<&String> = self.nations.keys().collect();
        let _ = writeln!(
            out,
            "| map | {} |\n|---|{}",
            nations
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(" | "),
            "---:|".repeat(nations.len())
        );
        for (map, by_nation) in &self.templates {
            let cells: Vec<String> = nations
                .iter()
                .map(|n| {
                    by_nation
                        .get(*n)
                        .map_or("—".into(), |t| format!("{} of {}", pct(t), t.played))
                })
                .collect();
            let _ = writeln!(out, "| {map} | {} |", cells.join(" | "));
        }
        out
    }
}
