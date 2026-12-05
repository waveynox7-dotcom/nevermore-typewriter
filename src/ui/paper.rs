use crate::model::{InkColor, MAX_LINE_COLUMNS, NoteDocument, TypewriterMechanics};
use crate::ui::fonts::{typewriter_family, typewriter_ink_family};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    Vec2,
};

pub const PAPER_WIDTH: f32 = 660.0;
pub const PAPER_PAD_X: f32 = 58.0;
pub const LINE_HEIGHT: f32 = 25.0;
pub const FONT_SIZE: f32 = 15.2;

/// Computes the physical carriage horizontal offset in pixels so typing shifts the paper left
/// and carriage return sweeps it back right, bounded cleanly to the viewport width.
pub fn compute_carriage_shift_px(stage_width: f32, smoothed_col: f32, char_advance: f32) -> f32 {
    let center_col = 34.0;
    let max_shift = ((stage_width - PAPER_WIDTH) * 0.42).clamp(32.0, 175.0);
    let per_col = (max_shift / 38.0).min(char_advance * 0.65);
    ((center_col - smoothed_col) * per_col).clamp(-max_shift, max_shift)
}

/// Renders the clean stone-parchment stationery sheet rising out of the typewriter platen,
/// with the zigzag chrome paper rest and Wednesday's "WA" crest pinned at the top of the page.
/// Returns `(carriage_shift_px, measured_char_advance)`.
pub fn render_paper_stage(
    ui: &mut egui::Ui,
    rect: Rect,
    doc: &mut NoteDocument,
    mech: &TypewriterMechanics,
    scroll_offset_lines: &mut f32,
    auto_follow_cursor: &mut bool,
    blink_phase: f64,
) -> (f32, f32) {
    let painter = ui.painter_at(rect);
    let ink_font = FontId::new(FONT_SIZE, typewriter_ink_family());
    let char_advance = ui
        .fonts(|f| f.glyph_width(&ink_font, 'm'))
        .max(8.5);

    // Dark walnut/oak desk backdrop.
    painter.rect_filled(rect, 0.0, Palette::DESK_BG);
    let slat_step = 44.0;
    let mut x = rect.left();
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, Palette::DESK_GRAIN),
        );
        x += slat_step;
    }

    let carriage_shift = compute_carriage_shift_px(rect.width(), mech.carriage_column_smooth, char_advance);
    let paper_shake = mech.paper_shake_y * 0.7;

    let paper_bottom = rect.bottom() + paper_shake;
    let paper_top = (rect.top() + 30.0).min(paper_bottom - 160.0);
    let paper_center_x = rect.center().x + carriage_shift;
    let paper_rect = Rect::from_min_max(
        Pos2::new(paper_center_x - PAPER_WIDTH * 0.5, paper_top),
        Pos2::new(paper_center_x + PAPER_WIDTH * 0.5, paper_bottom),
    );

    // Chrome zigzag wire paper-support rack rising behind the top of the sheet.
    draw_zigzag_paper_rest(&painter, paper_rect);

    // Dark rear paper-table lip peeking behind the upper paper edge.
    let table_lip = Rect::from_min_max(
        Pos2::new(paper_rect.left() - 22.0, paper_rect.top() + 8.0),
        Pos2::new(paper_rect.right() + 22.0, paper_rect.bottom()),
    );
    painter.rect_filled(table_lip, CornerRadius::same(4), Color32::from_rgb(16, 16, 18));

    // Layered desk drop shadow under paper.
    painter.rect_filled(
        paper_rect.translate(Vec2::new(0.0, 4.0)).expand2(Vec2::new(5.0, 2.0)),
        CornerRadius::same(1),
        Color32::from_rgba_premultiplied(0, 0, 0, 120),
    );
    painter.rect_filled(
        paper_rect.translate(Vec2::new(0.0, 1.0)).expand2(Vec2::new(2.0, 1.0)),
        CornerRadius::same(1),
        Palette::PAPER_SHADOW,
    );

    // Clean, smooth solid stone-parchment sheet (zero dots).
    painter.rect_filled(paper_rect, CornerRadius::same(1), Palette::PAPER_BASE);
    painter.rect_stroke(
        paper_rect,
        CornerRadius::same(1),
        Stroke::new(1.0, Palette::PAPER_EDGE),
        StrokeKind::Inside,
    );

    let paper_painter = ui.painter_at(paper_rect.shrink(1.0));
    let left_margin_x = paper_rect.left() + PAPER_PAD_X;
    let right_margin_x = left_margin_x + (MAX_LINE_COLUMNS as f32) * char_advance;

    // Dedicated header area at the top of the page for Wednesday's "WA" crest.
    let header_bottom_y = paper_rect.top() + 50.0;
    draw_wa_monogram_crest(
        &paper_painter,
        Pos2::new(paper_rect.center().x, paper_rect.top() + 25.0),
    );

    // Subtle margin rules starting neatly below the crest band.
    paper_painter.line_segment(
        [
            Pos2::new(left_margin_x - 14.0, header_bottom_y),
            Pos2::new(left_margin_x - 14.0, paper_rect.bottom()),
        ],
        Stroke::new(1.0, Palette::PAPER_MARGIN_RULE),
    );
    paper_painter.line_segment(
        [
            Pos2::new(right_margin_x, header_bottom_y),
            Pos2::new(right_margin_x, paper_rect.bottom()),
        ],
        Stroke::new(1.0, Palette::PAPER_MARGIN_RULE),
    );

    let lines = collect_visual_lines(doc);
    let (cursor_line, cursor_col) = doc.cursor_line_col();

    let strike_baseline_y = paper_rect.bottom() - 28.0;
    let visible_lines_above = ((strike_baseline_y - (header_bottom_y + 18.0)) / LINE_HEIGHT).max(2.0);

    let paper_resp = ui.interact(paper_rect, ui.id().with("paper_surface"), Sense::click());
    if paper_resp.hovered() {
        let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_delta.abs() > 0.5 {
            *auto_follow_cursor = false;
            *scroll_offset_lines -= scroll_delta / LINE_HEIGHT;
        }
    }

    let max_scroll = (lines.len().saturating_sub(1)) as f32;
    if *auto_follow_cursor {
        let target = cursor_line as f32;
        *scroll_offset_lines += (target - *scroll_offset_lines) * 0.35;
        if (target - *scroll_offset_lines).abs() < 0.03 {
            *scroll_offset_lines = target;
        }
    }
    *scroll_offset_lines = scroll_offset_lines.clamp(0.0, max_scroll);

    // Clip text strictly below the WA header band so scrolled lines never overlap the logo.
    let text_clip = Rect::from_min_max(
        Pos2::new(paper_rect.left() + 2.0, header_bottom_y),
        Pos2::new(paper_rect.right() - 2.0, paper_rect.bottom() - 2.0),
    );
    let text_painter = ui.painter_at(text_clip);

    let first_visible = ((*scroll_offset_lines - visible_lines_above).floor() as isize).max(0) as usize;
    let last_visible = ((*scroll_offset_lines + 2.0).ceil() as usize).min(lines.len().saturating_sub(1));

    let line_num_font = FontId::new(9.5, typewriter_family());
    let mut glyph_buf = [0u8; 4];

    for (line_idx, line_span) in lines
        .iter()
        .enumerate()
        .take(last_visible + 1)
        .skip(first_visible)
    {
        let y = strike_baseline_y - (*scroll_offset_lines - line_idx as f32) * LINE_HEIGHT;
        if y < header_bottom_y + 8.0 || y > paper_rect.bottom() + 6.0 {
            continue;
        }

        if (line_idx + 1) % 5 == 0 || line_idx == 0 {
            text_painter.text(
                Pos2::new(left_margin_x - 20.0, y),
                Align2::RIGHT_BOTTOM,
                format!("{}", line_idx + 1),
                line_num_font.clone(),
                Color32::from_rgba_premultiplied(105, 99, 89, 115),
            );
        }

        let line_slice = &doc.chars[line_span.start..line_span.end];
        for (col_idx, sc) in line_slice.iter().enumerate() {
            if sc.ch == ' ' {
                continue;
            }
            let cx = left_margin_x + (col_idx as f32) * char_advance;
            let base_rgb = match sc.ink {
                InkColor::Black => Palette::INK_BLACK,
                InkColor::Red => Palette::INK_RED,
            };
            let s: &str = sc.ch.encode_utf8(&mut glyph_buf);

            // Subtle ribbon-ink impression halo aligned strictly on the same baseline.
            let halo_color = Color32::from_rgba_unmultiplied(
                base_rgb.r(),
                base_rgb.g(),
                base_rgb.b(),
                44,
            );
            text_painter.text(
                Pos2::new(cx + 0.4, y + 0.25),
                Align2::LEFT_BOTTOM,
                s,
                ink_font.clone(),
                halo_color,
            );

            let color = Color32::from_rgba_unmultiplied(
                base_rgb.r(),
                base_rgb.g(),
                base_rgb.b(),
                sc.ink_alpha,
            );
            text_painter.text(
                Pos2::new(cx, y),
                Align2::LEFT_BOTTOM,
                s,
                ink_font.clone(),
                color,
            );
        }
    }

    // Strike-point cursor on active line.
    let cursor_y = strike_baseline_y - (*scroll_offset_lines - cursor_line as f32) * LINE_HEIGHT;
    if cursor_y >= header_bottom_y + 8.0 && cursor_y <= paper_rect.bottom() + 4.0 {
        let cursor_x = left_margin_x + (cursor_col as f32) * char_advance;
        let blink_on = (blink_phase * 1.8).sin() > -0.25 || mech.paper_shake_y > 0.05;
        if blink_on {
            let caret_color = match mech.ink_color {
                InkColor::Black => Color32::from_rgba_unmultiplied(25, 22, 20, 215),
                InkColor::Red => Color32::from_rgba_unmultiplied(142, 32, 32, 220),
            };
            text_painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(cursor_x, cursor_y - FONT_SIZE - 1.0),
                    Pos2::new(cursor_x + 2.0, cursor_y + 2.0),
                ),
                0.0,
                caret_color,
            );
            text_painter.line_segment(
                [
                    Pos2::new(cursor_x, cursor_y + 3.0),
                    Pos2::new(cursor_x + char_advance - 1.0, cursor_y + 3.0),
                ],
                Stroke::new(1.5, caret_color),
            );
        }
    }

    // Click anywhere on paper to position cursor using exact `char_advance`.
    if paper_resp.clicked()
        && let Some(pos) = paper_resp.interact_pointer_pos()
    {
        let clicked_line_f =
            *scroll_offset_lines - (strike_baseline_y - pos.y) / LINE_HEIGHT + 0.45;
        let target_line =
            (clicked_line_f.round() as isize).clamp(0, lines.len().saturating_sub(1) as isize) as usize;
        let clicked_col_f = ((pos.x - left_margin_x) / char_advance).round();
        let target_col = (clicked_col_f as isize).max(0) as usize;
        doc.set_cursor_line_col(target_line, target_col);
        *auto_follow_cursor = true;
    }

    // Bottom platen shadow cast onto paper throat.
    let platen_throat_shadow = Rect::from_min_max(
        Pos2::new(paper_rect.left(), paper_rect.bottom() - 9.0),
        Pos2::new(paper_rect.right(), paper_rect.bottom()),
    );
    paper_painter.rect_filled(
        platen_throat_shadow,
        0.0,
        Color32::from_rgba_premultiplied(16, 14, 12, 54),
    );

    (carriage_shift, char_advance)
}

/// Draws the chrome zigzag wire paper-support arm rising behind the top edge of the stationery sheet.
fn draw_zigzag_paper_rest(painter: &egui::Painter, paper_rect: Rect) {
    let top_y = paper_rect.top() - 22.0;
    let bot_y = paper_rect.top() + 8.0;
    let left_x = paper_rect.left() + 26.0;
    let right_x = paper_rect.right() - 26.0;
    let span = right_x - left_x;

    let pts = vec![
        Pos2::new(left_x + span * 0.03, bot_y),
        Pos2::new(left_x, top_y),
        Pos2::new(left_x + span * 0.22, bot_y),
        Pos2::new(left_x + span * 0.41, top_y),
        Pos2::new(left_x + span * 0.59, bot_y),
        Pos2::new(left_x + span * 0.78, top_y),
        Pos2::new(left_x + span * 0.97, bot_y),
        Pos2::new(right_x, top_y),
        Pos2::new(right_x - span * 0.03, bot_y),
    ];
    painter.add(Shape::line(pts.clone(), Stroke::new(3.2, Color32::from_rgb(56, 55, 53))));
    painter.add(Shape::line(pts, Stroke::new(1.5, Palette::NICKEL_LIGHT)));
}

/// Draws Wednesday Addams' centered boxed "WA" monogram crest at the top of the stationery page.
fn draw_wa_monogram_crest(painter: &egui::Painter, center: Pos2) {
    let box_rect = Rect::from_center_size(center, Vec2::new(34.0, 27.0));
    let crest_ink = Color32::from_rgba_unmultiplied(64, 48, 32, 220);
    let frame_ink = Color32::from_rgba_unmultiplied(78, 60, 42, 125);

    painter.rect_stroke(
        box_rect,
        CornerRadius::same(1),
        Stroke::new(1.1, frame_ink),
        StrokeKind::Inside,
    );

    // Bold angular 'W' on left half
    let w_pts = vec![
        Pos2::new(box_rect.left() + 5.0, box_rect.top() + 5.0),
        Pos2::new(box_rect.left() + 7.8, box_rect.bottom() - 5.0),
        Pos2::new(box_rect.left() + 10.8, box_rect.center().y + 0.5),
        Pos2::new(box_rect.left() + 13.8, box_rect.bottom() - 5.0),
        Pos2::new(box_rect.left() + 16.6, box_rect.top() + 5.0),
    ];
    painter.add(Shape::line(w_pts, Stroke::new(2.2, crest_ink)));

    // Tall crossbar-less pointed 'A' on right half
    let a_pts = vec![
        Pos2::new(box_rect.right() - 14.2, box_rect.bottom() - 5.0),
        Pos2::new(box_rect.right() - 9.4, box_rect.top() + 4.8),
        Pos2::new(box_rect.right() - 4.6, box_rect.bottom() - 5.0),
    ];
    painter.add(Shape::line(a_pts, Stroke::new(2.2, crest_ink)));
}

struct LineSpan {
    start: usize,
    end: usize,
}

fn collect_visual_lines(doc: &NoteDocument) -> Vec<LineSpan> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (idx, sc) in doc.chars.iter().enumerate() {
        if sc.ch == '\n' {
            lines.push(LineSpan { start, end: idx });
            start = idx + 1;
        }
    }
    lines.push(LineSpan {
        start,
        end: doc.chars.len(),
    });
    lines
}
