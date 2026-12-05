use eframe::egui::IconData;
use std::sync::Arc;

include!("crest_sdf.rs");

pub fn build_window_icon() -> Arc<IconData> {
    let size = 64u32;
    Arc::new(IconData {
        rgba: render_wa_crest_pixels(size, false),
        width: size,
        height: size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wa_icon_has_expected_rgba_size_and_opaque_center() {
        let rgba = render_wa_crest_pixels(64, false);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        let center_alpha = rgba[((32 * 64 + 32) * 4) + 3];
        assert_eq!(center_alpha, 255);
    }
}
