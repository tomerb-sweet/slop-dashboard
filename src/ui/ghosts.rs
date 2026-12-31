use super::*;
use crate::city::Building;
use crate::stats::RepoStat;

/// Repositories without a merge in the period get a small building if they have open work or are dormant.
pub(super) fn city(d: &Dashboard, p: Period, open: &[Site], look: Look) -> City {
    let mut view = d.summary(p).clone();
    // Open work comes first, in case there isn't room for all.
    let open = open.iter().map(|s| &s.repo);
    for repo in open.chain(d.dormant.iter().map(|(repo, _)| repo)) {
        if view.repo(repo).is_none() {
            view.repos.push(RepoStat {
                repo: repo.clone(),
                color: d.groups.color(repo),
                mrs: 0,
                lines: 0,
            });
        }
    }
    City::new(&view, look)
}

pub(super) fn decay(b: &Building, age: u64) -> Element {
    let scale = b.half / 36.0;
    rsx! {
        title {"{b.stat.repo} · {age} days since last visible merge"}
        for (_,points) in &b.faces {
            polygon {points:"{points}",fill:"#14212b",opacity:if age>=30 {"0.68"}else{"0.38"}}
        }
        g {transform:"translate({b.x} {b.roof_y}) scale({scale})",
            if age>=14 {
                path {class:"crack",d:"M-26 13l15 2-3 7 16 5-2 8",fill:"none",stroke:"#131b25",stroke_width:"2"}
                path {d:"M-24 19q-3 18 6 10t4-8q6 21 10 12",fill:"none",stroke:"#5d9356",stroke_width:"3"}
            }
            if age>=30 {
                path {d:"M4 33L27 22M8 25L22 31",stroke:"#ad825e",stroke_width:"4"}
                path {d:"M0 34Q4 14 17 25L28 20Q20 42 12 31Z",fill:"#467351"}
            }
            if age>=60 {
                path {class:"crack",d:"M-12 12l9-6 16 7-9 8Z",fill:"#0b1021"}
                path {d:"M-10 13l7-4 10 4",stroke:"#585d64",fill:"none",stroke_width:"3"}
            }
        }
    }
}
#[test]
fn stale_lots_leave_totals_alone() {
    let now: jiff::Zoned = "2026-12-30T12:00[UTC]".parse().unwrap();
    let history = [Mr {
        repo: "a/b".into(),
        merged_at: now.timestamp().as_second() - 864000,
        ..Default::default()
    }];
    let d = Dashboard::new(&history, None, &now, None).with_dormant(&history, true);
    assert_eq!(d.dormant[0].1, 10);
    let look = Look::default();
    assert_eq!(city(&d, Period::Day, &[], look).buildings.len(), 1);
    // Two open MRs in one repository, and one in the dormant one.
    let open = ["a/new", "a/new", "a/b"].map(|repo| Site {
        repo: repo.into(),
        id: 1,
        state: crate::sites::State::Open,
        net_deleted: 0,
    });
    let buildings = city(&d, Period::Day, &open, look).buildings;
    let mut repos: Vec<_> = buildings.iter().map(|b| b.stat.repo.as_str()).collect();
    repos.sort();
    assert_eq!(repos, ["a/b", "a/new"]);
    assert!(d.day.repos.is_empty());
}
