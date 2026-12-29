use super::*;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use std::{borrow::Cow, io::Write};

const WIDTH: usize = 600;
const HEIGHT: usize = 260;
const PALETTE: [[u8; 3]; 13] = [
    [10, 13, 28],
    [48, 51, 99],
    [50, 128, 177],
    [149, 77, 109],
    [213, 81, 129],
    [57, 135, 229],
    [201, 133, 0],
    [25, 158, 112],
    [255, 216, 148],
    [236, 234, 246],
    [25, 32, 61],
    [255, 151, 100],
    [122, 213, 200],
];

struct Block(usize, usize, usize, usize, usize);

fn scene(d: &Dashboard, period: Period, count: usize) -> Vec<Block> {
    let mrs = &d.mrs(period)[..count];
    let total = d.summary(period);
    let mut blocks = Vec::new();
    let mut rect = |x, y, w, h, c| blocks.push(Block(x, y, w, h, c));
    let last = mrs
        .last()
        .and_then(|m| jiff::Timestamp::from_second(m.merged_at).ok())
        .map(|t| t.to_zoned(jiff::tz::TimeZone::system()));
    let hour = last.as_ref().map_or(0, |z| z.hour());
    let sky = match Daytime::at(hour) {
        Daytime::Night => 0,
        Daytime::Dawn => 1,
        Daytime::Day => 2,
        Daytime::Dusk => 3,
    };
    rect(0, 0, WIDTH, HEIGHT, sky);
    if sky == 0 {
        for i in 0..45 {
            rect(i * 139 % 596, 45 + i * 67 % 110, 2, 2, 9);
        }
    }
    rect(482, 58, 25, 25, if sky == 2 { 8 } else { 9 });
    for i in 0..30 {
        let h = 20 + i * 29 % 57;
        rect(i * 20, 220 - h, 19, h, 1);
    }
    let mut lines = std::collections::HashMap::new();
    let (mut plus, mut minus) = (0u64, 0u64);
    for mr in mrs {
        *lines.entry(mr.repo.as_str()).or_insert(0u64) += mr.lines();
        plus += mr.added;
        minus += mr.deleted;
    }
    let most = total.repos.first().map_or(1, |r| r.lines.max(1)) as f64;
    for (i, repo) in total.repos.iter().take(16).enumerate() {
        let Some(&value) = lines.get(repo.repo.as_str()) else {
            continue;
        };
        let x = 16 + (i * 7 % 16) * 36;
        let h = 14 + (142.0 * (value as f64).ln_1p() / most.ln_1p()) as usize;
        rect(x, 220 - h, 30, h, 10);
        rect(x, 220 - h, 30, 4, repo.group + 4);
        rect(x + 24, 224 - h, 6, h - 4, 0);
        for row in 0..(h - 6) / 10 {
            for col in 0..2 {
                if (row * 13 + col * 7 + i) % 5 != 0 {
                    rect(
                        x + 4 + col * 10,
                        210 - row * 10,
                        6,
                        5,
                        if col == 0 { 8 } else { repo.group + 4 },
                    );
                }
            }
        }
    }
    rect(0, 220, 600, 40, 0);
    rect(0, 220, 600 * count / total.mrs.max(1), 2, 12);
    let mut label = |x, y, s: String, c| {
        for (i, ch) in s.chars().take(37).enumerate() {
            if let Some(glyph) = BASIC_FONTS.get(ch) {
                for (j, row) in glyph.iter().enumerate() {
                    for k in 0..8 {
                        if row & (1 << k) != 0 {
                            rect(x + i * 16 + k * 2, y + j * 2, 2, 2, c);
                        }
                    }
                }
            }
        }
    };
    let date = last.map_or_else(
        || "Opening".into(),
        |z| z.strftime("%b %d %H:%M").to_string(),
    );
    label(14, 16, format!("SLOP CITY   {date}"), 9);
    label(14, 235, format!("{count} merges  +{plus}  -{minus}"), 9);
    blocks
}

fn encode(out: impl Write, d: &Dashboard, p: Period) -> Result<(), gif::EncodingError> {
    let mut gif = gif::Encoder::new(out, WIDTH as u16, HEIGHT as u16, PALETTE.as_flattened())?;
    gif.set_repeat(gif::Repeat::Infinite)?;
    let n = d.mrs(p).len();
    let frames = n.clamp(1, 100);
    for step in 0..=frames {
        let mut pixels = vec![0; WIDTH * HEIGHT];
        for Block(x, y, w, h, c) in scene(d, p, step * n / frames) {
            for row in y..y + h {
                pixels[row * WIDTH + x..row * WIDTH + x + w].fill(c as u8);
            }
        }
        gif.write_frame(&gif::Frame {
            width: WIDTH as u16,
            height: HEIGHT as u16,
            buffer: Cow::Owned(pixels),
            delay: if step == frames {
                250
            } else {
                (1200 / frames).min(80) as u16
            },
            ..Default::default()
        })?;
    }
    gif.into_inner()?;
    Ok(())
}

fn save(d: &Dashboard, p: Period) -> Result<String, String> {
    let path = std::env::home_dir()
        .ok_or("No home directory")?
        .join(format!(
            "slop-city-{}.gif",
            jiff::Timestamp::now().as_second()
        ));
    let file = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
    encode(file, d, p).map_err(|e| e.to_string())?;
    Ok(format!("Saved {}", path.display()))
}

#[component]
pub(super) fn Cinema(dashboard: Dashboard, initial: Period, onclose: EventHandler<()>) -> Element {
    let d = use_hook(|| dashboard);
    let mut period = use_signal(|| initial);
    let mut frame = use_signal(|| 0usize);
    let mut playing = use_signal(|| true);
    let mut speed = use_signal(|| 1usize);
    let mut status = use_signal(String::new);
    let mut saving = use_signal(|| false);
    let p = period();
    let total = d.summary(p);
    let n = total.mrs;
    let count = frame().min(n);
    let snapshot = d.clone();
    let mut task = use_signal(|| None::<dioxus::core::Task>);
    use_effect(move || {
        if let Some(old) = task.write().take() {
            old.cancel();
        }
        let rate = speed();
        let pos = frame();
        let len = snapshot.summary(period()).mrs;
        if playing() && pos < len {
            task.set(Some(spawn(async move {
                tokio::time::sleep(Duration::from_millis(
                    (30000 / len.clamp(1, 300) / rate).clamp(25, 1200) as u64,
                ))
                .await;
                frame.set((pos + len.div_ceil(300)).min(len));
            })));
        }
    });
    let export = d.clone();
    let mut paths: Vec<(usize, String)> = Vec::new();
    for Block(x, y, w, h, c) in scene(&d, p, count) {
        use std::fmt::Write;
        if paths.last().is_none_or(|(last, _)| *last != c) {
            paths.push((c, String::new()));
        }
        let _ = write!(paths.last_mut().unwrap().1, "M{x} {y}h{w}v{h}h-{w}Z");
    }
    rsx! {
        div {class:"backdrop",onclick:move |_|onclose.call(()),
            div {class:"dialog cinema",role:"dialog","aria-modal":"true","aria-label":"Slop Cinema",tabindex:"-1",
                onclick:move |e|e.stop_propagation(),
                onkeydown:move |e|if e.key()==Key::Escape{onclose.call(())},
                onmounted:move |e|async move{let _=e.set_focus(true).await;},
                div {class:"top", h2 {"Slop Cinema"} button {onclick:move |_|onclose.call(()),"Close"}}
                div {class:"tabs",
                    for (choice,title) in [(Period::Day,&d.names.day),(Period::Week,&d.names.week),(Period::Month,&d.names.month)]{
                        button {"aria-pressed":pressed(choice==p),onclick:move |_|{period.set(choice);frame.set(0);playing.set(true);},"{title}"}
                    }
                }
                if n==0 {p {"No merges in this period."}}
                else {
                    svg {view_box:"0 0 600 260",shape_rendering:"crispEdges",
                        for (i,path) in paths.iter(){
                            path {d:"{path}",fill:format!("rgb({},{},{})",PALETTE[*i][0],PALETTE[*i][1],PALETTE[*i][2])}
                        }
                    }
                    input {r#type:"range","aria-label":"Merge number",min:"0",max:"{n}",value:"{count}",oninput:move |e|{playing.set(false);frame.set(e.value().parse().unwrap_or(0));}}
                    div {class:"tabs",
                        button {onclick:move |_|{if count==n {frame.set(0);playing.set(true)}else{playing.toggle()}},if count==n {"Replay"} else if playing() {"Pause"}else{"Play"}}
                        for rate in [1,2,4] {button {"aria-pressed":pressed(rate==speed()),onclick:move |_|speed.set(rate),"{rate}×"}}
                        button {disabled:saving(),onclick:move |_|{
                            let data=export.clone();
                            saving.set(true);
                            status.set("Exporting…".into());
                            spawn(async move {
                                let result=tokio::task::spawn_blocking(move||save(&data,p)).await;
                                status.set(result.unwrap_or_else(|e|Err(e.to_string())).unwrap_or_else(|e|e));
                                saving.set(false);
                            });
                        },"Save GIF"}
                    }
                    if count==n {
                        p {"Wrapped · {n} merges across {total.repos.len()} repos · {total.lines()} changed lines"}
                        if let Some(repo)=total.repos.first(){p {"Most changed · {repo.repo} ({repo.lines} lines)"}}
                    } else if let Some(mr)=d.mrs(p).get(count.wrapping_sub(1)){p {"{mr.name()} · +{mr.added} −{mr.deleted}"}}
                }
                p {role:"status","{status}"}
            }
        }
    }
}

#[test]
fn exports_a_looping_animation() {
    let now = jiff::Zoned::now();
    let store = crate::mock::store(now.timestamp());
    let d = Dashboard::new(&store.mrs, None, &now, None);
    let mut bytes = Vec::new();
    encode(&mut bytes, &d, Period::Week).unwrap();
    let mut reader = gif::DecodeOptions::new().read_info(&bytes[..]).unwrap();
    assert_eq!(reader.repeat(), gif::Repeat::Infinite);
    assert!(reader.read_next_frame().unwrap().is_some());
    assert!(reader.read_next_frame().unwrap().is_some());
}
