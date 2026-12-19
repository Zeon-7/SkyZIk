use egui::*;
include!(concat!(env!("OUT_DIR"), "/assets.rs"));

fn texture(ui: &Ui, key: Id, data: &[u8]) -> Option<TextureHandle> {
    if let Some(old) = ui.ctx().data(|d| d.get_temp::<Option<TextureHandle>>(key)) {
        return old;
    }
    let result = image::load_from_memory(data).ok().map(|img| {
        let rgba = img.into_rgba8();
        ui.ctx().load_texture(
            "TMDB",
            ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize],
                rgba.as_raw(),
            ),
            TextureOptions::LINEAR,
        )
    });
    ui.ctx().data_mut(|d| d.insert_temp(key, result.clone()));
    result
}
pub fn paint(ui: &Ui, id: u32, r: Rect, wide: bool) -> Option<()> {
    let data = asset(id, wide)?;
    let handle = texture(ui, Id::new(("tmdb", id, wide)), data)?;
    let ratio = r.aspect_ratio() / handle.aspect_ratio();
    let size = vec2(ratio.min(1.), (1. / ratio).min(1.));
    Image::new((handle.id(), r.size()))
        .uv(Rect::from_center_size(pos2(0.5, 0.5), size))
        .corner_radius(10)
        .paint_at(ui, r);
    Some(())
}
pub fn credits(ui: &mut Ui) {
    if !super::SHOWS
        .iter()
        .any(|s| asset(s.id, true).is_some() || asset(s.id, false).is_some())
    {
        return;
    }
    ui.separator();
    ui.heading("Credits");
    if let Some(logo) = texture(ui, Id::new("tmdb-logo"), include_bytes!("../tmdb.png")) {
        ui.image((logo.id(), logo.size_vec2() * 0.45));
    }
    ui.label("This product uses the TMDB API but is not endorsed or certified by TMDB.");
}
