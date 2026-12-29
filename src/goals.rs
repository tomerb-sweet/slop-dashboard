//! Daily achievements, monthly goals, and the building skins that the monthly ones unlock.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::forge::Forge;
use crate::stats::{Dashboard, Summary, full};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Skin {
    #[default]
    Plain,
    Neon,
    Glass,
    Blueprint,
    Gold,
}

impl Skin {
    pub fn name(self) -> &'static str {
        match self {
            Skin::Plain => "Plain",
            Skin::Neon => "Neon",
            Skin::Glass => "Glass",
            Skin::Blueprint => "Blueprint",
            Skin::Gold => "Gold",
        }
    }
}

#[derive(Clone, Copy)]
enum Measure {
    Merges,
    Lines,
    Deleted,
    Repos,
}

impl Measure {
    fn of(self, summary: &Summary) -> u64 {
        match self {
            Measure::Merges => summary.mrs as u64,
            Measure::Lines => summary.lines(),
            Measure::Deleted => summary.deleted,
            Measure::Repos => summary.repos.len() as u64,
        }
    }

    /// Like "Merge 10 MRs".
    fn task(self, target: u64, forge: Forge) -> String {
        let (n, noun) = (full(target), forge.noun());
        match self {
            Measure::Merges if target == 1 => format!("Merge {} {noun}", forge.article()),
            Measure::Merges => format!("Merge {n} {noun}s"),
            Measure::Lines => format!("Change {n} lines"),
            Measure::Deleted => format!("Delete {n} lines"),
            Measure::Repos => format!("Merge in {n} repositories"),
        }
    }
}

const DAILY: [(&str, Measure, u64); 5] = [
    ("First brick", Measure::Merges, 1),
    ("Rush hour", Measure::Merges, 10),
    ("Around town", Measure::Repos, 5),
    ("Slop cannon", Measure::Lines, 1_000),
    ("Demolition crew", Measure::Deleted, 500),
];
const MONTHLY: [(&str, Measure, u64, Skin); 4] = [
    ("Night shift", Measure::Merges, 50, Skin::Neon),
    ("High-rise", Measure::Lines, 10_000, Skin::Glass),
    ("City planner", Measure::Repos, 20, Skin::Blueprint),
    ("Slop tycoon", Measure::Merges, 200, Skin::Gold),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    /// Different for every day or month.
    pub id: String,
    pub name: &'static str,
    pub task: String,
    pub value: u64,
    pub target: u64,
    /// What it unlocks.
    pub skin: Option<Skin>,
}

impl Goal {
    pub fn reached(&self) -> bool {
        self.value >= self.target
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Goals {
    pub day: Vec<Goal>,
    pub month: Vec<Goal>,
    /// Skins whose goal was reached in any month of the history.
    pub unlocked: Vec<Skin>,
}

impl Goals {
    /// `mine` has to be the user's own dashboard for `today`.
    pub fn new(mine: &Dashboard, today: Date, forge: Forge) -> Self {
        let goal = |id, name, measure: Measure, target, summary, skin| Goal {
            id,
            name,
            task: measure.task(target, forge),
            value: measure.of(summary),
            target,
            skin,
        };
        Goals {
            day: DAILY
                .map(|(name, measure, target)| {
                    goal(
                        format!("{today} {name}"),
                        name,
                        measure,
                        target,
                        &mine.day,
                        None,
                    )
                })
                .into(),
            month: MONTHLY
                .map(|(name, measure, target, skin)| {
                    let id = format!("{} {name}", today.strftime("%Y-%m"));
                    goal(id, name, measure, target, &mine.month, Some(skin))
                })
                .into(),
            unlocked: MONTHLY
                .iter()
                .filter(|(_, measure, target, _)| {
                    mine.months
                        .iter()
                        .any(|m| measure.of(&m.summary) >= *target)
                })
                .map(|goal| goal.3)
                .collect(),
        }
    }

    fn reached(&self) -> impl Iterator<Item = &Goal> {
        self.day.iter().chain(&self.month).filter(|g| g.reached())
    }
}

/// What is remembered between runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub skin: Skin,
    /// The goals that already had their fireworks.
    celebrated: Vec<String>,
}

impl Progress {
    /// The names of goals reached since the last call.
    pub fn celebrate(&mut self, goals: &Goals) -> Vec<&'static str> {
        let new: Vec<_> = goals
            .reached()
            .filter(|g| !self.celebrated.contains(&g.id))
            .map(|g| g.name)
            .collect();
        if !new.is_empty() {
            self.celebrated = goals.reached().map(|g| g.id.clone()).collect();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::Mr;
    use jiff::Zoned;

    fn goals(mrs: &[(&str, u64)], now: &str) -> Goals {
        let now: Zoned = format!("{now}[UTC]").parse().unwrap();
        let mrs: Vec<Mr> = mrs
            .iter()
            .enumerate()
            .map(|(i, (when, lines))| Mr {
                author: None,
                repo_id: "1".into(),
                repo: "a/b".into(),
                iid: i as u64,
                merged_at: format!("{when}Z")
                    .parse::<jiff::Timestamp>()
                    .unwrap()
                    .as_second(),
                added: *lines,
                deleted: 0,
            })
            .collect();
        let mine = Dashboard::new(&mrs, Some(0), &now, None);
        Goals::new(&mine, now.date(), Forge::GitLab)
    }

    #[test]
    fn a_goal_is_celebrated_once_a_day() {
        let mut progress = Progress::default();
        let first = goals(&[("2026-12-22T08:00:00", 5)], "2026-12-22T10:00");
        assert_eq!(progress.celebrate(&first), ["First brick"]);
        assert!(progress.celebrate(&first).is_empty());
        let more = [("2026-12-22T08:00:00", 5), ("2026-12-22T09:00:00", 995)];
        let more = goals(&more, "2026-12-22T10:00");
        assert_eq!(progress.celebrate(&more), ["Slop cannon"]);
        let next_day = goals(&[("2026-12-23T08:00:00", 5)], "2026-12-23T10:00");
        assert_eq!(progress.celebrate(&next_day), ["First brick"]);
    }

    #[test]
    fn a_skin_stays_unlocked_after_its_month() {
        let mrs = [("2026-11-10T08:00:00", 10_000)];
        let goals = goals(&mrs, "2026-12-22T10:00");
        assert_eq!(goals.unlocked, [Skin::Glass]);
        assert!(!goals.month.iter().any(Goal::reached));
    }

    #[test]
    fn unknown_fields_and_missing_ones_are_fine() {
        let progress: Progress = serde_json::from_str(r#"{"skin":"gold","x":1}"#).unwrap();
        assert_eq!(progress.skin, Skin::Gold);
    }
}
