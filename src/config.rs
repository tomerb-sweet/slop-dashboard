//! Settings from `config.toml`. Command line arguments win over them.

use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::forge::Forge;

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub forge: Forge,
    /// Where to take the weather from.
    pub city: Option<String>,
    pub experiments: Experiments,
}

/// Features to try out. All are off by default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Experiments {
    /// Clicking a week or month shows its city.
    pub clickable_periods: bool,
    /// The user's open MRs or PRs stand on the roofs.
    pub living_city: bool,
    /// Roofs show which AI tools the merges credit.
    pub ai_factories: bool,
    /// Replays a period, and saves it as a GIF.
    pub cinema: bool,
    /// The sky follows the clock.
    pub day_and_night: bool,
    /// Shows who merged what in the team and the company.
    pub league: bool,
    /// Goals, fireworks and building skins.
    pub achievements: bool,
    /// Groups or owners whose merges, by anyone, make up the team's city.
    pub team: Vec<String>,
    /// The same for the company.
    pub company: Vec<String>,
}

impl Experiments {
    /// Everything to fetch for the team and the company, without groups inside other listed ones.
    pub fn groups(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut all: Vec<&String> = self.team.iter().chain(&self.company).collect();
        all.sort_by_key(|g| g.len());
        for group in all {
            if !within(group, &out) {
                out.push(group.clone());
            }
        }
        out
    }
}

/// Whether `path` is one of `groups` or inside one.
pub fn within(path: &str, groups: &[String]) -> bool {
    groups.iter().any(|group| {
        path.get(..group.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(group))
            && matches!(path.as_bytes().get(group.len()), None | Some(b'/'))
    })
}

impl Config {
    /// A missing file means the defaults.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            text => text.map_err(|e| format!("couldn't read {}: {e}", path.display()))?,
        };
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_picks_the_forge() {
        let parse = |text| toml::from_str::<Config>(text).map(|c| c.forge);
        assert_eq!(parse("forge = \"github\""), Ok(Forge::GitHub));
        assert_eq!(parse("forge = \"gitlab\""), Ok(Forge::GitLab));
        assert_eq!(parse(""), Ok(Forge::GitLab));
        assert!(parse("forge = \"svn\"").is_err());
        assert!(parse("forg = \"github\"").is_err());
    }

    #[test]
    fn the_file_can_name_a_city() {
        let config: Config = toml::from_str("city = \"Springfield\"").unwrap();
        assert_eq!(config.city.as_deref(), Some("Springfield"));
        assert_eq!(Config::default().city, None);
    }

    #[test]
    fn experiments_are_off_until_the_file_turns_them_on() {
        let config: Config = toml::from_str("").unwrap();
        assert_eq!(config.experiments, Experiments::default());
        let config: Config =
            toml::from_str("[experiments]\nachievements = true\nteam = [\"mill\"]").unwrap();
        assert!(config.experiments.achievements && !config.experiments.day_and_night);
        assert_eq!(config.experiments.groups(), ["mill"]);
        assert!(toml::from_str::<Config>("[experiments]\nfireworks = true").is_err());
    }

    #[test]
    fn nested_groups_are_fetched_once() {
        let list = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let experiments = Experiments {
            team: list(&["town/mill", "port"]),
            company: list(&["Town", "port", "townhall"]),
            ..Default::default()
        };
        assert_eq!(experiments.groups(), ["port", "Town", "townhall"]);
        assert!(within("town/mill/a", &list(&["town"])));
        assert!(!within("townhall/a", &list(&["town"])));
    }

    #[test]
    fn no_file_means_gitlab() {
        let config = Config::load(Path::new("/nonexistent/config.toml")).unwrap();
        assert_eq!(config.forge, Forge::GitLab);
    }
}
