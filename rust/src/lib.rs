mod art;
mod guide;
use egui::*;
use std::{collections::BTreeMap, fs, path::PathBuf};

const INK: Color32 = Color32::from_rgb(6, 10, 20);
const PANEL: Color32 = Color32::from_rgb(28, 31, 51);
const MINT: Color32 = Color32::from_rgb(97, 207, 255);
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
    guide: guide::Guide,
    browser_failed: bool,
    path: Option<PathBuf>,
    saved: BTreeMap<u32, u16>,
    library: bool,
    genres: bool,
    feature: usize,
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
        self.guide.active = false;
        self.browser_failed = false;
        self.editor = None;
        self.confirm = false;
        self.error = false;
    }
    pub fn screen(&mut self, ctx: &Context) {
        let frame = Frame::new().fill(INK).inner_margin(16);
        if self.editor.is_none() {
            TopBottomPanel::bottom("navigation")
                .exact_height(66.)
                .frame(
                    Frame::new()
                        .fill(Color32::from_rgb(13, 19, 33))
                        .inner_margin(6),
                )
                .show(ctx, |ui| {
                    ui.columns(3, |cols| {
                        for (i, text) in ["Home", "Genres", "My list"].iter().enumerate() {
                            let active = if self.library {
                                2
                            } else if self.genres {
                                1
                            } else {
                                0
                            };
                            if nav(&mut cols[i], i, text, i == active) {
                                self.library = i == 2;
                                self.genres = i == 1;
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
                    let n = self.saved.len();
                    if self.editor.is_none()
                        && ui
                            .add(
                                Button::new(RichText::new(format!("Saved  {n}")).color(DIM))
                                    .fill(PANEL)
                                    .corner_radius(12)
                                    .min_size(vec2(82., 32.)),
                            )
                            .clicked()
                    {
                        self.library = true;
                        self.genres = false;
                        self.genre = None;
                    }
                });
            });
            if self.path.is_none() {
                ui.colored_label(DIM, "Session only · storage unavailable");
            }
            if self.error {
                ui.colored_label(Color32::LIGHT_RED, "Could not access saved progress.");
            }
            ScrollArea::vertical()
                .id_salt((
                    self.genres,
                    self.library,
                    self.editor.map(|e| e.0),
                    self.guide.active,
                    self.genre,
                ))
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
        if !self.library && !self.genres {
            self.hero(ui);
            let continuing = self.continuing();
            if !continuing.is_empty() {
                self.shelf(ui, "Continue watching", &continuing, true);
            }
            self.shelf(ui, "Action & adventure", &[2, 6, 7, 5, 8], false);
            self.shelf(ui, "More to explore", &[3, 1, 4, 8, 0], false);
            art::credits(ui);
            return;
        }
        heading(ui, if self.library { "My list" } else { "Genres" });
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
        let ids = SHOWS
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
            .collect::<Vec<_>>();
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
    fn continuing(&self) -> Vec<usize> {
        SHOWS
            .iter()
            .enumerate()
            .filter(|(_, s)| self.saved.get(&s.id).is_some_and(|&n| n > 0 && n < s.total))
            .map(|(i, _)| i)
            .collect()
    }
    fn open_show(&mut self, i: usize) {
        self.editor = Some((i, self.saved.get(&SHOWS[i].id).copied().unwrap_or_default()));
    }
    fn hero(&mut self, ui: &mut Ui) {
        let features = [0, 8, 3, 6, 4];
        let i = features[self.feature];
        let show = &SHOWS[i];
        let w = ui.available_width();
        let h = (w * 0.94).clamp(296., 408.);
        let (r, tap) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        cover(ui, i, r, true);
        let p = ui.painter();
        let mut mesh = Mesh::default();
        for (t, a) in [(0., 0), (0.33, 0), (0.64, 167), (0.86, 248), (1., 255)] {
            for x in [r.left(), r.right()] {
                mesh.colored_vertex(
                    pos2(x, r.top() + h * t),
                    Color32::from_rgba_unmultiplied(6, 10, 20, a),
                );
            }
        }
        for j in [0, 2, 4, 6] {
            mesh.add_triangle(j, j + 1, j + 2);
            mesh.add_triangle(j + 1, j + 2, j + 3);
        }
        p.add(mesh);
        let y = r.bottom();
        let x = r.center().x;
        let (name, sub) = show.title.split_once(": ").unwrap_or((show.title, ""));
        let center = |dy: f32, text: &str, size: f32, color| {
            p.text(
                pos2(x, y - dy),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(size),
                color,
            )
        };
        center(
            if sub.is_empty() { 111. } else { 129. },
            &name.to_uppercase(),
            (w / 9.).min(36.).min(w * 1.32 / name.len() as f32),
            WHITE,
        );
        if !sub.is_empty() {
            center(101., sub, 17., WHITE);
        }
        center(
            77.,
            &format!("{}    •    {} episodes", show.genre, show.total),
            14.,
            DIM,
        );
        let mut navigation = false;
        for left in [true, false] {
            let cx = if left {
                r.left() + 23.
            } else {
                r.right() - 23.
            };
            let c = pos2(cx, r.top() + h * 0.37);
            let dir = if left { -1. } else { 1. };
            p.circle_filled(c, 15., Color32::from_black_alpha(132));
            p.line_segment(
                [c + vec2(-dir * 3., -6.), c + vec2(dir * 3., 0.)],
                Stroke::new(2.0_f32, WHITE),
            );
            p.line_segment(
                [c + vec2(dir * 3., 0.), c + vec2(-dir * 3., 6.)],
                Stroke::new(2.0_f32, WHITE),
            );
            if ui
                .interact(
                    Rect::from_center_size(c, vec2(46., 48.)),
                    ui.id().with(("feature", left)),
                    Sense::click(),
                )
                .clicked()
            {
                self.feature =
                    (self.feature + if left { features.len() - 1 } else { 1 }) % features.len();
                navigation = true;
            }
        }
        let width = (w - 30.).min(360.) / 2.;
        let saved = self.saved.contains_key(&show.id);
        for (k, label) in ["Details", if saved { "In my list" } else { "+  My list" }]
            .iter()
            .enumerate()
        {
            let b = Rect::from_center_size(
                pos2(x + (k as f32 - 0.5) * (width + 10.), y - 34.),
                vec2(width, 44.),
            );
            p.rect_filled(b, 9, if k == 0 { WHITE } else { PANEL });
            p.text(
                b.center(),
                Align2::CENTER_CENTER,
                *label,
                FontId::proportional(16.),
                if k == 0 { INK } else { WHITE },
            );
            if ui
                .interact(b, ui.id().with(("cta", k)), Sense::click())
                .clicked()
            {
                navigation = true;
                if k == 1 && !saved {
                    self.save(show.id, Some(0));
                } else {
                    self.open_show(i);
                }
            }
        }
        if tap.clicked() && !navigation {
            self.open_show(i);
        }
        for j in 0..features.len() {
            let active = j == self.feature;
            p.rect_filled(
                Rect::from_center_size(
                    pos2(x + (j as f32 - 2.) * 16., y - 1.),
                    vec2(if active { 14. } else { 5. }, 5.),
                ),
                3,
                if active {
                    MINT
                } else {
                    Color32::from_gray(100)
                },
            );
        }
    }
    fn shelf(&mut self, ui: &mut Ui, title: &str, ids: &[usize], wide: bool) {
        ui.add_space(5.);
        ui.label(RichText::new(title).strong().size(20.).color(WHITE));
        let w = if wide {
            205.
        } else {
            (ui.available_width() * 0.36).clamp(112., 158.)
        };
        ScrollArea::horizontal()
            .id_salt(title)
            .auto_shrink([false, true])
            .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    for &i in ids {
                        ui.allocate_ui_with_layout(
                            vec2(w, 1.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                self.tile(ui, i, wide);
                            },
                        );
                    }
                });
            });
    }
    fn tile(&mut self, ui: &mut Ui, i: usize, wide: bool) {
        let show = &SHOWS[i];
        let w = ui.available_width();
        let h = if wide { 110. } else { w * 1.37 };
        let n = self.saved.get(&show.id).copied();
        let (r, response) = ui.allocate_exact_size(vec2(w, h + 46.), Sense::click());
        let art = Rect::from_min_size(r.min, vec2(w, h));
        cover(ui, i, art, wide);
        let p = ui.painter_at(r);
        let mut job = egui::text::LayoutJob::simple_singleline(
            show.title.into(),
            FontId::proportional(15.),
            WHITE,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(w);
        p.galley(art.left_bottom() + vec2(0., 5.), p.layout_job(job), WHITE);
        let caption = match n {
            Some(v) if v == show.total => "Completed".to_string(),
            Some(v) if v > 0 => format!("Next: Episode {}", v + 1),
            _ => show.genre.to_owned(),
        };
        p.text(
            art.left_bottom() + vec2(0., 26.),
            Align2::LEFT_TOP,
            caption,
            FontId::proportional(13.),
            if n.is_some() { MINT } else { DIM },
        );
        if let Some(v) = n {
            let line = art.left_bottom() - vec2(-6., 7.);
            p.line_segment(
                [line, line + vec2(w - 12., 0.)],
                Stroke::new(4.0_f32, PANEL),
            );
            if v > 0 {
                p.line_segment(
                    [
                        line,
                        line + vec2((w - 12.) * v as f32 / show.total as f32, 0.),
                    ],
                    Stroke::new(4.0_f32, MINT),
                );
            }
        }
        if response.clicked() {
            self.open_show(i);
        }
    }
    fn details(&mut self, ui: &mut Ui, i: usize, mut n: u16) {
        if self.guide.active {
            self.guide.show(ui, &SHOWS[i]);
            return;
        }
        let show = &SHOWS[i];
        if action(ui, "Back", false) {
            self.close();
            return;
        }
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.), Sense::hover());
        cover(ui, i, r, true);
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
        ui.colored_label(DIM, watch_hint(n, show.total));
        if action(ui, "Open AnimePahe in browser", false) {
            self.browser_failed = !open_provider(ui.ctx());
        }
        if self.browser_failed {
            ui.colored_label(
                Color32::LIGHT_RED,
                "Could not open the browser. Visit animepahe.pw manually.",
            );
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
        if self.editor.is_some() && action(ui, "Episodes & schedule", false) {
            self.guide.open();
        }
        if exists && action(ui, "Remove", false) {
            self.confirm = true;
        }
    }
}
const PROVIDER_HOME: &str = "https://animepahe.pw/";

fn watch_hint(watched: u16, total: u16) -> String {
    if watched >= total {
        "Completed · Search the site to rewatch".into()
    } else {
        format!(
            "Next: Episode {} · Search by title on the site",
            watched + 1
        )
    }
}

fn open_provider(_ctx: &Context) -> bool {
    #[cfg(target_os = "android")]
    {
        webbrowser::open(PROVIDER_HOME).is_ok()
    }
    #[cfg(not(target_os = "android"))]
    {
        _ctx.open_url(egui::OpenUrl::new_tab(PROVIDER_HOME));
        true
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
fn nav(ui: &mut Ui, i: usize, label: &str, active: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 54.), Sense::click());
    let c = r.center_top() + vec2(0., 15.);
    let p = ui.painter();
    let color = if active { MINT } else { DIM };
    let stroke = Stroke::new(1.8_f32, color);
    let path = |points: Vec<Vec2>| {
        p.add(Shape::line(
            points.into_iter().map(|v| c + v).collect(),
            stroke,
        ))
    };
    match i {
        0 => {
            path(vec![
                vec2(-10., 0.),
                vec2(0., -9.),
                vec2(10., 0.),
                vec2(8., 0.),
                vec2(8., 9.),
                vec2(2., 9.),
                vec2(2., 3.),
                vec2(-2., 3.),
                vec2(-2., 9.),
                vec2(-8., 9.),
                vec2(-8., 0.),
                vec2(-10., 0.),
            ]);
        }
        1 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    p.rect_stroke(
                        Rect::from_center_size(c + vec2(x, y), vec2(7., 7.)),
                        2,
                        stroke,
                        StrokeKind::Middle,
                    );
                }
            }
        }
        _ => {
            path(vec![
                vec2(-7., -9.),
                vec2(7., -9.),
                vec2(7., 9.),
                vec2(0., 4.),
                vec2(-7., 9.),
                vec2(-7., -9.),
            ]);
        }
    }
    p.text(
        c + vec2(0., 22.),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.),
        color,
    );
    res.clicked()
}

// One bundled texture, with a square cell for each catalogue entry.
fn cover(ui: &Ui, i: usize, r: Rect, wide: bool) {
    if !ui.is_rect_visible(r) {
        return;
    }
    if art::paint(ui, SHOWS[i].id, r, wide).is_some() {
        return;
    }
    let key = Id::new("catalogue-art");
    let texture = ui
        .ctx()
        .data(|d| d.get_temp::<TextureHandle>(key))
        .unwrap_or_else(|| {
            let rgb = image::load_from_memory(include_bytes!("../covers.jpg"))
                .expect("embedded covers")
                .into_rgb8();
            let handle = ui.ctx().load_texture(
                "illustrations",
                ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], rgb.as_raw()),
                TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(key, handle.clone()));
            handle
        });
    let ratio = r.aspect_ratio();
    let size = vec2(ratio.min(1.), (1. / ratio).min(1.)) * 0.328;
    let origin = pos2((i % 3) as f32 / 3., (i / 3) as f32 / 3.);
    let offset = (Vec2::splat(1. / 3.) - size) * vec2(0.5, 0.27);
    Image::new((texture.id(), r.size()))
        .uv(Rect::from_min_size(origin + offset, size))
        .corner_radius(10)
        .paint_at(ui, r);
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
    #[test]
    fn carousel_quick_add_and_navigation() {
        let ctx = Context::default();
        let mut app = SkyZik::default();
        let tap = |app: &mut SkyZik, pos: Pos2| {
            frame(app, &ctx, 390., vec![Event::PointerMoved(pos)]);
            frame(app, &ctx, 390., vec![]);
            for pressed in [true, false] {
                frame(
                    app,
                    &ctx,
                    390.,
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
        };
        tap(&mut app, pos2(351., 202.));
        assert_eq!(app.feature, 1);
        assert!(app.editor.is_none());
        tap(&mut app, pos2(270., 385.));
        assert_eq!(app.saved.get(&SHOWS[8].id), Some(&0));
        assert!(app.continuing().is_empty());
        app.save(SHOWS[8].id, Some(5));
        assert_eq!(app.continuing(), vec![8]);
        tap(&mut app, pos2(106., 523.));
        assert_eq!(app.editor, Some((8, 5)));
        app.save(SHOWS[8].id, Some(SHOWS[8].total));
        assert!(app.continuing().is_empty());
        tap(&mut app, pos2(196., 811.));
        assert!(app.genres);
        tap(&mut app, pos2(320., 811.));
        assert!(app.library && !app.genres);
    }

    #[test]
    fn browser_shortcut_only_requests_the_homepage() {
        let ctx = Context::default();
        let mut app = SkyZik::default();
        app.saved.insert(SHOWS[0].id, 4);
        app.open_show(0);
        let pos = pos2(180., 475.);
        let mut render = |events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(390., 844.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.screen(ctx),
            )
        };
        let press = |pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        let _ = render(vec![]);
        let _ = render(press(true));
        let out = render(press(false));
        let urls: Vec<_> = out
            .platform_output
            .commands
            .iter()
            .filter_map(|cmd| match cmd {
                egui::OutputCommand::OpenUrl(target) => Some(target.url.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(urls, ["https://animepahe.pw/"]);
        assert_eq!(app.editor, Some((0, 4)));
        assert_eq!(app.saved[&SHOWS[0].id], 4);
        assert!(watch_hint(4, 28).contains("Episode 5"));
        assert!(watch_hint(28, 28).starts_with("Completed"));
    }
}
