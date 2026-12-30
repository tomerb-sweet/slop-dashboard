use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn stats(d: &Dashboard, login: &str) -> (Summary, BTreeMap<String, usize>) {
    let mut days = BTreeMap::new();
    let mrs: Vec<_> = d
        .mrs(Period::Month)
        .iter()
        .filter(|m| m.author.as_deref() == Some(login))
        .cloned()
        .collect();
    let zone = jiff::tz::TimeZone::system();
    for m in &mrs {
        if let Ok(t) = jiff::Timestamp::from_second(m.merged_at) {
            *days
                .entry(t.to_zoned(zone.clone()).date().to_string())
                .or_default() += 1;
        }
    }
    (Summary::new(&mrs, &d.groups), days)
}

fn card(d: &Dashboard, login: &str) -> Element {
    let (s, days) = stats(d, login);
    let city = City::new(
        &s,
        Look {
            crowded: true,
            mixed: true,
            ..Default::default()
        },
    );
    let week = d
        .mrs(Period::Week)
        .iter()
        .filter(|m| m.author.as_deref() == Some(login))
        .count();
    rsx! {
        section {class:"builder-card",
            h2 {svg {view_box:"-14 -32 28 34",width:"30",height:"36",{league::avatar(login)}} "{login}"}
            p {"{week} merges this week · {s.mrs} this month"}
            svg {view_box:"0 0 900 610",role:"img","aria-label":"Monthly city for {login}",
                polygon {points:"{city.ground}",fill:"#10152d"}
                for b in city.buildings.iter(){
                    g { title {"{b.stat.repo} · {b.stat.mrs} merges"}
                        for (fill,points) in &b.faces{polygon {points:"{points}",fill:"{fill}"}}
                        path { d:"{b.lit}",fill:"#ffdc9b" }
                    }
                }
            }
            p {"+{s.added}  −{s.deleted} · {days.len()} active days this month"}
            div {class:"activity-strip",
                for day in 1..=31 {
                    {let count=days.iter().find(|(date,_)|date.ends_with(&format!("-{day:02}"))).map_or(0,|(_,count)|*count);
                    rsx!{i {title:"Day {day} · {count} merges",style:"opacity:{0.10+0.15*(count.min(6) as f64)}"}}}
                }
            }
            for r in s.repos.iter().take(4){p {"{r.repo} · {r.lines} lines"}}
        }
    }
}

#[component]
pub(super) fn Profiles(
    dashboard: ReadSignal<Dashboard>,
    name: String,
    onclose: EventHandler<()>,
) -> Element {
    let d = dashboard.read();
    let names: BTreeSet<_> = d
        .mrs(Period::Month)
        .iter()
        .chain(d.mrs(Period::Week))
        .filter_map(|m| m.author.as_deref())
        .collect();
    let mut selected = use_signal(|| name);
    let mut other = use_signal(String::new);
    let current = selected();
    let first = if current.is_empty() {
        names.first().copied().unwrap_or_default()
    } else {
        current.as_str()
    };
    rsx! {
        div {class:"backdrop",onclick:move |_|onclose.call(()),
            div {class:"dialog",role:"dialog","aria-modal":"true","aria-label":"Developer profiles",tabindex:"-1",
                onclick:move |e|e.stop_propagation(),
                onkeydown:move |e|if e.key()==Key::Escape{onclose.call(())},
                onmounted:move |e|async move{let _=e.set_focus(true).await;},
                div {class:"top",h2 {"Developer profiles · {d.names.month}"}button {onclick:move |_|onclose.call(()),"Close"}}
                if names.is_empty(){p {"No credited merges in this scope."}}else{
                    select {"aria-label":"Developer",value:"{first}",onchange:move |e|selected.set(e.value()),
                        for n in &names {option {value:"{n}","{n}"}}
                    }
                    select {"aria-label":"Compare with",value:"{other}",onchange:move |e|other.set(e.value()),
                        option {value:"","Compare with…"}
                        for n in &names {option {value:"{n}","{n}"}}
                    }
                    div {class:"profiles",{card(&d,first)} if !other().is_empty() && other()!=first {{card(&d,&other())}}}
                }
            }
        }
    }
}

#[test]
fn counts_only_the_chosen_login() {
    let now = jiff::Zoned::now();
    let mrs = ["ana", "ben", "ana"].map(|name| Mr {
        author: Some(name.into()),
        merged_at: now.timestamp().as_second(),
        ..Default::default()
    });
    let d = Dashboard::new(&mrs, None, &now, None);
    assert_eq!(stats(&d, "ana").0.mrs, 2);
    assert_eq!(stats(&d, "ben").1.len(), 1);
}
