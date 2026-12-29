//! Open MRs or PRs as building sites.

use dioxus::prelude::*;

use crate::forge::Forge;
use crate::sites::{Site, State};

/// What is known about the open work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Work {
    pub sites: Vec<Site>,
    /// Why there is nothing, or nothing new, to show.
    pub note: Option<&'static str>,
}

/// Stands on the origin, about 45 high.
pub(super) fn icon(state: State) -> Element {
    rsx! {
        match state {
            State::Failed => rsx! {
                g { class: "flame",
                    path { fill: "#ff563b", d: "M0 0Q-20-1-12-23L-7-16Q1-26-4-40Q10-33 9-18L14-24Q22-3 0 0Z" }
                    path { fill: "#ffdc62", d: "M0 0Q-10-3 1-21Q13-2 0 0Z" }
                }
            },
            State::Fixed => rsx! {
                path { fill: "#ff5860", d: "M-19-17H4V-12H13L19-5V0H-19Z" }
                path { stroke: "#fff", stroke_width: "3", d: "M-16-11H1M8-8H12" }
                circle { cx: "-11", cy: "0", r: "4", fill: "#11152e" }
                circle { cx: "11", cy: "0", r: "4", fill: "#11152e" }
            },
            State::Draft => rsx! {
                path { stroke: "#e2ad63", stroke_width: "3", fill: "none", d: "M-12 0V-24H12V0M-12-12H12M-12 0L12-24M-12-24L12 0" }
            },
            State::Open | State::Running | State::Retrying => rsx! {
                path { stroke: "#ffbe52", stroke_width: "3", fill: "none", d: "M-6 0V-34H0V0M-6-34L0-23L-6-12L0 0M-17-29H20L-3-38L-17-29" }
                path { class: "hook", stroke: "#ffe3a6", stroke_width: "2", fill: "none", d: "M16-29V-10q0 6-5 2" }
                if state != State::Open {
                    circle { class: "signal", cx: "-3", cy: "-39", r: "5", fill: "#fff675" }
                }
            },
        }
    }
}

#[component]
pub(super) fn SiteList(work: Work, forge: Forge, onopen: EventHandler<String>) -> Element {
    rsx! {
        div { class: "sites",
            if let Some(note) = work.note {
                span { "{note}" }
            }
            for site in work.sites {
                button { key: "{site.repo} {site.id}",
                    onclick: {
                        let path = site.path(forge);
                        move |_| onopen.call(path.clone())
                    },
                    svg { view_box: "-24 -46 48 54", {icon(site.state)} }
                    span { {site.name()} small { {site.state.label()} } }
                }
            }
        }
    }
}
