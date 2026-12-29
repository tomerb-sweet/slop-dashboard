//! Rooftops for the AI tools that merges credit.

use std::collections::HashMap;

use dioxus::prelude::*;

use crate::credit::Tool;
use crate::stats::Mr;

/// The tools behind each repository's merges.
pub(super) fn roofs(mrs: &[Mr]) -> HashMap<&str, Tool> {
    let mut roofs: HashMap<&str, Tool> = HashMap::new();
    for mr in mrs {
        if let Some(tool) = mr.tool {
            roofs
                .entry(&mr.repo)
                .and_modify(|known| *known = known.and(tool))
                .or_insert(tool);
        }
    }
    roofs
}

/// Stands on the origin, about 28 high.
pub(super) fn icon(tool: Tool) -> Element {
    rsx! {
        g { class: "factory", stroke: "#151932", stroke_width: "2",
            match tool {
                Tool::Claude => rsx! {
                    path { fill: "#ff905b", d: "M-13 0v-29h8v18l10-6v7l10-6V0Z" }
                    path { stroke: "#ffedbd", stroke_width: "4", d: "M-12-23h6M-12-16h6" }
                },
                Tool::Codex => rsx! {
                    rect { x: "-15", y: "-19", width: "30", height: "19", rx: "6", fill: "#e3faff" }
                    path { stroke: "#126c94", stroke_width: "5", d: "M-9-10h18" }
                    circle { cx: "0", cy: "-23", r: "4", fill: "#66ffde" }
                },
                Tool::Gemini => rsx! {
                    path { fill: "#84ceff", d: "M-17 0L0-27 17 0Z" }
                    path { fill: "#d892ff", d: "M0-27L17 0H0Z" }
                },
                Tool::Mixed => rsx! {
                    path { fill: "#cb71ed", d: "M-14 0v-18h9v-12h10v18h9V0Z" }
                    path { stroke: "#7ffff1", d: "M-10-10H4M-10-5H10" }
                },
            }
        }
    }
}

/// How many merges credit each tool, and how many none.
fn counts(mrs: &[Mr]) -> impl Iterator<Item = (Option<Tool>, usize)> {
    let tools = Tool::ALL.into_iter().map(Some).chain([None]);
    tools
        .map(|tool| (tool, mrs.iter().filter(|m| m.tool == tool).count()))
        .filter(|(_, count)| *count > 0)
}

/// Each tool's share of the merges. It doubles as the legend.
pub(super) fn shares(mrs: &[Mr]) -> Element {
    let share = |count: usize| format!("{:.0}%", count as f64 / mrs.len() as f64 * 100.0);
    rsx! {
        div { class: "shares",
            for (tool , count) in counts(mrs) {
                span { key: "{tool:?}",
                    if let Some(tool) = tool {
                        svg { view_box: "-18 -30 36 32", {icon(tool)} }
                    }
                    {tool.map_or("Unknown", Tool::name)} " " {share(count)}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_with_two_tools_is_mixed() {
        let mr = |repo: &str, tool| Mr {
            repo_id: repo.into(),
            repo: repo.into(),
            tool,
            ..Default::default()
        };
        let mrs = [
            mr("a/x", Some(Tool::Claude)),
            mr("a/x", None),
            mr("a/y", Some(Tool::Claude)),
            mr("a/y", Some(Tool::Codex)),
            mr("a/z", None),
        ];
        let roofs = roofs(&mrs);
        assert_eq!(roofs["a/x"], Tool::Claude);
        assert_eq!(roofs["a/y"], Tool::Mixed);
        assert!(!roofs.contains_key("a/z"));
        let counts: Vec<_> = counts(&mrs).collect();
        assert_eq!(
            counts,
            [(Some(Tool::Claude), 2), (Some(Tool::Codex), 1), (None, 2)]
        );
    }
}
