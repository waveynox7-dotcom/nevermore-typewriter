use crate::model::{
    InkColor, KEYBOARD_LAYOUT, KeyDef, KeyId, MARGIN_BELL_COLUMN, TYPEBAR_COUNT,
    TypewriterMechanics,
};
use crate::ui::fonts::typewriter_family;
use crate::ui::paper::PAPER_WIDTH;
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    Vec2,
};
use std::f32::consts::{PI, TAU};

/// Action emitted when the user clicks a mechanical control or keycap directly on the typewriter UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypewriterUiAction {
    ClickKey(KeyId),
    ToggleInkColor,
    CarriageReturnLever,
}

/// Renders Wednesday's matte-black enclosed-hood typewriter with central semicircular typebar well,
/// chrome wire type-guide, mahogany keywell floor, floating round silver-bezel keys, and long spacebar.
pub fn render_typewriter_machine(
    ui: &mut egui::Ui,
    rect: Rect,
    carriage_shift_px: f32,
    char_advance: f32,
    cursor_col: usize,
    mech: &TypewriterMechanics,
) -> Option<TypewriterUiAction> {
    let mut action: Option<TypewriterUiAction> = None;
    let painter = ui.painter_at(rect);

    // Desk continuation beneath the machine.
    painter.rect_filled(rect, 0.0, Palette::DESK_BG);
    let slat_step = 44.0;
    let mut sx = rect.left();
    while sx < rect.right() {
        painter.line_segment(
            [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
            Stroke::new(1.0, Palette::DESK_GRAIN),
        );
        sx += slat_step;
    }

    let machine_w = (rect.width() - 40.0).clamp(640.0, 910.0);
    let machine_h = (rect.height() - 4.0).clamp(255.0, 405.0);
    let cx = rect.center().x;
    let top_y = rect.top();
    let machine_rect = Rect::from_min_size(
        Pos2::new(cx - machine_w * 0.5, top_y),
        Vec2::new(machine_w, machine_h),
    );

    // 1. Sliding Carriage + Rubber Platen + Chrome Paper Bail + Pinch Rollers flush with paper bottom.
    let platen_y = top_y + 10.0;
    let platen_h = 30.0;
    let platen_w = PAPER_WIDTH + 60.0;
    let carriage_cx = cx + carriage_shift_px;
    let platen_rect = Rect::from_center_size(
        Pos2::new(carriage_cx, platen_y),
        Vec2::new(platen_w, platen_h),
    );

    // Carriage steel rail behind platen.
    let rail_rect = Rect::from_center_size(
        Pos2::new(cx, platen_y + 6.0),
        Vec2::new(machine_w * 0.90, 12.0),
    );
    painter.rect_filled(rail_rect, CornerRadius::same(3), Palette::IRON_WELL);

    // Curved Chrome Carriage Return Lever on left end of carriage (clickable).
    let lever_swing = mech.return_lever_swing * 22.0;
    let lever_base = Pos2::new(platen_rect.left() - 14.0, platen_y + 4.0);
    let lever_elbow = Pos2::new(platen_rect.left() - 46.0 + lever_swing * 0.45, platen_y + 1.0);
    let lever_tip = Pos2::new(
        platen_rect.left() - 62.0 + lever_swing * 0.75,
        platen_y - 20.0 + lever_swing * 0.75,
    );
    painter.line_segment(
        [lever_base, lever_elbow],
        Stroke::new(5.5, Palette::NICKEL_MID),
    );
    painter.line_segment(
        [lever_elbow, lever_tip],
        Stroke::new(4.5, Palette::NICKEL_LIGHT),
    );
    painter.circle_filled(lever_tip, 5.5, Palette::NICKEL_LIGHT);
    painter.circle_stroke(lever_tip, 5.5, Stroke::new(1.0, Palette::NICKEL_DARK));

    let lever_hit = Rect::from_min_max(
        Pos2::new(lever_tip.x - 16.0, lever_tip.y - 12.0),
        Pos2::new(lever_base.x + 6.0, lever_base.y + 14.0),
    );
    if ui
        .interact(lever_hit, ui.id().with("carriage_return_lever"), Sense::click())
        .on_hover_text("Carriage Return (Enter)")
        .clicked()
    {
        action = Some(TypewriterUiAction::CarriageReturnLever);
    }

    draw_platen_knob(&painter, Pos2::new(platen_rect.left() - 14.0, platen_y), true, mech.platen_angle);
    draw_platen_knob(&painter, Pos2::new(platen_rect.right() + 14.0, platen_y), false, mech.platen_angle);

    // Rubber platen roller.
    painter.rect_filled(platen_rect, CornerRadius::same(5), Palette::PLATEN_RUBBER);
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(platen_rect.left() + 4.0, platen_rect.top() + 3.0),
            Pos2::new(platen_rect.right() - 4.0, platen_rect.top() + 8.0),
        ),
        CornerRadius::same(2),
        Palette::PLATEN_HIGHLIGHT,
    );

    // Chrome paper bail bar + dark cylindrical pinch rollers (matches photo).
    let bail_y = platen_y - 4.0;
    painter.line_segment(
        [
            Pos2::new(platen_rect.left() + 14.0, bail_y),
            Pos2::new(platen_rect.right() - 14.0, bail_y),
        ],
        Stroke::new(2.6, Palette::NICKEL_LIGHT),
    );
    for offset_x in [-PAPER_WIDTH * 0.24, PAPER_WIDTH * 0.24] {
        let roller = Rect::from_center_size(
            Pos2::new(carriage_cx + offset_x, bail_y),
            Vec2::new(22.0, 11.0),
        );
        painter.rect_filled(roller, CornerRadius::same(3), Color32::from_rgb(26, 26, 29));
        painter.rect_stroke(
            roller,
            CornerRadius::same(3),
            Stroke::new(1.0, Palette::NICKEL_MID),
            StrokeKind::Inside,
        );
    }

    // Subtle margin scale strip under platen.
    let scale_rect = Rect::from_min_max(
        Pos2::new(platen_rect.left() + 16.0, platen_y + 10.0),
        Pos2::new(platen_rect.right() - 16.0, platen_y + 17.0),
    );
    painter.rect_filled(scale_rect, CornerRadius::same(1), Color32::from_rgb(36, 36, 40));
    let scale_left = carriage_cx - PAPER_WIDTH * 0.5 + 58.0;
    let needle_x = (scale_left + (cursor_col.min(76) as f32) * char_advance)
        .clamp(scale_rect.left() + 4.0, scale_rect.right() - 4.0);
    let needle_color = if cursor_col >= MARGIN_BELL_COLUMN || mech.bell_ring_flash > 0.05 {
        Palette::INK_RED
    } else {
        Palette::BRASS_ACCENT
    };
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(needle_x, scale_rect.top() - 1.0),
            Pos2::new(needle_x - 3.5, scale_rect.bottom() + 2.0),
            Pos2::new(needle_x + 3.5, scale_rect.bottom() + 2.0),
        ],
        needle_color,
        Stroke::NONE,
    ));

    // 2. Stepped Matte-Black Main Body & Enclosed Smooth Hood (matches photo silhouette).
    let body_top = platen_y + 16.0;
    let body_rect = Rect::from_min_max(
        Pos2::new(machine_rect.left(), body_top),
        Pos2::new(machine_rect.right(), machine_rect.bottom()),
    );

    // Desk shadow.
    painter.rect_filled(
        body_rect.translate(Vec2::new(0.0, 6.0)).expand2(Vec2::new(10.0, 2.0)),
        CornerRadius::same(12),
        Color32::from_rgba_premultiplied(0, 0, 0, 155),
    );

    // Outer stepped cast-iron frame.
    painter.rect_filled(body_rect, CornerRadius::same(10), Palette::IRON_BODY);
    painter.rect_stroke(
        body_rect,
        CornerRadius::same(10),
        Stroke::new(1.5, Palette::IRON_BEVEL),
        StrokeKind::Inside,
    );

    // Enclosed matte-black upper hood with subtle brushed-satin front shoulder highlight.
    let hood_h = (body_rect.height() * 0.34).clamp(76.0, 114.0);
    let hood_rect = Rect::from_min_max(
        Pos2::new(body_rect.left() + 18.0, body_rect.top() + 2.0),
        Pos2::new(body_rect.right() - 18.0, body_rect.top() + hood_h),
    );
    painter.rect_filled(hood_rect, CornerRadius::same(8), Palette::IRON_HOOD);
    // Warm subtle rounded shoulder specular highlight across the enclosed hood.
    let shoulder_y = hood_rect.bottom() - 22.0;
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(hood_rect.left() + 8.0, shoulder_y),
            Pos2::new(hood_rect.right() - 8.0, shoulder_y + 7.0),
        ),
        CornerRadius::same(3),
        Color32::from_rgba_unmultiplied(92, 82, 70, 38),
    );
    painter.line_segment(
        [
            Pos2::new(hood_rect.left() + 6.0, hood_rect.bottom() - 2.0),
            Pos2::new(hood_rect.right() - 6.0, hood_rect.bottom() - 2.0),
        ],
        Stroke::new(1.5, Palette::IRON_HOOD_SPECULAR),
    );

    // Central semicircular cutout in the enclosed hood revealing the typebar basket & chrome wings.
    let well_w = (hood_rect.width() * 0.44).clamp(250.0, 360.0);
    let basket_well = Rect::from_min_max(
        Pos2::new(cx - well_w * 0.5, hood_rect.top() + 4.0),
        Pos2::new(cx + well_w * 0.5, hood_rect.top() + hood_h * 0.62),
    );
    painter.rect_filled(
        basket_well,
        CornerRadius {
            nw: 6,
            ne: 6,
            sw: 48,
            se: 48,
        },
        Palette::IRON_WELL,
    );
    painter.rect_stroke(
        basket_well,
        CornerRadius {
            nw: 6,
            ne: 6,
            sw: 48,
            se: 48,
        },
        Stroke::new(1.5, Palette::NICKEL_DARK),
        StrokeKind::Inside,
    );

    // Flared chrome cowl wings inside the central cutout (visible in photo).
    painter.line_segment(
        [
            Pos2::new(basket_well.left() + 18.0, basket_well.bottom() - 6.0),
            Pos2::new(cx - 26.0, basket_well.top() + 14.0),
        ],
        Stroke::new(2.8, Palette::NICKEL_LIGHT),
    );
    painter.line_segment(
        [
            Pos2::new(basket_well.right() - 18.0, basket_well.bottom() - 6.0),
            Pos2::new(cx + 26.0, basket_well.top() + 14.0),
        ],
        Stroke::new(2.8, Palette::NICKEL_LIGHT),
    );

    // Tall central trapezoidal wire type-guide / vibrator loop sticking up into the platen strike zone.
    let strike_anvil = Pos2::new(cx, platen_y + 10.0);
    let guide_lift = mech.vibrator_lift * 8.0;
    let guide_pts = vec![
        Pos2::new(cx - 10.0, basket_well.top() + 6.0),
        Pos2::new(cx - 6.0, platen_y + 2.0 - guide_lift),
        Pos2::new(cx + 6.0, platen_y + 2.0 - guide_lift),
        Pos2::new(cx + 10.0, basket_well.top() + 6.0),
    ];
    painter.add(Shape::line(guide_pts, Stroke::new(2.2, Palette::NICKEL_LIGHT)));

    // Ribbon strip through center guide.
    let ribbon_color = match mech.ink_color {
        InkColor::Black => Color32::from_rgb(32, 31, 34),
        InkColor::Red => Palette::INK_RED,
    };
    painter.line_segment(
        [
            Pos2::new(cx - 16.0, basket_well.top() + 12.0 - guide_lift),
            Pos2::new(cx + 16.0, basket_well.top() + 12.0 - guide_lift),
        ],
        Stroke::new(3.5, ribbon_color),
    );

    // Slotted typebar basket & striking steel typebars inside central cutout.
    draw_typebar_basket(&painter, basket_well, strike_anvil, mech);

    // Brass bell flash & discreet Black/Red ribbon selector lever on right cheek.
    draw_margin_bell(
        &painter,
        Pos2::new(hood_rect.left() + 24.0, hood_rect.top() + 24.0),
        mech.bell_ring_flash,
    );
    if draw_ribbon_selector(
        ui,
        &painter,
        Pos2::new(hood_rect.right() - 26.0, hood_rect.center().y),
        mech.ink_color,
    ) {
        action = Some(TypewriterUiAction::ToggleInkColor);
    }

    // 3. Recessed Mahogany Woodgrain Keywell + Floating Silver-Rimmed Keys on Visible Stems.
    let keybed_rect = Rect::from_min_max(
        Pos2::new(body_rect.left() + 28.0, hood_rect.bottom() + 6.0),
        Pos2::new(body_rect.right() - 28.0, body_rect.bottom() - 12.0),
    );
    painter.rect_filled(keybed_rect, CornerRadius::same(8), Palette::MAHOGANY_DARK);
    // Subtle dark mahogany woodgrain lines across the keywell floor.
    let mut gy = keybed_rect.top() + 6.0;
    while gy < keybed_rect.bottom() - 4.0 {
        painter.line_segment(
            [
                Pos2::new(keybed_rect.left() + 4.0, gy),
                Pos2::new(keybed_rect.right() - 4.0, gy + 1.5),
            ],
            Stroke::new(1.1, Palette::MAHOGANY_GRAIN),
        );
        gy += 9.0;
    }
    // Deep recessed top shadow cast by the hood onto the mahogany keywell.
    painter.rect_filled(
        Rect::from_min_max(
            keybed_rect.min,
            Pos2::new(keybed_rect.right(), keybed_rect.top() + 14.0),
        ),
        CornerRadius::same(4),
        Color32::from_rgba_premultiplied(0, 0, 0, 120),
    );
    painter.rect_stroke(
        keybed_rect,
        CornerRadius::same(8),
        Stroke::new(1.5, Palette::IRON_WELL),
        StrokeKind::Inside,
    );

    // Keygrid sizing symmetrically centered around 12.65 column units.
    let max_cols = 12.65_f32;
    let rows = 5.0_f32;
    let unit_w = ((keybed_rect.width() - 24.0) / max_cols).min(56.0);
    let row_h = ((keybed_rect.height() - 12.0) / rows).min(46.0);
    let grid_w = max_cols * unit_w;
    let grid_h = rows * row_h;
    let origin_x = keybed_rect.center().x - grid_w * 0.5;
    let origin_y = keybed_rect.center().y - grid_h * 0.5;

    for key_def in KEYBOARD_LAYOUT {
        let depression = mech
            .key_depression
            .get(&key_def.id)
            .copied()
            .unwrap_or(0.0);
        if draw_keycap(
            ui,
            &painter,
            key_def,
            origin_x,
            origin_y,
            unit_w,
            row_h,
            depression,
        ) {
            action = Some(TypewriterUiAction::ClickKey(key_def.id));
        }
    }

    action
}

fn draw_platen_knob(painter: &egui::Painter, center: Pos2, is_left: bool, platen_angle: f32) {
    let shaft_x = if is_left { center.x + 10.0 } else { center.x - 10.0 };
    painter.line_segment(
        [Pos2::new(shaft_x, center.y), center],
        Stroke::new(5.5, Palette::NICKEL_MID),
    );
    let knob_rect = Rect::from_center_size(center, Vec2::new(16.0, 26.0));
    painter.rect_filled(knob_rect, CornerRadius::same(4), Palette::IRON_BODY);
    painter.rect_stroke(
        knob_rect,
        CornerRadius::same(4),
        Stroke::new(1.0, Palette::NICKEL_DARK),
        StrokeKind::Inside,
    );
    for k in -2..=2 {
        let offset = ((k as f32 * 0.35 + (platen_angle / TAU)).fract() - 0.5) * 18.0;
        let ky = center.y + offset;
        if ky > knob_rect.top() + 3.0 && ky < knob_rect.bottom() - 3.0 {
            painter.line_segment(
                [Pos2::new(knob_rect.left() + 2.0, ky), Pos2::new(knob_rect.right() - 2.0, ky)],
                Stroke::new(1.0, Palette::NICKEL_DARK),
            );
        }
    }
}

fn draw_typebar_basket(
    painter: &egui::Painter,
    well: Rect,
    strike_anvil: Pos2,
    mech: &TypewriterMechanics,
) {
    let pivot_center = Pos2::new(well.center().x, well.bottom() - 4.0);
    let rest_radius = (well.height() * 0.85).min(well.width() * 0.44);

    painter.circle_stroke(
        pivot_center,
        rest_radius * 0.40,
        Stroke::new(1.5, Palette::NICKEL_DARK),
    );

    let mut active_map = [0.0f32; TYPEBAR_COUNT];
    for strike in &mech.active_typebars {
        if strike.index < TYPEBAR_COUNT {
            let lift = if strike.progress < 0.28 {
                strike.progress / 0.28
            } else {
                1.0 - ((strike.progress - 0.28) / 0.72)
            };
            active_map[strike.index] = active_map[strike.index].max(lift.clamp(0.0, 1.0));
        }
    }

    for (i, &lift) in active_map.iter().enumerate() {
        let frac = i as f32 / (TYPEBAR_COUNT - 1) as f32;
        let angle = -PI * 0.88 + frac * (PI * 0.76);
        let pivot = Pos2::new(
            pivot_center.x + angle.cos() * (rest_radius * 0.35),
            pivot_center.y + angle.sin() * (rest_radius * 0.35),
        );
        let rest_tip = Pos2::new(
            pivot_center.x + angle.cos() * rest_radius,
            pivot_center.y + angle.sin() * rest_radius,
        );

        if lift <= 0.01 {
            painter.line_segment(
                [pivot, rest_tip],
                Stroke::new(1.1, Color32::from_rgb(76, 74, 70)),
            );
        } else {
            let tip = Pos2::new(
                rest_tip.x + (strike_anvil.x - rest_tip.x) * lift,
                rest_tip.y + (strike_anvil.y - rest_tip.y) * lift,
            );
            painter.line_segment(
                [pivot, tip],
                Stroke::new(2.2, Palette::NICKEL_LIGHT),
            );
            let slug = Rect::from_center_size(tip, Vec2::new(5.5, 4.5));
            painter.rect_filled(slug, CornerRadius::same(1), Palette::NICKEL_LIGHT);
        }
    }
}

fn draw_ribbon_selector(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    center: Pos2,
    ink: InkColor,
) -> bool {
    let plate = Rect::from_center_size(center, Vec2::new(24.0, 40.0));
    painter.rect_filled(plate, CornerRadius::same(4), Palette::IRON_WELL);
    painter.rect_stroke(
        plate,
        CornerRadius::same(4),
        Stroke::new(1.0, Palette::NICKEL_DARK),
        StrokeKind::Inside,
    );

    let blk_pos = Pos2::new(center.x, plate.top() + 9.0);
    let red_pos = Pos2::new(center.x, plate.bottom() - 9.0);
    painter.circle_filled(blk_pos, 3.8, Color32::from_rgb(38, 38, 42));
    painter.circle_stroke(blk_pos, 3.8, Stroke::new(1.0, Palette::NICKEL_MID));
    painter.circle_filled(red_pos, 3.8, Palette::INK_RED);
    painter.circle_stroke(red_pos, 3.8, Stroke::new(1.0, Palette::NICKEL_MID));

    let lever_pos = match ink {
        InkColor::Black => blk_pos,
        InkColor::Red => red_pos,
    };
    painter.line_segment([center, lever_pos], Stroke::new(2.8, Palette::NICKEL_MID));
    painter.circle_filled(lever_pos, 5.0, Palette::NICKEL_LIGHT);

    ui.interact(plate.expand(4.0), ui.id().with("ribbon_selector"), Sense::click())
        .on_hover_text("Ribbon Ink Selector: Black / Red")
        .clicked()
}

fn draw_margin_bell(painter: &egui::Painter, center: Pos2, flash: f32) {
    if flash > 0.05 {
        painter.circle_stroke(
            center,
            10.0 + (1.0 - flash) * 8.0,
            Stroke::new(
                1.5,
                Color32::from_rgba_unmultiplied(210, 175, 110, (flash * 195.0) as u8),
            ),
        );
        painter.circle_filled(center, 5.5, Palette::BRASS_ACCENT);
    } else {
        painter.circle_filled(center, 4.0, Color32::from_rgb(55, 50, 42));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_keycap(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    def: &KeyDef,
    origin_x: f32,
    origin_y: f32,
    unit_w: f32,
    row_h: f32,
    depression: f32,
) -> bool {
    let cell_w = def.width_units * unit_w;
    let base_center = Pos2::new(
        origin_x + def.col_offset * unit_w + cell_w * 0.5,
        origin_y + (def.row as f32 + 0.5) * row_h,
    );
    let travel_px = depression * 5.0;
    let cap_center = Pos2::new(base_center.x, base_center.y + travel_px);

    let hit_rect = Rect::from_center_size(base_center, Vec2::new(cell_w - 4.0, row_h - 4.0));
    let resp = ui.interact(
        hit_rect,
        ui.id().with(("key", def.row, def.primary, def.col_offset as i32)),
        Sense::click(),
    );

    let hover_lift = if resp.hovered() && depression < 0.05 { -0.8 } else { 0.0 };
    let cap_pos = Pos2::new(cap_center.x, cap_center.y + hover_lift);

    let dish_color = if depression > 0.25 {
        Palette::KEY_DISH_PRESSED
    } else {
        Palette::KEY_DISH
    };

    if def.id == KeyId::Space {
        // Long sleek matte-black rectangular spacebar across the front mahogany keywell.
        let bar_rect = Rect::from_center_size(cap_pos, Vec2::new(cell_w - 6.0, row_h * 0.58));
        for sx in [bar_rect.left() + 42.0, bar_rect.right() - 42.0] {
            painter.line_segment(
                [Pos2::new(sx, bar_rect.bottom() - 2.0), Pos2::new(sx, base_center.y + row_h * 0.42)],
                Stroke::new(3.0, Palette::NICKEL_DARK),
            );
        }
        painter.rect_filled(
            bar_rect.translate(Vec2::new(0.0, (1.0 - depression) * 4.5 + 1.5)),
            CornerRadius::same(5),
            Color32::from_rgba_premultiplied(0, 0, 0, 175),
        );
        painter.rect_filled(bar_rect, CornerRadius::same(5), dish_color);
        painter.rect_stroke(
            bar_rect,
            CornerRadius::same(5),
            Stroke::new(1.4, Color32::from_rgb(56, 54, 58)),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [
                Pos2::new(bar_rect.left() + 8.0, bar_rect.top() + 3.0),
                Pos2::new(bar_rect.right() - 8.0, bar_rect.top() + 3.0),
            ],
            Stroke::new(1.0, Color32::from_rgb(66, 64, 68)),
        );
    } else if def.width_units > 1.15 {
        // Shift / Back / Return / Tab keys in the same floating round/oval silver-ringed style.
        let pill = Rect::from_center_size(cap_pos, Vec2::new(cell_w - 8.0, row_h * 0.72));
        painter.line_segment(
            [
                Pos2::new(cap_pos.x, cap_pos.y + row_h * 0.25),
                Pos2::new(base_center.x, base_center.y + row_h * 0.56),
            ],
            Stroke::new(2.2, Color32::from_rgb(28, 26, 26)),
        );
        painter.rect_filled(
            pill.translate(Vec2::new(0.0, (1.0 - depression) * 4.0 + 1.5)),
            CornerRadius::same(13),
            Color32::from_rgba_premultiplied(0, 0, 0, 175),
        );
        painter.rect_filled(pill, CornerRadius::same(13), dish_color);
        painter.rect_stroke(
            pill,
            CornerRadius::same(13),
            Stroke::new(2.0, Palette::KEY_RING),
            StrokeKind::Inside,
        );
        painter.text(
            pill.center(),
            Align2::CENTER_CENTER,
            def.primary,
            FontId::new(9.0, typewriter_family()),
            Palette::KEY_LEGEND,
        );
    } else {
        let radius = (unit_w.min(row_h) * 0.40).clamp(13.0, 19.5);

        // Visible thin dark steel stem connecting floating round keycap down into mahogany floor.
        painter.line_segment(
            [
                Pos2::new(cap_pos.x, cap_pos.y + radius * 0.65),
                Pos2::new(base_center.x, base_center.y + radius + 7.5),
            ],
            Stroke::new(2.4, Color32::from_rgb(24, 22, 22)),
        );
        painter.line_segment(
            [
                Pos2::new(cap_pos.x + 0.6, cap_pos.y + radius * 0.7),
                Pos2::new(base_center.x + 0.6, base_center.y + radius + 7.5),
            ],
            Stroke::new(0.9, Palette::NICKEL_DARK),
        );

        // Drop shadow on mahogany floor
        painter.circle_filled(
            Pos2::new(cap_pos.x, cap_pos.y + (1.0 - depression) * 4.5 + 2.0),
            radius,
            Color32::from_rgba_premultiplied(0, 0, 0, 175),
        );

        // Silver-nickel outer ring
        painter.circle_filled(cap_pos, radius, Palette::KEY_RING);
        painter.circle_stroke(cap_pos, radius, Stroke::new(1.0, Palette::KEY_RING_SHADOW));

        // Inner dark glass key dish
        painter.circle_filled(cap_pos, radius - 2.4, dish_color);

        // Glass top-left crescent reflection
        let arc_r = radius - 3.8;
        let arc_pts: Vec<Pos2> = (0..=6)
            .map(|step| {
                let a = -PI * 0.85 + (step as f32 / 6.0) * (PI * 0.60);
                Pos2::new(cap_pos.x + a.cos() * arc_r, cap_pos.y + a.sin() * arc_r)
            })
            .collect();
        painter.add(Shape::line(
            arc_pts,
            Stroke::new(1.0, Color32::from_rgba_premultiplied(235, 230, 220, 48)),
        ));

        if let Some(sec) = def.secondary {
            painter.text(
                Pos2::new(cap_pos.x, cap_pos.y - radius * 0.27),
                Align2::CENTER_CENTER,
                sec,
                FontId::new(9.2, typewriter_family()),
                Palette::UI_MUTED,
            );
            painter.text(
                Pos2::new(cap_pos.x, cap_pos.y + radius * 0.25),
                Align2::CENTER_CENTER,
                def.primary,
                FontId::new(11.2, typewriter_family()),
                Palette::KEY_LEGEND,
            );
        } else {
            painter.text(
                cap_pos,
                Align2::CENTER_CENTER,
                def.primary,
                FontId::new(12.2, typewriter_family()),
                Palette::KEY_LEGEND,
            );
        }
    }

    resp.clicked()
}
