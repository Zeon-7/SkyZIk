use egui::*;
use std::{collections::BTreeMap, fs, path::PathBuf};

const INK: Color32 = Color32::from_rgb(12, 14, 26);
const PANEL: Color32 = Color32::from_rgb(28, 31, 51);
const MINT: Color32 = Color32::from_rgb(118, 244, 215);
const DIM: Color32 = Color32::from_rgb(180, 185, 215);
const WHITE: Color32 = Color32::from_rgb(249, 249, 255);
struct Show {
    id: u32,
    title: &'static str,
    genre: &'static str,
    total: u16,
}
const SHOWS: &[Show] = &[
    Show {
        id: 52991,
        title: "Frieren: Beyond Journey’s End",
        genre: "Fantasy",
        total: 28,
    },
    Show {
        id: 20583,
        title: "Haikyu!!",
        genre: "Sports",
        total: 25,
    },
    Show {
        id: 16498,
        title: "Attack on Titan",
        genre: "Action",
        total: 25,
    },
    Show {
        id: 50265,
        title: "Spy x Family",
        genre: "Comedy",
        total: 12,
    },
    Show {
        id: 1535,
        title: "Death Note",
        genre: "Thriller",
        total: 37,
    },
    Show {
        id: 5114,
        title: "Fullmetal Alchemist: Brotherhood",
        genre: "Adventure",
        total: 64,
    },
    Show {
        id: 38000,
        title: "Demon Slayer: Kimetsu no Yaiba",
        genre: "Action",
        total: 26,
    },
    Show {
        id: 20,
        title: "Naruto",
        genre: "Adventure",
        total: 220,
    },
    Show {
        id: 1,
        title: "Cowboy Bebop",
        genre: "Sci-fi",
        total: 26,
    },
];

#[derive(Default)]
pub struct SkyZik {
    path: Option<PathBuf>,
    saved: BTreeMap<u32, u16>,
    library: bool,
    editor: Option<(usize, u16)>,
    confirm: bool,
    error: bool,
    genre: Option<&'static str>,
}
impl SkyZik {
    pub fn open(path: Option<PathBuf>) -> Self {
        let mut app = Self {
            path,
            ..Default::default()
        };
        if let Some(file) = &app.path {
            match fs::read_to_string(file) {
                Ok(data) => {
                    for line in data.lines() {
                        if let Some((id, n)) = line.split_once(' ') {
                            if let (Ok(id), Ok(n)) = (id.parse::<u32>(), n.parse::<u16>()) {
                                if let Some(show) = SHOWS.iter().find(|s| s.id == id) {
                                    app.saved.insert(id, n.min(show.total));
                                }
                            }
                        }
                    }
                }
                Err(e) => app.error = e.kind() != std::io::ErrorKind::NotFound,
            }
        }
        app
    }
    fn save(&mut self, id: u32, count: Option<u16>) {
        let mut next = self.saved.clone();
        if let Some(n) = count {
            next.insert(id, n);
        } else {
            next.remove(&id);
        }
        if let Some(file) = &self.path {
            let tmp = file.with_extension("tmp");
            let data: String = next.iter().map(|(id, n)| format!("{id} {n}\n")).collect();
            if fs::write(&tmp, data)
                .and_then(|_| fs::rename(tmp, file))
                .is_err()
            {
                self.error = true;
                return;
            }
        }
        self.saved = next;
        self.close();
    }
    fn close(&mut self) {
        self.editor = None;
        self.confirm = false;
        self.error = false;
    }
    pub fn screen(&mut self, ctx: &Context) {
        let frame = Frame::new().fill(INK).inner_margin(16);
        if self.editor.is_none() {
            TopBottomPanel::bottom("navigation")
                .exact_height(80.)
                .frame(frame)
                .show(ctx, |ui| {
                    ui.columns(2, |cols| {
                        for (i, text) in ["Discover", "My list"].iter().enumerate() {
                            if action(&mut cols[i], text, self.library == (i == 1)) {
                                self.library = i == 1;
                                self.genre = None;
                            }
                        }
                    });
                });
        }
        CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(10., 10.);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(31., 28.), Sense::hover());
                for i in 0..3 {
                    let p = r.min + vec2(i as f32 * 3., 5. + i as f32 * 7.);
                    ui.painter().add(Shape::convex_polygon(
                        vec![p, p + vec2(30. - 7. * i as f32, -4.), p + vec2(6., 6.)],
                        if i == 0 {
                            MINT
                        } else {
                            Color32::from_rgb(120, 145, 255)
                        },
                        Stroke::NONE,
                    ));
                }
                ui.label(RichText::new("SkyZik").size(24.).strong().color(WHITE));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("OFFLINE").size(11.).color(MINT));
                });
            });
            if self.path.is_none() {
                ui.colored_label(DIM, "Session only · storage unavailable");
            }
            if self.error {
                ui.colored_label(Color32::LIGHT_RED, "Could not access saved progress.");
            }
            ScrollArea::vertical()
                .id_salt((self.library, self.editor.map(|e| e.0), self.genre))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if let Some((index, n)) = self.editor {
                        self.details(ui, index, n);
                    } else {
                        self.browse(ui);
                    }
                });
        });
    }
    fn browse(&mut self, ui: &mut Ui) {
        heading(ui, if self.library { "My list" } else { "Discover" });
        if self.library {
            let watched: u32 = self.saved.values().map(|n| *n as u32).sum();
            ui.colored_label(
                DIM,
                format!(
                    "{} series   /   {watched} episodes watched",
                    self.saved.len()
                ),
            );
            if self.saved.is_empty() {
                ui.add_space(26.);
                ui.colored_label(WHITE, "Your first series starts here.");
                if action(ui, "Explore anime", true) {
                    self.library = false;
                }
                return;
            }
        } else {
            ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for genre in [
                        "All",
                        "Action",
                        "Adventure",
                        "Comedy",
                        "Fantasy",
                        "Sci-fi",
                        "Sports",
                        "Thriller",
                    ] {
                        let filter = (genre != "All").then_some(genre);
                        if ui
                            .add(chip(genre, self.genre == filter).min_size(vec2(60., 44.)))
                            .clicked()
                        {
                            self.genre = filter;
                        }
                    }
                });
            });
        }
        let mut ids = SHOWS
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                if self.library {
                    self.saved.contains_key(&s.id)
                } else {
                    self.genre.is_none_or(|g| g == s.genre)
                }
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
            .into_iter();
        if !self.library && self.genre.is_none() {
            if let Some(i) = ids.next() {
                self.tile(ui, i, true);
                ui.add_space(4.);
                ui.label(
                    RichText::new("Explore the collection")
                        .color(WHITE)
                        .strong()
                        .size(19.),
                );
            }
        }
        let cols = (ui.available_width() / 154.) as usize;
        let cols = cols.clamp(2, 5);
        for chunk in ids.as_slice().chunks(cols) {
            ui.columns(cols, |columns| {
                for (col, i) in columns.iter_mut().zip(chunk) {
                    self.tile(col, *i, false);
                }
            });
        }
    }
    fn tile(&mut self, ui: &mut Ui, i: usize, hero: bool) {
        let show = &SHOWS[i];
        let response = Frame::new()
            .fill(PANEL)
            .corner_radius(18)
            .inner_margin(9)
            .show(ui, |ui| {
                artwork(ui, i, if hero { 126. } else { 144. });
                ui.label(
                    RichText::new(show.title)
                        .size(if hero { 20. } else { 16. })
                        .strong()
                        .color(WHITE),
                );
                if let Some(n) = self.saved.get(&show.id) {
                    ui.colored_label(
                        MINT,
                        if *n == show.total {
                            "Completed".into()
                        } else {
                            format!("{n} / {} watched", show.total)
                        },
                    );
                    meter(ui, *n, show.total);
                } else {
                    ui.colored_label(DIM, format!("{}  ·  {} eps", show.genre, show.total));
                }
            })
            .response
            .interact(Sense::click());
        if response.clicked() {
            self.editor = Some((i, self.saved.get(&show.id).copied().unwrap_or(0)));
        }
    }
    fn details(&mut self, ui: &mut Ui, i: usize, mut n: u16) {
        let show = &SHOWS[i];
        if action(ui, "Back", false) {
            self.close();
            return;
        }
        artwork(ui, i, 150.);
        heading(ui, show.title);
        ui.colored_label(DIM, format!("{}   /   {} episodes", show.genre, show.total));
        if self.confirm {
            ui.colored_label(WHITE, "Remove this series and delete its saved progress?");
            if action(ui, "Keep series", true) {
                self.confirm = false;
            }
            if action(ui, "Remove from list", false) {
                self.save(show.id, None);
            }
            return;
        }
        ui.add_space(6.);
        ui.colored_label(MINT, "EPISODES WATCHED");
        ui.columns(3, |c| {
            if action(&mut c[0], "−", false) {
                n = n.saturating_sub(1);
            }
            if action(&mut c[2], "+", false) {
                n = (n + 1).min(show.total);
            }
            c[1].vertical_centered(|ui| {
                heading(ui, &n.to_string());
            });
        });
        ui.spacing_mut().slider_width = ui.available_width();
        ui.add_sized(
            [ui.available_width(), 44.],
            Slider::new(&mut n, 0..=show.total).show_value(false),
        );
        self.editor = Some((i, n));
        let exists = self.saved.contains_key(&show.id);
        if action(
            ui,
            if exists {
                "Save progress"
            } else {
                "Add to my list"
            },
            true,
        ) {
            self.save(show.id, Some(n));
        }
        if exists && action(ui, "Remove", false) {
            self.confirm = true;
        }
    }
}
fn heading(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).strong().size(26.).color(WHITE));
}
fn chip(text: &str, selected: bool) -> Button<'static> {
    Button::new(
        RichText::new(text.to_owned())
            .size(15.)
            .color(if selected { INK } else { WHITE }),
    )
    .fill(if selected { MINT } else { PANEL })
    .corner_radius(16)
}
fn action(ui: &mut Ui, text: &str, selected: bool) -> bool {
    ui.add_sized([ui.available_width(), 48.], chip(text, selected))
        .clicked()
}
fn meter(ui: &mut Ui, n: u16, total: u16) {
    ui.add(
        ProgressBar::new(n as f32 / total as f32)
            .fill(MINT)
            .desired_height(5.),
    );
}

// Paint distinct dusk landscapes locally, including when the device is offline.
fn artwork(ui: &mut Ui, i: usize, h: f32) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter_at(r);
    let (sky, sun) = [
        ([86, 79, 187], [255, 212, 153]),
        ([190, 85, 79], [255, 224, 135]),
        ([53, 93, 118], [148, 239, 225]),
        ([159, 72, 135], [255, 178, 199]),
        ([75, 64, 113], [247, 114, 126]),
        ([51, 107, 128], [251, 192, 110]),
    ][i % 6];
    p.rect_filled(r, 13, Color32::from_rgb(sky[0], sky[1], sky[2]));
    let at = |x: f32, y: f32| r.min + vec2(x * w, y * h);
    let center = at(if i % 2 == 0 { 0.68 } else { 0.34 }, 0.42);
    let light = Color32::from_rgb(sun[0], sun[1], sun[2]);
    for k in (1..=4).rev() {
        p.circle_filled(
            center,
            h * (0.22 + k as f32 * 0.04),
            light.gamma_multiply(0.08),
        );
    }
    p.circle_filled(center, h * 0.22, light);
    for j in 0..19 {
        p.circle_filled(
            at(
                ((j * 37 + i * 11) % 89 + 5) as f32 / 100.,
                ((j * 17 + j * j * 3 + i * 37) % 46 + 4) as f32 / 100.,
            ),
            0.9,
            WHITE,
        );
    }
    for layer in 0..3 {
        let mut mesh = Mesh::default();
        for j in 0..=24 {
            let x = j as f32 / 24.;
            let y = 0.52
                + layer as f32 * 0.15
                + 0.12 * (x * 8. + (layer * 4 + i) as f32).sin()
                + 0.045 * ((j * 71 + i * 13) as f32).cos();
            let color = [
                Color32::from_black_alpha(68),
                Color32::from_black_alpha(105),
                PANEL,
            ][layer];
            mesh.colored_vertex(at(x, y), color);
            mesh.colored_vertex(at(x, 1.), color);
            if j > 0 {
                let a = (j * 2) as u32;
                mesh.add_triangle(a - 2, a - 1, a);
                mesh.add_triangle(a, a - 1, a + 1);
            }
        }
        p.add(mesh);
    }
}

#[cfg(target_os = "android")]
impl eframe::App for SkyZik {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.screen(ctx);
    }
}
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let path = app.internal_data_path().map(|dir| dir.join("progress.txt"));
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "SkyZik",
        options,
        Box::new(move |_| Ok(Box::new(SkyZik::open(path)))),
    )
    .expect("SkyZik failed to start");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut SkyZik, ctx: &Context, width: f32, events: Vec<Event>) {
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 844.))),
                events,
                ..Default::default()
            },
            |ctx| app.screen(ctx),
        );
        assert!(!out.shapes.is_empty());
    }
    #[test]
    fn tap_spotlight_on_phone_and_tablet() {
        for w in [320., 390., 768.] {
            let ctx = Context::default();
            let mut app = SkyZik {
                path: Some("example".into()),
                ..Default::default()
            };
            frame(&mut app, &ctx, w, vec![]);
            let pos = pos2(w / 2., 210.);
            for pressed in [true, false] {
                frame(
                    &mut app,
                    &ctx,
                    w,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(app.editor, Some((0, 0)));
            frame(&mut app, &ctx, w, vec![]);
            app.close();
            app.library = true;
            frame(&mut app, &ctx, w, vec![]);
        }
    }
    #[test]
    fn progress_round_trip_and_removal() {
        let path = Some(std::env::temp_dir().join(format!("skyzik-{}.txt", std::process::id())));
        let mut app = SkyZik::open(path.clone());
        let id = SHOWS[0].id;
        app.save(id, Some(12));
        let mut restored = SkyZik::open(path.clone());
        assert_eq!(restored.saved.get(&id), Some(&12));
        restored.save(id, None);
        assert!(SkyZik::open(path.clone()).saved.is_empty());
        fs::remove_file(path.unwrap()).unwrap();
    }
}
