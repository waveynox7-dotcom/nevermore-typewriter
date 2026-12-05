use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::Path;
use std::sync::Arc;

pub const FONT_TYPEWRITER: &str = "TypewriterMono";
pub const FONT_TYPEWRITER_BOLD: &str = "TypewriterMonoBold";
pub const FONT_EDITORIAL: &str = "EditorialSerif";

/// Registers authentic typewriter monospace (regular + bold Pica ink weight) and editorial serif fonts.
pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let mono_candidates = [
        r"C:\Windows\Fonts\cour.ttf",
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(Path::new(path)) {
            fonts
                .font_data
                .insert(FONT_TYPEWRITER.to_owned(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, FONT_TYPEWRITER.to_owned());
            fonts
                .families
                .insert(FontFamily::Name(FONT_TYPEWRITER.into()), vec![FONT_TYPEWRITER.to_owned()]);
            break;
        }
    }

    let mono_bold_candidates = [
        r"C:\Windows\Fonts\courbd.ttf",
        r"C:\Windows\Fonts\consolab.ttf",
        r"C:\Windows\Fonts\cour.ttf",
    ];
    for path in mono_bold_candidates {
        if let Ok(bytes) = std::fs::read(Path::new(path)) {
            fonts.font_data.insert(
                FONT_TYPEWRITER_BOLD.to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts.families.insert(
                FontFamily::Name(FONT_TYPEWRITER_BOLD.into()),
                vec![FONT_TYPEWRITER_BOLD.to_owned()],
            );
            break;
        }
    }

    let serif_candidates = [
        r"C:\Windows\Fonts\BASKVILL.TTF",
        r"C:\Windows\Fonts\georgia.ttf",
        r"C:\Windows\Fonts\times.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    ];
    for path in serif_candidates {
        if let Ok(bytes) = std::fs::read(Path::new(path)) {
            fonts
                .font_data
                .insert(FONT_EDITORIAL.to_owned(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .insert(FontFamily::Name(FONT_EDITORIAL.into()), vec![FONT_EDITORIAL.to_owned()]);
            break;
        }
    }

    let mono_fallback = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .entry(FontFamily::Name(FONT_TYPEWRITER.into()))
        .or_insert_with(|| mono_fallback.clone());
    fonts
        .families
        .entry(FontFamily::Name(FONT_TYPEWRITER_BOLD.into()))
        .or_insert(mono_fallback);

    let prop_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .entry(FontFamily::Name(FONT_EDITORIAL.into()))
        .or_insert(prop_fallback);

    ctx.set_fonts(fonts);
}

pub fn typewriter_family() -> FontFamily {
    FontFamily::Name(FONT_TYPEWRITER.into())
}

pub fn typewriter_ink_family() -> FontFamily {
    FontFamily::Name(FONT_TYPEWRITER_BOLD.into())
}

pub fn editorial_family() -> FontFamily {
    FontFamily::Name(FONT_EDITORIAL.into())
}
