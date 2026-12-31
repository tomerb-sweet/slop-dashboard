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

/// Hangs on the right wall of a building, whose roof has its right corner on the origin.
pub(super) fn crane(state: State) -> Element {
    rsx! {
        // Easier to point at than the thin lines.
        path { fill: "transparent", d: "M-32-46L22-14V26H1V-5H-32Z" }
        path { stroke: "#c98a2e", stroke_width: "2", d: "M0 5H6M0 19H6" }
        path { stroke: "#ffbe52", stroke_width: "1.4", fill: "none", d: "M5 25V-8M10 25V-8M5 25L10 19L5 13L10 7L5 1L10-5" }
        path { stroke: "#c98a2e", stroke_width: "1.2", fill: "none", d: "M10-9L15-25L18-9M15-25L-24-42" }
        path { stroke: "#ffbe52", stroke_width: "1.4", fill: "none", d: "M4-10L-24-42L9-10M4-10V-14L0-14.6M-2-17V-21.5L-6-21.5M-8-24V-28.5L-12-28.5" }
        path { stroke: "#ffbe52", stroke_width: "2.6", d: "M2-9H20" }
        path { fill: "#8d92b5", d: "M14-8h7v7h-7Z" }
        path { fill: "#eceaf6", d: "M0-16h5v6h-5Z" }
        path { class: "cable", stroke: "#d7dcf2", stroke_width: "1.2", d: "M-24-42V-20" }
        g { class: "load",
            path { stroke: "#d7dcf2", stroke_width: "1.2", fill: "none", d: "M-30-14L-24-20L-18-14" }
            path { fill: "#ff905b", d: "M-30-14h12v7h-12Z" }
        }
        if state != State::Open {
            circle { class: "signal", cx: "-24", cy: "-42", r: "3.6", fill: "#fff675" }
        }
    }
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
                g { class: "scaffold", stroke_linejoin: "round",
                    path { fill: "transparent", d: "M-21-44H21V7H-21Z" }
                    path { fill: "#0a1027", opacity: "0.42", d: "M-20-5L-4-13 20-1 4 7Z" }
                    path { fill: "none", stroke: "#596786", stroke_width: "2.5", d: "M-4-12V-38M-18-5L-4-12 18-1M-18-29L-4-36 18-25" }
                    path { fill: "#293351", d: "M-18-29L4-18 18-25V-1L4 6-18-5Z" }
                    path { fill: "none", stroke: "#aab9d0", stroke_width: "2", d: "M-18-28L4 5M-18-5L4-18M4-18L18-1M4 6L18-25" }
                    path { fill: "none", stroke: "#ffba50", stroke_width: "2.6", d: "M-18-4V-36M4 6V-25M18 0V-32" }
                    path { fill: "#ffe19a", d: "M-20-30L-4-38 20-26 4-18Z" }
                    path { fill: "#b85a28", d: "M4-18L20-26V-20L4-12Z" }
                    path { fill: "#ff932f", d: "M-20-30L4-18V-12L-20-24Z" }
                    path { fill: "#fff4d6", d: "M-17-28.5l5 2.5-4 4-4-2v-1ZM-7-23.5l5 2.5-4 4-5-2.5Z" }
                    path { fill: "none", stroke: "#ffbf56", stroke_width: "2", d: "M-18-29V-36L4-25V-18M4-25L18-32V-25" }
                    path { fill: "#202844", d: "M-23-36h10v3h-10Z" }
                    path { fill: "#ff783b", d: "M-21-36v-4a3 3 0 0 1 6 0v4Z" }
                    path { fill: "#fff1a3", d: "M-20-37v-3h2v3Z" }
                }
            },
            State::Open | State::Running | State::Retrying => rsx! {
                g { transform: "translate(4 -15) scale(.76)",
                    path { stroke: "#8d92b5", stroke_width: "3", d: "M0 26H15" }
                    {crane(state)}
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
