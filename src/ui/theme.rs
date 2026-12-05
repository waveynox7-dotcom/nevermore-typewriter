use eframe::egui::Color32;

/// Central color palette tuned to Wednesday's matte-black enclosed typewriter, mahogany keywell, and textured rag paper.
pub struct Palette;

impl Palette {
    // Desk & structural surfaces
    pub const DESK_BG: Color32 = Color32::from_rgb(13, 12, 13);
    pub const DESK_GRAIN: Color32 = Color32::from_rgb(20, 17, 16);
    pub const SIDEBAR_BG: Color32 = Color32::from_rgb(17, 17, 19);
    pub const SIDEBAR_ACTIVE: Color32 = Color32::from_rgb(31, 30, 34);
    pub const SIDEBAR_BORDER: Color32 = Color32::from_rgb(42, 40, 44);
    pub const TOPBAR_BG: Color32 = Color32::from_rgb(18, 18, 20);

    // Text on dark surfaces
    pub const UI_TEXT: Color32 = Color32::from_rgb(222, 217, 206);
    pub const UI_MUTED: Color32 = Color32::from_rgb(138, 134, 126);
    pub const UI_DIM: Color32 = Color32::from_rgb(88, 85, 80);

    // Clean solid stone-parchment stationery paper (matches user reference, no speckles)
    pub const PAPER_BASE: Color32 = Color32::from_rgb(210, 204, 192);
    pub const PAPER_EDGE: Color32 = Color32::from_rgb(176, 170, 158);
    pub const PAPER_SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 135);
    pub const PAPER_MARGIN_RULE: Color32 = Color32::from_rgba_premultiplied(120, 112, 100, 32);

    // Typewriter ribbon inks
    pub const INK_BLACK: Color32 = Color32::from_rgb(25, 22, 20);
    pub const INK_RED: Color32 = Color32::from_rgb(136, 30, 30);

    // Enclosed matte-black hood, side cheeks, and dark mahogany keywell floor
    pub const IRON_BODY: Color32 = Color32::from_rgb(20, 20, 23);
    pub const IRON_HOOD: Color32 = Color32::from_rgb(27, 27, 31);
    pub const IRON_HOOD_SPECULAR: Color32 = Color32::from_rgb(66, 63, 60);
    pub const IRON_WELL: Color32 = Color32::from_rgb(10, 10, 12);
    pub const IRON_BEVEL: Color32 = Color32::from_rgb(48, 46, 51);
    pub const MAHOGANY_DARK: Color32 = Color32::from_rgb(38, 16, 11);
    pub const MAHOGANY_GRAIN: Color32 = Color32::from_rgb(56, 24, 16);

    // Machined chrome/nickel & gold accents
    pub const NICKEL_LIGHT: Color32 = Color32::from_rgb(208, 205, 198);
    pub const NICKEL_MID: Color32 = Color32::from_rgb(142, 138, 131);
    pub const NICKEL_DARK: Color32 = Color32::from_rgb(72, 70, 67);
    pub const BRASS_ACCENT: Color32 = Color32::from_rgb(184, 152, 86);
    pub const PLATEN_RUBBER: Color32 = Color32::from_rgb(24, 24, 27);
    pub const PLATEN_HIGHLIGHT: Color32 = Color32::from_rgb(54, 54, 58);

    // Floating round silver-ringed keycaps
    pub const KEY_RING: Color32 = Color32::from_rgb(194, 190, 182);
    pub const KEY_RING_SHADOW: Color32 = Color32::from_rgb(68, 66, 62);
    pub const KEY_DISH: Color32 = Color32::from_rgb(19, 19, 22);
    pub const KEY_DISH_PRESSED: Color32 = Color32::from_rgb(10, 10, 12);
    pub const KEY_LEGEND: Color32 = Color32::from_rgb(232, 226, 214);
}
