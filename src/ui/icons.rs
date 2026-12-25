use crate::ui::theme::Palette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarIcon {
    Binder,
    Ribbon { red: bool },
    Save { dirty: bool },
    AutoSave,
    AutoReturn,
    Sound { enabled: bool },
    Chassis,
    Update { available: bool, checking: bool },
}

/// Renders a crisp 28x26 vector icon button matching the dark obsidian & brass editorial toolbar.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: ToolbarIcon,
    active: bool,
    tooltip: &str,
) -> Response {
    let size = Vec2::new(28.0, 25.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();

    let bg = if active {
        Palette::SIDEBAR_ACTIVE
    } else if hovered {
        Color32::from_rgb(27, 27, 31)
    } else {
        Color32::TRANSPARENT
    };

    let border_col = if matches!(
        icon,
        ToolbarIcon::Save { dirty: true } | ToolbarIcon::Update { available: true, .. }
    ) {
        Palette::BRASS_ACCENT
    } else if active || hovered {
        Palette::SIDEBAR_BORDER
    } else {
        Color32::from_rgb(32, 31, 35)
    };

    let fg = match icon {
        ToolbarIcon::Ribbon { red: true } => Color32::from_rgb(212, 86, 86),
        ToolbarIcon::Save { dirty: true } | ToolbarIcon::Update { available: true, .. } => {
            Palette::BRASS_ACCENT
        }
        _ if active => Palette::UI_TEXT,
        _ if hovered => Color32::from_rgb(185, 180, 170),
        _ => Palette::UI_MUTED,
    };

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(4), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, border_col),
        StrokeKind::Inside,
    );

    let c = rect.center();
    let stroke = Stroke::new(1.4, fg);

    match icon {
        ToolbarIcon::Binder => draw_binder_icon(&painter, c, stroke, fg, active),
        ToolbarIcon::Ribbon { red } => draw_ribbon_icon(&painter, c, stroke, fg, red),
        ToolbarIcon::Save { dirty } => draw_save_icon(&painter, c, stroke, fg, dirty),
        ToolbarIcon::AutoSave => draw_autosave_icon(&painter, c, stroke, fg, active),
        ToolbarIcon::AutoReturn => draw_return_icon(&painter, c, stroke, fg),
        ToolbarIcon::Sound { enabled } => draw_sound_icon(&painter, c, stroke, fg, enabled),
        ToolbarIcon::Chassis => draw_chassis_icon(&painter, c, stroke, fg),
        ToolbarIcon::Update {
            available,
            checking,
        } => draw_update_icon(&painter, c, stroke, fg, available, checking),
    }

    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

fn draw_binder_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    active: bool,
) {
    let box_rect = Rect::from_center_size(c, Vec2::new(15.0, 13.0));
    painter.rect_stroke(box_rect, CornerRadius::same(2), stroke, StrokeKind::Inside);
    let split_x = box_rect.left() + 5.2;
    painter.line_segment(
        [Pos2::new(split_x, box_rect.top()), Pos2::new(split_x, box_rect.bottom())],
        stroke,
    );
    if active {
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(box_rect.left() + 1.5, box_rect.top() + 1.5),
                Pos2::new(split_x - 1.0, box_rect.bottom() - 1.5),
            ),
            CornerRadius::same(1),
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 145),
        );
    }
}

fn draw_ribbon_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    red: bool,
) {
    // Classic twin-spool ribbon silhouette
    let left = Pos2::new(c.x - 4.2, c.y);
    let right = Pos2::new(c.x + 4.2, c.y);
    painter.circle_stroke(left, 3.2, stroke);
    painter.circle_stroke(right, 3.2, stroke);
    painter.line_segment(
        [Pos2::new(left.x, c.y - 3.2), Pos2::new(right.x, c.y - 3.2)],
        stroke,
    );
    let dot_col = if red {
        Color32::from_rgb(212, 86, 86)
    } else {
        fg
    };
    painter.circle_filled(left, 1.3, dot_col);
    painter.circle_filled(right, 1.3, dot_col);
}

fn draw_save_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    dirty: bool,
) {
    // Minimalist diskette outline
    let r = Rect::from_center_size(c, Vec2::new(13.5, 13.5));
    let pts = vec![
        r.left_top(),
        Pos2::new(r.right() - 3.2, r.top()),
        Pos2::new(r.right(), r.top() + 3.2),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    painter.add(Shape::line(pts, stroke));
    // Top shutter slot
    painter.rect_stroke(
        Rect::from_min_max(
            Pos2::new(r.left() + 3.0, r.top()),
            Pos2::new(r.right() - 4.2, r.top() + 4.4),
        ),
        0.0,
        Stroke::new(1.1, fg),
        StrokeKind::Inside,
    );
    // Bottom label area
    painter.rect_stroke(
        Rect::from_min_max(
            Pos2::new(r.left() + 2.8, r.bottom() - 5.2),
            Pos2::new(r.right() - 2.8, r.bottom()),
        ),
        0.0,
        Stroke::new(1.1, fg),
        StrokeKind::Inside,
    );
    if dirty {
        painter.circle_filled(Pos2::new(r.right() + 1.5, r.top() - 1.0), 2.2, Palette::BRASS_ACCENT);
    }
}

fn draw_autosave_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    active: bool,
) {
    // Circular sync arc + center dot/slash
    let radius = 6.2;
    let arc_pts: Vec<Pos2> = (0..=10)
        .map(|i| {
            let a = -PI * 0.75 + (i as f32 / 10.0) * (PI * 1.45);
            Pos2::new(c.x + a.cos() * radius, c.y + a.sin() * radius)
        })
        .collect();
    painter.add(Shape::line(arc_pts, stroke));
    // Small arrow tip at top-right of arc
    let tip = Pos2::new(c.x + (-PI * 0.75 + PI * 1.45).cos() * radius, c.y + (-PI * 0.75 + PI * 1.45).sin() * radius);
    painter.circle_filled(tip, 1.5, fg);

    if active {
        // Small check mark inside ring
        painter.add(Shape::line(
            vec![
                Pos2::new(c.x - 2.4, c.y + 0.2),
                Pos2::new(c.x - 0.5, c.y + 2.1),
                Pos2::new(c.x + 2.6, c.y - 1.8),
            ],
            Stroke::new(1.3, Palette::BRASS_ACCENT),
        ));
    } else {
        painter.line_segment(
            [Pos2::new(c.x - 5.5, c.y + 5.5), Pos2::new(c.x + 5.5, c.y - 5.5)],
            Stroke::new(1.2, Palette::UI_DIM),
        );
    }
}

fn draw_return_icon(painter: &egui::Painter, c: Pos2, stroke: Stroke, _fg: Color32) {
    // Bent carriage return arrow: down on right, left across bottom, arrowhead left
    let pts = vec![
        Pos2::new(c.x + 5.0, c.y - 4.2),
        Pos2::new(c.x + 5.0, c.y + 1.8),
        Pos2::new(c.x - 4.8, c.y + 1.8),
    ];
    painter.add(Shape::line(pts, stroke));
    painter.line_segment(
        [Pos2::new(c.x - 4.8, c.y + 1.8), Pos2::new(c.x - 1.8, c.y - 1.2)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x - 4.8, c.y + 1.8), Pos2::new(c.x - 1.8, c.y + 4.8)],
        stroke,
    );
}

fn draw_sound_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    enabled: bool,
) {
    // Speaker cone on left
    let speaker = vec![
        Pos2::new(c.x - 6.2, c.y - 2.2),
        Pos2::new(c.x - 3.6, c.y - 2.2),
        Pos2::new(c.x - 0.5, c.y - 5.0),
        Pos2::new(c.x - 0.5, c.y + 5.0),
        Pos2::new(c.x - 3.6, c.y + 2.2),
        Pos2::new(c.x - 6.2, c.y + 2.2),
        Pos2::new(c.x - 6.2, c.y - 2.2),
    ];
    painter.add(Shape::line(speaker, stroke));

    if enabled {
        for r in [3.2_f32, 5.8_f32] {
            let arc: Vec<Pos2> = (-3..=3)
                .map(|step| {
                    let a = (step as f32 / 3.0) * 0.65;
                    Pos2::new(c.x + 0.5 + a.cos() * r, c.y + a.sin() * r)
                })
                .collect();
            painter.add(Shape::line(arc, Stroke::new(1.3, fg)));
        }
    } else {
        painter.line_segment(
            [Pos2::new(c.x + 1.6, c.y - 2.8), Pos2::new(c.x + 6.4, c.y + 2.8)],
            Stroke::new(1.4, Color32::from_rgb(205, 86, 86)),
        );
        painter.line_segment(
            [Pos2::new(c.x + 6.4, c.y - 2.8), Pos2::new(c.x + 1.6, c.y + 2.8)],
            Stroke::new(1.4, Color32::from_rgb(205, 86, 86)),
        );
    }
}

fn draw_chassis_icon(painter: &egui::Painter, c: Pos2, stroke: Stroke, fg: Color32) {
    // Minimalist typewriter icon: small paper sticking out top + machine base + key dots
    let paper = Rect::from_min_max(
        Pos2::new(c.x - 4.2, c.y - 6.2),
        Pos2::new(c.x + 4.2, c.y - 1.2),
    );
    painter.rect_stroke(paper, 0.0, Stroke::new(1.2, fg), StrokeKind::Inside);
    let body = Rect::from_min_max(
        Pos2::new(c.x - 6.8, c.y - 1.2),
        Pos2::new(c.x + 6.8, c.y + 5.8),
    );
    painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
    for kx in [-3.4_f32, 0.0, 3.4] {
        painter.circle_filled(Pos2::new(c.x + kx, c.y + 2.5), 1.0, fg);
    }
}

fn draw_update_icon(
    painter: &egui::Painter,
    c: Pos2,
    stroke: Stroke,
    fg: Color32,
    available: bool,
    checking: bool,
) {
    // Downward arrow into open tray
    painter.line_segment(
        [Pos2::new(c.x, c.y - 5.5), Pos2::new(c.x, c.y + 1.5)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x - 3.0, c.y - 1.5), Pos2::new(c.x, c.y + 1.8)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x + 3.0, c.y - 1.5), Pos2::new(c.x, c.y + 1.8)],
        stroke,
    );
    let tray = vec![
        Pos2::new(c.x - 5.8, c.y + 2.2),
        Pos2::new(c.x - 5.8, c.y + 5.2),
        Pos2::new(c.x + 5.8, c.y + 5.2),
        Pos2::new(c.x + 5.8, c.y + 2.2),
    ];
    painter.add(Shape::line(tray, stroke));

    if available {
        painter.circle_filled(Pos2::new(c.x + 6.5, c.y - 5.5), 2.3, Palette::BRASS_ACCENT);
    } else if checking {
        painter.circle_filled(Pos2::new(c.x + 6.5, c.y - 5.5), 2.0, fg);
    }
}
