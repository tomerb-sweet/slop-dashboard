use super::*;
use crate::forge::{parse, run};
use serde_json::Value;

const LAB: &str = "query { currentUser { authoredMergeRequests(state: opened, first: 30, sort: UPDATED_DESC) { nodes { iid draft project { fullPath } headPipeline { status } } } } }";
const HUB: &str = "query { viewer { pullRequests(states: OPEN, first:30,orderBy:{field:UPDATED_AT,direction:DESC}) { nodes { number isDraft repository { nameWithOwner } commits(last:1){nodes { commit { statusCheckRollup { state } } }} } } } }";

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Site {
    pub repo: String,
    pub id: u64,
    state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Failed,
    Retrying,
    Running,
    Fixed,
    Draft,
    Open,
}

impl Site {
    pub fn path(&self, forge: Forge) -> String {
        forge.mr_path(&self.repo, self.id)
    }
    pub fn label(&self) -> &'static str {
        match self.state {
            State::Failed => "Checks failed",
            State::Retrying | State::Running => "Checks running",
            State::Fixed => "Checks recovered",
            State::Draft => "Draft",
            State::Open => "Open",
        }
    }

    pub fn icon(&self) -> Element {
        rsx! {
            match self.state {
                State::Failed=>rsx!{
                    g {class:"flame",
                        path {fill:"#ff563b",d:"M0 0Q-20-1-12-23L-7-16Q1-26-4-40Q10-33 9-18L14-24Q22-3 0 0Z"}
                        path {fill:"#ffdc62",d:"M0 0Q-10-3 1-21Q13-2 0 0Z"}
                    }
                },
                State::Fixed=>rsx!{
                    path {fill:"#ff5860",d:"M-19-17H4V-12H13L19-5V0H-19Z"}
                    path {stroke:"#fff",stroke_width:"3",d:"M-16-11H1M8-8H12"}
                    for x in [-11,11]{circle{cx:"{x}",cy:"0",r:"4",fill:"#11152e"}}
                },
                State::Draft=>rsx!{
                    path {stroke:"#e2ad63",stroke_width:"3",fill:"none",d:"M-12 0V-24H12V0M-12-12H12M-12 0L12-24M-12-24L12 0"}
                },
                _=>rsx!{
                    path {stroke:"#ffbe52",stroke_width:"3",fill:"none",d:"M-6 0V-34H0V0M-6-34L0-23L-6-12L0 0M-17-29H20L-3-38L-17-29"}
                    path {class:"hook",stroke:"#ffe3a6",stroke_width:"2",fill:"none",d:"M16-29V-10q0 6-5 2"}
                    if matches!(self.state,State::Running|State::Retrying) {circle {class:"signal-light",cx:"-3",cy:"-39",r:"5",fill:"#fff675"}}
                }
            }
        }
    }
}

fn decode(bytes: &[u8], forge: Forge, previous: &[Site]) -> Option<Vec<Site>> {
    let data = parse::<Value>(bytes).ok()??;
    let nodes = data
        .pointer(match forge {
            Forge::GitLab => "/currentUser/authoredMergeRequests/nodes",
            Forge::GitHub => "/viewer/pullRequests/nodes",
        })?
        .as_array()?;
    let mut sites: Vec<_> = nodes
        .iter()
        .filter_map(|node| {
            let (repo, id, draft, status) = match forge {
                Forge::GitLab => (
                    node["project"]["fullPath"].as_str()?,
                    node["iid"].as_str()?.parse().ok()?,
                    node["draft"].as_bool()?,
                    node["headPipeline"]["status"].as_str(),
                ),
                Forge::GitHub => (
                    node["repository"]["nameWithOwner"].as_str()?,
                    node["number"].as_u64()?,
                    node["isDraft"].as_bool()?,
                    node["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["state"].as_str(),
                ),
            };
            let failed = previous.iter().any(|s| {
                s.repo == repo && s.id == id && matches!(s.state, State::Failed | State::Retrying)
            });
            let state = match status {
                Some("FAILED" | "FAILURE" | "ERROR") => State::Failed,
                Some("RUNNING" | "PENDING" | "CREATED" | "EXPECTED" | "PREPARING") => {
                    if failed {
                        State::Retrying
                    } else {
                        State::Running
                    }
                }
                Some("SUCCESS") if failed => State::Fixed,
                _ if draft => State::Draft,
                _ => State::Open,
            };
            Some(Site {
                repo: repo.into(),
                id,
                state,
            })
        })
        .collect();
    sites.sort_by_key(|s| s.state);
    Some(sites)
}

fn load(forge: Forge, host: &str, previous: &[Site]) -> Option<Vec<Site>> {
    let query = format!("query={}", if forge == Forge::GitLab { LAB } else { HUB });
    let bytes = run(
        forge.cli(),
        &["api", "graphql", "--hostname", host, "-f", &query],
    )
    .ok()?;
    decode(&bytes, forge, previous)
}

#[component]
fn Poll(host: String, forge: Forge, onupdate: EventHandler<Option<Vec<Site>>>) -> Element {
    use_future(move || {
        let host = host.clone();
        async move {
            let mut previous = Vec::new();
            loop {
                let server = host.clone();
                let last = previous.clone();
                let result = tokio::task::spawn_blocking(move || load(forge, &server, &last))
                    .await
                    .ok()
                    .flatten();
                if let Some(data) = &result {
                    previous.clone_from(data);
                }
                onupdate.call(result);
                tokio::time::sleep(Duration::from_secs(120)).await;
            }
        }
    });
    rsx! {}
}

#[component]
pub(super) fn Activity(
    host: Option<String>,
    forge: Forge,
    demo: bool,
    sites: Vec<Site>,
    onopen: EventHandler<String>,
    onupdate: EventHandler<Vec<Site>>,
) -> Element {
    let mut notice = use_signal(|| "Checking open work…");
    use_effect(move || {
        if demo {
            onupdate.call(
                [
                    "downtown/neon",
                    "harbor/reactor",
                    "downtown/sprawl",
                    "downtown/ramen",
                    "uptown/crane",
                ]
                .into_iter()
                .zip([
                    State::Failed,
                    State::Running,
                    State::Fixed,
                    State::Draft,
                    State::Open,
                ])
                .map(|(repo, state)| Site {
                    repo: repo.into(),
                    id: 1,
                    state,
                })
                .collect(),
            );
            notice.set("");
        }
    });
    rsx! {
        div {class:"site-list",
            if let Some(host)=host {Poll {key:"{host}",host:host.clone(),forge,onupdate:move |result:Option<Vec<Site>>|{
                notice.set(match &result{None=>"Could not refresh open work",Some(v) if v.is_empty()=>"No open work",_=>""});
                onupdate.call(result.unwrap_or_default());
            }}}
            if !notice().is_empty(){span {"{notice}"}}
            for site in sites.iter(){
                button {title:"{site.repo} · {site.label()}",onclick:{let path=site.path(forge);move |_|onopen.call(path.clone())},
                    svg {view_box:"-24 -46 48 54",{site.icon()}}
                    span {"{site.repo.rsplit('/').next().unwrap_or_default()} #{site.id}" small {"{site.label()}"}}
                }
            }
        }
    }
}

#[test]
fn failed_before_running_and_recovery() {
    let lab = r#"{"data":{"currentUser":{"authoredMergeRequests":{"nodes":[{"iid":"1","draft":true,"project":{"fullPath":"a/b"}},{"iid":"2","draft":false,"project":{"fullPath":"a/b"},"headPipeline":{"status":"FAILED"}}]}}}}"#;
    let first = decode(lab.as_bytes(), Forge::GitLab, &[]).unwrap();
    assert_eq!(first[0].state, State::Failed);
    assert_eq!(first[1].state, State::Draft);
    let ok = lab.replace("FAILED", "SUCCESS");
    let running = decode(
        lab.replace("FAILED", "RUNNING").as_bytes(),
        Forge::GitLab,
        &first,
    )
    .unwrap();
    let next = decode(ok.as_bytes(), Forge::GitLab, &running).unwrap();
    assert_eq!(next[0].state, State::Fixed);
    assert_eq!(
        decode(ok.as_bytes(), Forge::GitLab, &next).unwrap()[1].state,
        State::Open
    );
}

#[test]
fn github_rollup() {
    let hub=br#"{"data":{"viewer":{"pullRequests":{"nodes":[{"number":3,"isDraft":false,"repository":{"nameWithOwner":"org/repo"},"commits":{"nodes":[{"commit":{"statusCheckRollup":{"state":"PENDING"}}}]}}]}}}}"#;
    let sites = decode(hub, Forge::GitHub, &[]).unwrap();
    assert_eq!(sites[0].state, State::Running);
    assert_eq!(sites[0].path(Forge::GitHub), "org/repo/pull/3");
}
