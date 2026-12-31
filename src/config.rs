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

/// Features to turn on or off. `default` says which ones are on without a setting.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Experiments {
    /// Clicking a week or month shows its city.
    pub clickable_periods: bool,
    /// The user's open MRs or PRs stand on the roofs.
    pub living_city: bool,
    pub demolition_crew: bool,
    #[serde(
        rename = "ai_factories",
        skip_serializing,
        deserialize_with = "ignore_legacy_flag"
    )]
    pub legacy_flag: (),
    /// Replays a period, and saves it as a GIF.
    pub cinema: bool,
    /// The sky follows the clock.
    pub day_and_night: bool,
    pub ghost_town: bool,
    /// Shows who merged what in the team and the company.
    pub league: bool,
    pub developer_profiles: bool,
    pub hall_of_fame: bool,
    pub district_wars: bool,
    /// Goals, fireworks and building skins.
    pub achievements: bool,
    /// Groups or owners whose merges, by anyone, make up the team's city.
    pub team: Vec<String>,
    /// The same for the company.
    pub company: Vec<String>,
}

fn ignore_legacy_flag<'de, D: serde::Deserializer<'de>>(input: D) -> Result<(), D::Error> {
    bool::deserialize(input).map(drop)
}

impl Default for Experiments {
    fn default() -> Self {
        Experiments {
            clickable_periods: false,
            living_city: true,
            demolition_crew: false,
            legacy_flag: (),
            cinema: true,
            day_and_night: true,
            ghost_town: false,
            league: false,
            developer_profiles: false,
            hall_of_fame: false,
            district_wars: false,
            achievements: true,
            team: Vec::new(),
            company: Vec::new(),
        }
    }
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
    fn demolition_crew_is_opt_in() {
        assert!(!Experiments::default().demolition_crew);
        let cfg: Config = toml::from_str("[experiments]\ndemolition_crew = true").unwrap();
        let wire = serde_json::to_string(&cfg.experiments).unwrap();
        assert!(
            serde_json::from_str::<Experiments>(&wire)
                .unwrap()
                .demolition_crew
        );
    }

    #[test]
    fn legacy_factory_settings_are_ignored() {
        for flag in [true, false] {
            let cfg: Config = toml::from_str(&format!(
                "[experiments]\nai_factories = {flag}\nleague = true"
            ))
            .unwrap();
            assert!(cfg.experiments.league);
            assert!(
                !serde_json::to_string(&cfg.experiments)
                    .unwrap()
                    .contains("ai_factories")
            );
        }
    }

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
    fn ghost_town_is_opt_in() {
        assert!(!Experiments::default().ghost_town);
        let cfg: Config = toml::from_str("[experiments]\nghost_town = true").unwrap();
        let wire = serde_json::to_string(&cfg.experiments).unwrap();
        assert!(
            serde_json::from_str::<Experiments>(&wire)
                .unwrap()
                .ghost_town
        );
    }

    #[test]
    fn the_file_can_name_a_city() {
        let config: Config = toml::from_str("city = \"Springfield\"").unwrap();
        assert_eq!(config.city.as_deref(), Some("Springfield"));
        assert_eq!(Config::default().city, None);
    }

    #[test]
    fn the_file_turns_experiments_on_and_off() {
        let parse = |text: &str| toml::from_str::<Config>(text).map(|c| c.experiments);
        assert_eq!(parse(""), Ok(Experiments::default()));
        assert_eq!(parse("[experiments]"), Ok(Experiments::default()));
        let on = |e: &Experiments| {
            [
                (e.achievements, "achievements"),
                (e.living_city, "living_city"),
                (e.demolition_crew, "demolition_crew"),
                (e.cinema, "cinema"),
                (e.clickable_periods, "clickable_periods"),
                (e.day_and_night, "day_and_night"),
                (e.ghost_town, "ghost_town"),
                (e.league, "league"),
                (e.developer_profiles, "developer_profiles"),
                (e.hall_of_fame, "hall_of_fame"),
                (e.district_wars, "district_wars"),
            ]
            .into_iter()
            .filter_map(|(on, name)| on.then_some(name))
            .collect::<Vec<_>>()
        };
        let default = Experiments::default();
        assert_eq!(
            on(&default),
            ["achievements", "living_city", "cinema", "day_and_night"]
        );
        assert!(default.groups().is_empty());
        let off = "[experiments]\nachievements = false\nliving_city = false\ncinema = false\nday_and_night = false";
        assert!(on(&parse(off).unwrap()).is_empty());
        {
            let key = "hall_of_fame";
            let enabled = parse(&format!("{off}\n{key} = true")).unwrap();
            assert_eq!(on(&enabled), [key]);
            let wire = serde_json::to_string(&enabled).unwrap();
            assert_eq!(serde_json::from_str::<Experiments>(&wire).unwrap(), enabled);
            assert_eq!(
                parse(&format!("[experiments]\n{key} = false")).unwrap(),
                default
            );
        }
        let mixed =
            parse("[experiments]\ncinema = false\nleague = true\nteam = [\"mill\"]").unwrap();
        assert_eq!(
            on(&mixed),
            ["achievements", "living_city", "day_and_night", "league"]
        );
        assert_eq!(mixed.groups(), ["mill"]);
        assert!(parse("[experiments]\nfireworks = true").is_err());
    }

    #[test]
    fn developer_profiles_is_opt_in() {
        assert!(!Experiments::default().developer_profiles);
        let cfg: Config = toml::from_str("[experiments]\ndeveloper_profiles = true").unwrap();
        let wire = serde_json::to_string(&cfg.experiments).unwrap();
        assert!(
            serde_json::from_str::<Experiments>(&wire)
                .unwrap()
                .developer_profiles
        );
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
    fn district_wars_is_opt_in() {
        assert!(!Experiments::default().district_wars);
        let cfg: Config = toml::from_str("[experiments]\ndistrict_wars = true").unwrap();
        let wire = serde_json::to_string(&cfg.experiments).unwrap();
        assert!(
            serde_json::from_str::<Experiments>(&wire)
                .unwrap()
                .district_wars
        );
    }

    #[test]
    fn no_file_means_gitlab() {
        let config = Config::load(Path::new("/nonexistent/config.toml")).unwrap();
        assert_eq!(config.forge, Forge::GitLab);
    }
}
