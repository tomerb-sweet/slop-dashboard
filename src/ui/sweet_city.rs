use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn visitors(mrs: &[Mr]) -> BTreeMap<&str, &str> {
    mrs.iter()
        .filter_map(|m| Some((m.repo.as_str(), m.author.as_deref()?)))
        .collect()
}

pub(super) fn avatar(login: &str) -> Element {
    let hue = login
        .bytes()
        .fold(0u32, |h, b| (h * 31 + u32::from(b)) % 360);
    rsx! {
        g { class:"walker", shape_rendering:"crispEdges",
            path { d:"M-7 0v-9h14v9h-5v-5h-4v5Z",fill:"#141637" }
            path { d:"M-9-6v-9h18v9Z",fill:"hsl({hue} 85% 62%)" }
            path { d:"M-7-15v-10h14v10Z",fill:"#ffe2bf" }
            path { d:"M-9-22v-4h3v-3h12v3h3v4Z",fill:"hsl({hue} 85% 62%)" }
            path { d:"M-3-21v3M4-21v3",stroke:"#161831",stroke_width:"2" }
        }
    }
}

#[derive(Default)]
struct Player<'a> {
    repos: BTreeSet<&'a str>,
    districts: BTreeSet<&'a str>,
    merges: usize,
    removed: i128,
}
#[derive(Default)]
struct Team<'a> {
    players: BTreeSet<&'a str>,
    merges: usize,
}
impl Team<'_> {
    fn score(&self) -> f64 {
        self.merges as f64 / self.players.len() as f64
    }
}
#[derive(Default)]
struct Board<'a> {
    players: BTreeMap<&'a str, Player<'a>>,
    teams: BTreeMap<&'a str, Team<'a>>,
}
fn rank(mrs: &[Mr]) -> Board<'_> {
    let mut board = Board::default();
    for mr in mrs {
        let Some(name) = mr.author.as_deref() else {
            continue;
        };
        let group = mr.repo.split('/').next().unwrap_or_default();
        let player = board.players.entry(name).or_default();
        player.repos.insert(&mr.repo);
        player.districts.insert(group);
        player.removed += i128::from(mr.deleted) - i128::from(mr.added);
        player.merges += 1;
        let team = board.teams.entry(group).or_default();
        team.merges += 1;
        team.players.insert(name);
    }
    board
}

#[component]
pub(super) fn League(
    dashboard: ReadSignal<Dashboard>,
    name: String,
    onclose: EventHandler<()>,
) -> Element {
    let d = dashboard.read();
    let board = rank(d.mrs(Period::Week));
    let mut teams: Vec<_> = board.teams.iter().collect();
    teams.sort_by(|a, b| b.1.score().total_cmp(&a.1.score()));
    let mut players: Vec<_> = board.players.iter().collect();
    players.sort_by_key(|(_, p)| std::cmp::Reverse(p.merges));
    let tourist = players
        .iter()
        .map(|(_, p)| p.repos.len())
        .max()
        .unwrap_or(0);
    let diplomat = players
        .iter()
        .map(|(_, p)| p.districts.len())
        .max()
        .unwrap_or(0);
    let janitor = players.iter().map(|(_, p)| p.removed).max().unwrap_or(0);
    rsx! {
        div {class:"backdrop",onclick:move |_| onclose.call(()),
            div {class:"dialog league",role:"dialog","aria-modal":"true","aria-label":"Weekly league",tabindex:"-1",
                onclick:move |e|e.stop_propagation(),
                onkeydown:move |e|if e.key()==Key::Escape {onclose.call(())},
                onmounted:move |e|async move {let _=e.set_focus(true).await;},
                div { class:"top", h2 { "Weekly league · {d.names.week}" } button {onclick:move |_|onclose.call(()),"Close"} }
                if players.is_empty(){p {"No credited merges this week."}}
                if !name.is_empty(){
                    if let Some(p)=board.players.get(name.as_str()){
                        p { "{name} · {p.merges} merges · {p.repos.len()} repositories this week" }
                    } else {p {"{name} has no merges this week."}}
                }
                div {class:"districts",
                    for (group,team) in teams {
                        div { strong {"{group}"} b {"{team.score():.2}"} small {"merges per author · {team.players.len()} active"} }
                    }
                }
                table {
                    thead {tr { th {"Builder"} th {"Merges"} th {"Repos"} th {"Districts"} th {"Net deleted"} th {"Awards"} }}
                    tbody {
                        for (login,p) in players {
                            tr {class:if **login==name {"selected"}else{""},
                                td { svg { view_box:"-14 -32 28 34",width:"22",height:"26",{avatar(login)} } "{login}" }
                                td {"{p.merges}"} td {"{p.repos.len()}"} td {"{p.districts.len()}"} td {"{p.removed}"}
                                td {
                                    if p.repos.len()==tourist && tourist>1 {" Tourist "}
                                    if p.districts.len()==diplomat && diplomat>1 {" Diplomat "}
                                    if p.removed==janitor && janitor>0 {" Janitor "}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn cross_district_scores() {
    let merge = |repo: &str, user: &str| Mr {
        repo_id: repo.into(),
        repo: repo.into(),
        iid: 1,
        merged_at: 0,
        added: 1,
        deleted: 4,
        author: Some(user.into()),
    };
    let mrs = [
        merge("a/x", "sam"),
        merge("a/y", "sam"),
        merge("a/x", "lee"),
        merge("b/z", "lee"),
    ];
    let b = rank(&mrs);
    assert_eq!(b.teams["a"].score(), 1.5);
    assert_eq!(b.players["lee"].districts.len(), 2);
    assert_eq!(b.players["sam"].removed, 6);
    assert_eq!(visitors(&mrs)["a/x"], "lee");
}
