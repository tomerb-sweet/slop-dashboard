//! The people of a team or company, on the roofs and in a table.

use dioxus::prelude::*;

use super::full;
use crate::league::League;
use crate::stats::Dashboard;

/// Stands on the origin, about 29 high.
pub(super) fn avatar(name: &str) -> Element {
    let hash = name.bytes().fold(0, |hash: u32, b| {
        hash.wrapping_mul(31).wrapping_add(b.into())
    });
    // Spreads similar names over the whole circle.
    let hue = hash.wrapping_mul(0x9e37_79b9) >> 16;
    let color = format!("hsl({} 85% 62%)", hue % 360);
    rsx! {
        g { class: "avatar", shape_rendering: "crispEdges",
            path { fill: "#141637", d: "M-7 0v-9h14v9h-5v-5h-4v5Z" }
            path { fill: "{color}", d: "M-9-6v-9h18v9Z" }
            path { fill: "#ffe2bf", d: "M-7-15v-10h14v10Z" }
            path { fill: "{color}", d: "M-9-22v-4h3v-3h12v3h3v4Z" }
            path { stroke: "#161831", stroke_width: "2", d: "M-3-21v3M4-21v3" }
        }
    }
}

/// `selected` is the person whose avatar was clicked.
#[component]
pub(super) fn Standings(
    dashboard: ReadSignal<Dashboard>,
    selected: Option<String>,
    onclose: EventHandler<()>,
) -> Element {
    let d = dashboard.read();
    let League { districts, players } = League::new(&d);
    let selected = selected.as_deref();
    let signed = |n: i64| {
        let sign = if n < 0 { "−" } else { "" };
        format!("{sign}{}", full(n.unsigned_abs()))
    };
    rsx! {
        div { class: "backdrop", onclick: move |_| onclose.call(()),
            div { class: "dialog league", role: "dialog", "aria-modal": "true", "aria-label": "League", tabindex: "-1",
                onclick: move |e| e.stop_propagation(),
                onkeydown: move |e| if e.key() == Key::Escape { onclose.call(()) },
                onmounted: move |e| async move { let _ = e.set_focus(true).await; },
                div { class: "top",
                    h2 { "{d.names.week}" }
                    button { onclick: move |_| onclose.call(()), "Close" }
                }
                if let Some(name) = selected.filter(|name| players.iter().all(|p| p.name != *name)) {
                    p { "{name} merged nothing this week." }
                }
                if players.is_empty() {
                    p { "Nothing merged." }
                } else {
                    div { class: "districts",
                        for district in &districts {
                            div { key: "{district.name}",
                                "{district.name}"
                                b { "{district.score:.1}" }
                                small { if district.authors == 1 { "per person, 1 active" } else { "per person, {district.authors} active" } }
                            }
                        }
                    }
                    table {
                        thead {
                            tr { th { "Builder" } th { "Merges" } th { "Repositories" } th { "Districts" } th { "Net deleted" } th { "Awards" } }
                        }
                        tbody {
                            for p in &players {
                                tr { key: "{p.name}", class: if selected == Some(p.name) { "selected" },
                                    td {
                                        svg { view_box: "-14 -32 28 34", {avatar(p.name)} }
                                        "{p.name}"
                                    }
                                    td { {full(p.merges as u64)} }
                                    td { "{p.repos}" }
                                    td { "{p.districts}" }
                                    td { {signed(p.removed)} }
                                    td { {p.awards.iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(", ")} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
