use crate::storage::{NotebookStore, format_short_timestamp};
use crate::ui::fonts::{editorial_family, typewriter_family};
use crate::ui::theme::Palette;
use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Stroke, Vec2};

pub enum SidebarAction {
    SelectNote(usize),
    NewNote,
    DuplicateNote(usize),
    DeleteNote(usize),
    TogglePin(usize),
    ToggleSort,
    CommitRename(usize, String),
    ExportTxt,
    ExportMd,
    OpenExportFolder,
    CopyActive,
}

#[derive(Default)]
pub struct BinderUiState {
    pub search_query: String,
    pub renaming_id: Option<String>,
    pub rename_draft: String,
    pub confirm_delete_id: Option<String>,
}

/// Renders the manuscript binder with create, duplicate, rename, pin, sort, safe delete, and export controls.
pub fn render_manuscript_sidebar(
    ui: &mut egui::Ui,
    store: &NotebookStore,
    state: &mut BinderUiState,
    status_toast: Option<&str>,
) -> Option<SidebarAction> {
    let mut action = None;

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("MANUSCRIPTS ({})", store.notes.len()))
                .font(FontId::new(12.5, editorial_family()))
                .color(Palette::UI_TEXT)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let new_btn = egui::Button::new(
                RichText::new("+ New")
                    .font(FontId::new(11.0, typewriter_family()))
                    .color(Palette::UI_TEXT),
            )
            .fill(Palette::SIDEBAR_ACTIVE)
            .stroke(Stroke::new(1.0, Palette::BRASS_ACCENT))
            .corner_radius(CornerRadius::same(4));
            if ui.add(new_btn).on_hover_text("New blank sheet (Ctrl+N)").clicked() {
                state.confirm_delete_id = None;
                state.renaming_id = None;
                action = Some(SidebarAction::NewNote);
            }
        });
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let search_w = (ui.available_width() - 88.0).max(90.0);
        ui.add(
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Search notes...")
                .font(FontId::new(11.0, typewriter_family()))
                .desired_width(search_w),
        );
        let sort_btn = egui::Button::new(
            RichText::new(store.sort_mode.label())
                .font(FontId::new(10.0, typewriter_family()))
                .color(Palette::UI_MUTED),
        )
        .fill(Palette::SIDEBAR_ACTIVE)
        .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
        .corner_radius(CornerRadius::same(4));
        if ui.add(sort_btn).clicked() {
            action = Some(SidebarAction::ToggleSort);
        }
    });

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);

    let filter_lc = state.search_query.trim().to_ascii_lowercase();
    let note_count = store.notes.len();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_height((ui.available_height() - 122.0).max(120.0))
        .show(ui, |ui| {
            for idx in 0..note_count {
                let is_active = idx == store.active_index;
                let note = &store.notes[idx];
                if !filter_lc.is_empty()
                    && !note.title.to_ascii_lowercase().contains(&filter_lc)
                    && !note.plain_text().to_ascii_lowercase().contains(&filter_lc)
                {
                    continue;
                }

                let preview: String = note
                    .plain_text()
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("Blank sheet")
                    .chars()
                    .take(36)
                    .collect();
                let words = note.word_count();
                let lines = note.line_count();
                let time_label = format_short_timestamp(&note.updated_at);

                let bg = if is_active {
                    Palette::SIDEBAR_ACTIVE
                } else {
                    Color32::TRANSPARENT
                };
                let border = if is_active {
                    Stroke::new(1.0, Palette::BRASS_ACCENT)
                } else {
                    Stroke::new(1.0, Color32::from_rgb(32, 31, 35))
                };

                let frame = egui::Frame::new()
                    .fill(bg)
                    .stroke(border)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(8, 7));

                let note_id = note.id.clone();
                let is_renaming = state.renaming_id.as_deref() == Some(note_id.as_str());
                let is_confirming_del = state.confirm_delete_id.as_deref() == Some(note_id.as_str());

                ui.push_id(&note_id, |ui| {
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        // Selectable top region (title + preview) kept separate from bottom action buttons
                        // so card selection never intercepts Del / Yes / No / Dup / Rename / Pin clicks.
                        let header_resp = ui
                            .vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if is_renaming {
                                        let edit = ui.add(
                                            egui::TextEdit::singleline(&mut state.rename_draft)
                                                .font(FontId::new(12.5, editorial_family()))
                                                .desired_width(ui.available_width() - 48.0),
                                        );
                                        edit.request_focus();
                                        let save_clicked = ui.small_button("Save").clicked();
                                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                            state.renaming_id = None;
                                        } else if edit.lost_focus()
                                            || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                            || save_clicked
                                        {
                                            let next = state.rename_draft.clone();
                                            state.renaming_id = None;
                                            action = Some(SidebarAction::CommitRename(idx, next));
                                        }
                                    } else {
                                        let prefix = if note.pinned { "§ " } else { "" };
                                        ui.label(
                                            RichText::new(format!("{prefix}{}", note.title))
                                                .font(FontId::new(12.5, editorial_family()))
                                                .color(if is_active {
                                                    Palette::UI_TEXT
                                                } else {
                                                    Color32::from_rgb(186, 180, 170)
                                                }),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(time_label)
                                                        .font(FontId::new(9.5, typewriter_family()))
                                                        .color(Palette::UI_DIM),
                                                );
                                            },
                                        );
                                    }
                                });

                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(preview)
                                        .font(FontId::new(10.5, typewriter_family()))
                                        .color(Palette::UI_MUTED),
                                );
                            })
                            .response;

                        if !is_renaming
                            && ui
                                .interact(
                                    header_resp.rect,
                                    ui.id().with("select_area"),
                                    egui::Sense::click(),
                                )
                                .clicked()
                        {
                            state.confirm_delete_id = None;
                            action = Some(SidebarAction::SelectNote(idx));
                        }

                        ui.add_space(5.0);
                        if is_confirming_del {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(if note_count <= 1 {
                                        "Reset sheet?"
                                    } else {
                                        "Delete sheet?"
                                    })
                                    .font(FontId::new(10.5, typewriter_family()))
                                    .color(Color32::from_rgb(218, 95, 95)),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button(
                                                RichText::new("No")
                                                    .font(FontId::new(10.5, typewriter_family()))
                                                    .color(Palette::UI_TEXT),
                                            )
                                            .clicked()
                                        {
                                            state.confirm_delete_id = None;
                                        }
                                        if ui
                                            .small_button(
                                                RichText::new("Yes")
                                                    .font(FontId::new(10.5, typewriter_family()))
                                                    .color(Color32::from_rgb(235, 102, 102)),
                                            )
                                            .clicked()
                                        {
                                            state.confirm_delete_id = None;
                                            action = Some(SidebarAction::DeleteNote(idx));
                                        }
                                    },
                                );
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{words}w · {lines}L"))
                                        .font(FontId::new(10.0, typewriter_family()))
                                        .color(Palette::UI_DIM),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if card_action_btn(ui, "Del", Color32::from_rgb(198, 96, 96))
                                            .on_hover_text("Delete or reset sheet")
                                            .clicked()
                                        {
                                            state.confirm_delete_id = Some(note_id.clone());
                                            state.renaming_id = None;
                                        }
                                        if card_action_btn(ui, "Dup", Palette::UI_MUTED)
                                            .on_hover_text("Duplicate sheet")
                                            .clicked()
                                        {
                                            action = Some(SidebarAction::DuplicateNote(idx));
                                        }
                                        if card_action_btn(ui, "Rename", Palette::UI_MUTED)
                                            .on_hover_text("Rename sheet")
                                            .clicked()
                                        {
                                            state.renaming_id = Some(note_id.clone());
                                            state.rename_draft = note.title.clone();
                                            state.confirm_delete_id = None;
                                        }
                                        let pin_label = if note.pinned { "Unpin" } else { "Pin" };
                                        if card_action_btn(ui, pin_label, Palette::UI_DIM)
                                            .on_hover_text("Pin sheet to top")
                                            .clicked()
                                        {
                                            action = Some(SidebarAction::TogglePin(idx));
                                        }
                                    },
                                );
                            });
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });

    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        ui.add_space(4.0);
        if let Some(msg) = status_toast {
            ui.label(
                RichText::new(msg)
                    .font(FontId::new(10.0, typewriter_family()))
                    .color(Palette::BRASS_ACCENT),
            );
            ui.add_space(2.0);
        }

        ui.horizontal(|ui| {
            let half_w = (ui.available_width() - 6.0) * 0.5;
            if footer_btn(ui, "Copy Sheet", half_w).clicked() {
                action = Some(SidebarAction::CopyActive);
            }
            if footer_btn(ui, "Open Folder", half_w).clicked() {
                action = Some(SidebarAction::OpenExportFolder);
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let half_w = (ui.available_width() - 6.0) * 0.5;
            if footer_btn(ui, "Export .txt", half_w).clicked() {
                action = Some(SidebarAction::ExportTxt);
            }
            if footer_btn(ui, "Export .md", half_w).clicked() {
                action = Some(SidebarAction::ExportMd);
            }
        });
        ui.add_space(4.0);
        ui.separator();
    });

    action
}

fn card_action_btn(ui: &mut egui::Ui, label: &str, color: Color32) -> egui::Response {
    ui.small_button(
        RichText::new(label)
            .font(FontId::new(9.5, typewriter_family()))
            .color(color),
    )
}

fn footer_btn(ui: &mut egui::Ui, label: &str, width: f32) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::new(10.5, typewriter_family()))
            .color(Palette::UI_TEXT),
    )
    .min_size(Vec2::new(width, 26.0))
    .fill(Palette::SIDEBAR_ACTIVE)
    .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
    .corner_radius(CornerRadius::same(4));
    ui.add(btn)
}
