//! Who merged what in a team or company.

use std::collections::{BTreeMap, BTreeSet};

use crate::stats::{Dashboard, Mr, Period};

/// An honorary title. Everyone who ties for one gets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Award {
    /// Most repositories.
    Tourist,
    /// Most districts.
    Diplomat,
    /// Most lines deleted on balance.
    Janitor,
}

#[derive(Debug)]
pub struct Player<'a> {
    pub name: &'a str,
    pub merges: usize,
    pub repos: usize,
    pub districts: usize,
    /// Lines deleted minus lines added.
    pub removed: i64,
    pub awards: Vec<Award>,
}

/// The groups that the city has colors for, or smaller ones that didn't get any.
#[derive(Debug)]
pub struct District<'a> {
    pub name: &'a str,
    pub authors: usize,
    /// Merges per author.
    pub score: f64,
}

#[derive(Debug)]
pub struct League<'a> {
    /// Best first.
    pub districts: Vec<District<'a>>,
    /// Most merges first.
    pub players: Vec<Player<'a>>,
}

#[derive(Default)]
struct Tally<'a> {
    merges: usize,
    repos: BTreeSet<&'a str>,
    districts: BTreeSet<&'a str>,
    removed: i64,
}

impl<'a> League<'a> {
    /// The league of the week. Merges without an author don't count.
    pub fn new(d: &'a Dashboard) -> Self {
        Self::of(d.mrs(Period::Week), |repo| d.groups.part_of(repo))
    }

    fn of(mrs: &'a [Mr], district: impl Fn(&'a str) -> &'a str) -> Self {
        let mut tallies: BTreeMap<&str, Tally> = BTreeMap::new();
        let mut districts: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
        for mr in mrs {
            let Some(name) = mr.author.as_deref() else {
                continue;
            };
            let place = district(&mr.repo);
            let tally = tallies.entry(name).or_default();
            tally.merges += 1;
            tally.repos.insert(&mr.repo);
            tally.districts.insert(place);
            tally.removed += mr.deleted as i64 - mr.added as i64;
            let (merges, authors) = districts.entry(place).or_default();
            *merges += 1;
            authors.insert(name);
        }
        let mut players: Vec<Player> = tallies
            .into_iter()
            .map(|(name, t)| Player {
                name,
                merges: t.merges,
                repos: t.repos.len(),
                districts: t.districts.len(),
                removed: t.removed,
                awards: Vec::new(),
            })
            .collect();
        award(&mut players, Award::Tourist, 2, |p| p.repos as i64);
        award(&mut players, Award::Diplomat, 2, |p| p.districts as i64);
        award(&mut players, Award::Janitor, 1, |p| p.removed);
        players.sort_by_key(|p| std::cmp::Reverse(p.merges));
        let mut districts: Vec<District> = districts
            .into_iter()
            .map(|(name, (merges, authors))| District {
                name,
                authors: authors.len(),
                score: merges as f64 / authors.len() as f64,
            })
            .collect();
        districts.sort_by(|a, b| b.score.total_cmp(&a.score));
        League { districts, players }
    }
}

/// Goes to those with the most, if that is at least `least`.
fn award(players: &mut [Player], award: Award, least: i64, value: impl Fn(&Player) -> i64) {
    let most = players.iter().map(&value).max().unwrap_or(0);
    if most >= least {
        for player in players.iter_mut().filter(|p| value(p) == most) {
            player.awards.push(award);
        }
    }
}

/// Who merged last in each repository. `mrs` must be sorted by merge time.
pub fn latest_authors(mrs: &[Mr]) -> BTreeMap<&str, &str> {
    mrs.iter()
        .filter_map(|m| Some((m.repo.as_str(), m.author.as_deref()?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_people_and_districts() {
        let merge = |repo: &str, author: Option<&str>| Mr {
            repo_id: repo.into(),
            repo: repo.into(),
            added: 1,
            deleted: 4,
            author: author.map(String::from),
            ..Default::default()
        };
        let mrs = [
            merge("a/x", Some("sam")),
            merge("a/y", Some("sam")),
            merge("a/x", Some("lee")),
            merge("b/z", Some("lee")),
            merge("b/z", Some("lee")),
            merge("b/z", None),
        ];
        let league = League::of(&mrs, |repo| repo.split('/').next().unwrap());
        let [lee, sam] = &league.players[..] else {
            panic!("{league:?}")
        };
        assert_eq!((lee.name, lee.merges, lee.removed), ("lee", 3, 9));
        assert_eq!(
            lee.awards,
            [Award::Tourist, Award::Diplomat, Award::Janitor]
        );
        assert_eq!(sam.awards, [Award::Tourist]);
        let districts: Vec<_> = league.districts.iter().map(|d| (d.name, d.score)).collect();
        assert_eq!(districts, [("b", 2.0), ("a", 1.5)]);
        assert_eq!(latest_authors(&mrs)["a/x"], "lee");
    }
}
