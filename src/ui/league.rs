//! The people of a team or company, on the roofs and in a table.

use dioxus::prelude::*;

use super::full;
use crate::league::League;
use crate::stats::Dashboard;

/// The colors of hats and shirts.
const BRIGHT: [&str; 12] = [
    "#ff5a5f", "#ff9f43", "#ffe066", "#a4e35d", "#2fb56a", "#3fd6c8", "#4aa8ff", "#4a62e8",
    "#a66bff", "#ff7ad1", "#f4f5fb", "#96623c",
];
const TROUSERS: [&str; 6] = [
    "#3b4f96", "#6b4a36", "#c9b98f", "#2c7a6b", "#8b3d62", "#8791a5",
];

/// The colors of someone's hat, shirt and trousers. The hat and the shirt always differ.
fn outfit(name: &str) -> [&'static str; 3] {
    let hash = name.bytes().fold(0, |hash: u32, b| {
        hash.wrapping_mul(31).wrapping_add(b.into())
    });
    // Spreads similar names over all outfits.
    let mixed = (hash ^ (hash >> 16)).wrapping_mul(0x045d_9f3b);
    let mut n = (mixed ^ (mixed >> 16)) as usize;
    let mut pick = |count: usize| {
        let picked = n % count;
        n /= count;
        picked
    };
    let hat = pick(BRIGHT.len());
    let shirt = (hat + 1 + pick(BRIGHT.len() - 1)) % BRIGHT.len();
    [BRIGHT[hat], BRIGHT[shirt], TROUSERS[pick(TROUSERS.len())]]
}

/// Stands on the origin, about 29 high.
pub(super) fn avatar(name: &str) -> Element {
    let [hat, shirt, trousers] = outfit(name);
    rsx! {
        g { class: "avatar", shape_rendering: "crispEdges",
            path { fill: "{trousers}", d: "M-7 0v-9h14v9h-5v-5h-4v5Z" }
            path { fill: "{shirt}", d: "M-9-6v-9h18v9Z" }
            path { fill: "#ffe2bf", d: "M-7-15v-10h14v10Z" }
            path { fill: "{hat}", d: "M-9-22v-4h3v-3h12v3h3v4Z" }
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
                            tr { th { "Builder" } th { "Merges" } th { "Repositories" } th { "Districts" } th { title:"Added plus deleted lines", "Slop" } th { "Net deleted" } th { "Awards" } }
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
                                    td { {full(p.lines)} }
                                    td { {signed(p.removed)} }
                                    td { {p.awards.iter().map(|a| a.name()).collect::<Vec<_>>().join(", ")} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn a_crowd_wears_different_outfits() {
        let outfits: Vec<_> = (0..40).map(|i| outfit(&format!("builder{i}"))).collect();
        assert!(outfits.iter().all(|[hat, shirt, _]| hat != shirt));
        assert!(outfits.iter().collect::<BTreeSet<_>>().len() > 35);
        assert_eq!(outfit("builder1"), outfits[1]);
    }
}
