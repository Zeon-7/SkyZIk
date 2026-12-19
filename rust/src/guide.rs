// TVmaze regular episodes, grouped independently of the local watch counter.
// Data credit and transformation details are in the Rust README.
use super::{action, heading, DIM, MINT, WHITE};
use egui::Ui;
use std::collections::BTreeMap;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

fn tv_id(mal: u32) -> u32 {
    match mal {
        52991 => 69956,
        20583 => 5193,
        16498 => 919,
        50265 => 59698,
        1535 => 40,
        5114 => 2071,
        38000 => 41469,
        20 => 495,
        1 => 1121,
        _ => 0,
    }
}
type Episode = (u32, Option<u32>, String, String, Option<String>);
type Catalogue = BTreeMap<u32, Vec<Episode>>;
#[derive(Default)]
pub struct Guide {
    pub active: bool,
    data: Option<Catalogue>,
    season: Option<u32>,
    status: BTreeMap<u32, &'static str>,
    #[cfg(target_os = "android")]
    pending: Option<std::sync::mpsc::Receiver<(u32, Option<Vec<Episode>>)>>,
}
fn snapshot() -> Catalogue {
    serde_json::from_str(include_str!("../episodes.json")).expect("tested TVmaze snapshot")
}

#[cfg(any(target_os = "android", test))]
fn parse(bytes: &[u8]) -> Option<Vec<Episode>> {
    use serde_json::Value;
    let list: Vec<Value> = serde_json::from_slice(bytes).ok()?;
    let mut rows = Vec::new();
    for item in list {
        if item["type"].as_str()? != "regular" {
            continue;
        }
        rows.push((
            u32::try_from(item["season"].as_u64()?).ok()?,
            item["number"].as_u64().and_then(|v| v.try_into().ok()),
            item["name"].as_str().unwrap_or("Title pending").to_owned(),
            item["airdate"].as_str().unwrap_or("").to_owned(),
            item["airstamp"].as_str().map(str::to_owned),
        ));
    }
    (!rows.is_empty()).then_some(rows)
}

fn upcoming(rows: &[Episode], now: OffsetDateTime) -> Option<(&Episode, OffsetDateTime)> {
    rows.iter()
        .filter_map(|e| {
            let stamp = OffsetDateTime::parse(e.4.as_deref()?, &Rfc3339).ok()?;
            (stamp > now).then_some((e, stamp))
        })
        .min_by_key(|x| x.1)
}
fn code(e: &Episode) -> String {
    format!(
        "S{} E{}",
        e.0,
        e.1.map(|n| n.to_string()).unwrap_or_else(|| "?".into())
    )
}

impl Guide {
    pub fn open(&mut self) {
        self.active = true;
        self.season = None;
    }
    pub fn show(&mut self, ui: &mut Ui, show: &super::Show) {
        if action(ui, "Back to details", false) {
            self.active = false;
            return;
        }
        heading(ui, show.title);
        ui.colored_label(DIM, "Episode guide  ·  All seasons");
        let id = tv_id(show.id);
        #[cfg(target_os = "android")]
        self.refresh(ui, id);
        ui.label(
            self.status
                .get(&id)
                .copied()
                .unwrap_or("Offline guide  ·  19 Dec 2026"),
        );
        let Some(rows) = self.data.get_or_insert_with(snapshot).get(&id) else {
            ui.label("No guide available.");
            return;
        };
        if let Some((ep, stamp)) = upcoming(rows, OffsetDateTime::now_utc()) {
            let india = stamp.to_offset(time::UtcOffset::from_hms(5, 30, 0).unwrap());
            ui.colored_label(
                MINT,
                format!(
                    "Next broadcast  ·  {}\n{}  {:02}:{:02} IST",
                    code(ep),
                    india.date(),
                    india.hour(),
                    india.minute()
                ),
            );
        } else {
            ui.colored_label(DIM, "No upcoming broadcast in this guide.");
        }
        ui.hyperlink_to(
            "TVmaze  ·  Episode data",
            format!("https://www.tvmaze.com/shows/{id}"),
        );
        ui.hyperlink_to(
            "Adapted under CC BY-SA 4.0",
            "https://creativecommons.org/licenses/by-sa/4.0/",
        );
        ui.separator();
        let mut seasons = Vec::new();
        for ep in rows {
            if !seasons.contains(&ep.0) {
                seasons.push(ep.0);
            }
        }
        let Some(&first) = seasons.first() else {
            return;
        };
        let selected = self.season.get_or_insert(first);
        if !seasons.contains(selected) {
            *selected = first;
        }
        if seasons.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                for season in seasons {
                    let label = if season >= 1900 {
                        season.to_string()
                    } else {
                        format!("S{season}")
                    };
                    if ui
                        .add(
                            super::chip(&label, *selected == season).min_size(egui::vec2(54., 44.)),
                        )
                        .clicked()
                    {
                        *selected = season;
                    }
                }
            });
        }
        ui.colored_label(DIM, "Original air dates  ·  Tracking totals stay separate");
        for ep in rows.iter().filter(|ep| ep.0 == *selected) {
            ui.separator();
            ui.colored_label(WHITE, format!("{}   {}", code(ep), ep.2));
            ui.colored_label(
                DIM,
                if ep.3.is_empty() {
                    "Date pending"
                } else {
                    &ep.3
                },
            );
        }
    }

    #[cfg(target_os = "android")]
    fn refresh(&mut self, ui: &mut Ui, id: u32) {
        use std::sync::mpsc::{channel, TryRecvError};
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((key, result)) => {
                    self.pending = None;
                    if let Some(rows) = result {
                        self.data.get_or_insert_with(snapshot).insert(key, rows);
                        self.status.insert(key, "Updated from TVmaze this session");
                    } else {
                        self.status
                            .insert(key, "Refresh failed. Showing the previous guide.");
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => {
                    ui.label("Updating episode guide…");
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(300));
                    return;
                }
            }
        }
        if action(ui, "Refresh from TVmaze", true) {
            let (tx, rx) = channel();
            self.pending = Some(rx);
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let result = download(id).ok().and_then(|data| parse(&data));
                let _ = tx.send((id, result));
                ctx.request_repaint();
            });
        }
    }
}

// Use the Android platform's TLS implementation on a worker thread.
#[cfg(target_os = "android")]
fn download(id: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use jni::{objects::JValue, JavaVM};
    // NativeActivity owns the process VM for the life of the application.
    let vm = unsafe { JavaVM::from_raw(ndk_context::android_context().vm().cast())? };
    let mut env = vm.attach_current_thread()?;
    let text = env.new_string(format!("https://api.tvmaze.com/shows/{id}/episodes"))?;
    let url = env.new_object(
        "java/net/URL",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&text)],
    )?;
    let connection = env
        .call_method(url, "openConnection", "()Ljava/net/URLConnection;", &[])?
        .l()?;
    for method in ["setConnectTimeout", "setReadTimeout"] {
        env.call_method(&connection, method, "(I)V", &[JValue::Int(10000)])?;
    }
    env.call_method(
        &connection,
        "setInstanceFollowRedirects",
        "(Z)V",
        &[JValue::Bool(0)],
    )?;
    let result = (|| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        if env
            .call_method(&connection, "getResponseCode", "()I", &[])?
            .i()?
            != 200
        {
            return Err("TVmaze unavailable".into());
        }
        let stream = env
            .call_method(
                &connection,
                "getInputStream",
                "()Ljava/io/InputStream;",
                &[],
            )?
            .l()?;
        let buf = env.new_byte_array(16384)?;
        let mut body = Vec::new();
        loop {
            let n = env
                .call_method(&stream, "read", "([B)I", &[JValue::Object(&buf)])?
                .i()?;
            if n < 0 {
                break;
            }
            if n == 0 || body.len() + n as usize > 4 * 1024 * 1024 {
                return Err("Invalid episode response size".into());
            }
            let bytes = env.convert_byte_array(&buf)?;
            body.extend_from_slice(&bytes[..n as usize]);
        }
        env.call_method(stream, "close", "()V", &[])?;
        Ok(body)
    })();
    if env.exception_check()? {
        env.exception_clear()?;
    }
    let _ = env.call_method(connection, "disconnect", "()V", &[]);
    if env.exception_check()? {
        env.exception_clear()?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_titles_have_a_guide() {
        let data = snapshot();
        assert_eq!(data.len(), super::super::SHOWS.len());
        for s in super::super::SHOWS {
            let rows = &data[&tv_id(s.id)];
            assert!(rows.len() >= s.total as usize);
            assert!(rows.iter().all(|r| !r.2.is_empty() && !r.3.is_empty()));
        }
        assert_eq!(data[&495][0].0, 2002);
        assert_eq!(data[&59698].len(), 50);
    }
    #[test]
    fn schedule_uses_future_regular_episodes_only() {
        let raw=br#"[{"type":"special","season":1},{"type":"regular","season":1,"number":2,"airstamp":"2027-01-01T19:00:00Z"},{"type":"regular","season":1,"number":1,"airstamp":"2026-12-05T09:00:00Z"},{"type":"regular","season":2,"number":null}]"#;
        let rows = parse(raw).unwrap();
        let now = OffsetDateTime::parse("2026-12-19T10:00:00Z", &Rfc3339).unwrap();
        assert_eq!(rows.len(), 3);
        let (episode, stamp) = upcoming(&rows, now).unwrap();
        assert_eq!(episode.1, Some(2));
        assert!(upcoming(&rows, stamp).is_none());
        assert!(parse(b"[]").is_none());
        assert!(parse(b"unavailable").is_none());
    }
}
