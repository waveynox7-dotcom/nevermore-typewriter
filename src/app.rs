use crate::audio::MechanicalAudio;
use crate::model::{
    InkColor, KEYBOARD_LAYOUT, KeyId, MechanicalSoundEvent, TypewriterMechanics,
};
use crate::storage::NotebookStore;
use crate::ui::fonts::{configure_fonts, editorial_family, typewriter_family};
use crate::ui::icons::{ToolbarIcon, icon_button};
use crate::ui::paper::render_paper_stage;
use crate::ui::sidebar::{BinderUiState, SidebarAction, render_manuscript_sidebar};
use crate::ui::theme::Palette;
use crate::ui::typewriter::{TypewriterUiAction, render_typewriter_machine};
use crate::updater::{self, UpdateStatus, UpdaterHandle};
use eframe::egui::{
    self, Color32, CornerRadius, Event, FontId, Key, RichText, Stroke,
};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub struct TypewriterApp {
    store: NotebookStore,
    mech: TypewriterMechanics,
    audio: MechanicalAudio,
    show_sidebar: bool,
    show_machine: bool,
    auto_wrap: bool,
    auto_save: bool,
    virtual_shift: bool,
    binder_ui: BinderUiState,
    scroll_offset_lines: f32,
    auto_follow_cursor: bool,
    dirty: bool,
    show_close_prompt: bool,
    allow_close: bool,
    discard_on_exit: bool,
    last_edit: Instant,
    last_frame: Instant,
    start_time: Instant,
    recent_keystrokes: VecDeque<Instant>,
    status_toast: Option<(String, Instant)>,
    updater: UpdaterHandle,
    show_update_modal: bool,
    update_checked_on_boot: bool,
    update_apply_error: Option<String>,
}

impl TypewriterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        apply_visuals(&cc.egui_ctx);

        let store = NotebookStore::load_or_init();
        let initial_line = store.active().cursor_line_col().0 as f32;
        let initial_col = store.active().cursor_line_col().1 as f32;
        let mech = TypewriterMechanics {
            carriage_column_smooth: initial_col,
            ..Default::default()
        };

        let now = Instant::now();
        Self {
            store,
            mech,
            audio: MechanicalAudio::new(),
            show_sidebar: true,
            show_machine: true,
            auto_wrap: true,
            auto_save: false,
            virtual_shift: false,
            binder_ui: BinderUiState::default(),
            scroll_offset_lines: initial_line,
            auto_follow_cursor: true,
            dirty: false,
            show_close_prompt: false,
            allow_close: false,
            discard_on_exit: false,
            last_edit: now,
            last_frame: now,
            start_time: now,
            recent_keystrokes: VecDeque::with_capacity(128),
            status_toast: None,
            updater: UpdaterHandle::new(),
            show_update_modal: false,
            update_checked_on_boot: false,
            update_apply_error: None,
        }
    }

    fn emit_sounds(&mut self, events: &[MechanicalSoundEvent]) {
        for &ev in events {
            self.audio.play(ev);
        }
    }

    fn record_keystroke_wpm(&mut self) {
        let now = Instant::now();
        self.recent_keystrokes.push_back(now);
        while let Some(&front) = self.recent_keystrokes.front() {
            if now.duration_since(front) > Duration::from_secs(12) {
                self.recent_keystrokes.pop_front();
            } else {
                break;
            }
        }
    }

    fn current_wpm(&self) -> u32 {
        if self.recent_keystrokes.len() < 3 {
            return 0;
        }
        let now = Instant::now();
        let oldest = *self.recent_keystrokes.front().unwrap();
        let span_secs = now.duration_since(oldest).as_secs_f32().max(2.0);
        let chars_per_min = (self.recent_keystrokes.len() as f32 / span_secs) * 60.0;
        (chars_per_min / 5.0).round() as u32
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_edit = Instant::now();
        self.auto_follow_cursor = true;
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    fn request_app_close(&mut self, ctx: &egui::Context) {
        if self.dirty && !self.allow_close {
            self.show_close_prompt = true;
        } else {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn handle_keyboard_input(&mut self, ctx: &egui::Context) {
        if self.show_close_prompt || self.show_update_modal || ctx.wants_keyboard_input() {
            return;
        }

        let events = ctx.input(|i| i.events.clone());
        let modifiers = ctx.input(|i| i.modifiers);

        // Reflect physical Shift hold on the keybed.
        if modifiers.shift || self.virtual_shift {
            self.mech
                .key_depression
                .entry(KeyId::LeftShift)
                .and_modify(|v| *v = (*v).max(0.65))
                .or_insert(0.65);
        }

        for event in events {
            match event {
                Event::Text(text) => {
                    if modifiers.ctrl || modifiers.command || modifiers.alt {
                        continue;
                    }
                    let mut typed_any = false;
                    for ch in text.chars() {
                        if ch.is_control() {
                            continue;
                        }
                        let wrap = self.auto_wrap;
                        let sounds = self.store.active_mut().type_char(ch, &mut self.mech, wrap);
                        self.emit_sounds(&sounds);
                        self.record_keystroke_wpm();
                        typed_any = true;
                    }
                    if typed_any {
                        self.mark_dirty();
                    }
                }
                Event::Paste(text) => {
                    let ink = self.mech.ink_color;
                    self.store.active_mut().insert_text(&text, ink);
                    self.audio.play(MechanicalSoundEvent::CarriageReturn);
                    self.mark_dirty();
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers: key_mod,
                    ..
                } => {
                    if key_mod.ctrl || key_mod.command {
                        match key {
                            Key::Z => {
                                if key_mod.shift {
                                    if self.store.active_mut().redo() {
                                        self.mark_dirty();
                                    }
                                } else if self.store.active_mut().undo() {
                                    self.mark_dirty();
                                }
                            }
                            Key::Y if self.store.active_mut().redo() => {
                                self.mark_dirty();
                            }
                            Key::C => {
                                let content = self.store.active().plain_text();
                                ctx.copy_text(content);
                                self.set_toast("Copied manuscript to clipboard");
                            }
                            Key::S if self.store.save().is_ok() => {
                                self.dirty = false;
                                self.set_toast("Saved");
                            }
                            Key::N => {
                                let idx = self.store.notes.len() + 1;
                                self.store.create_note(format!("Untitled Sheet {idx}"), "");
                                self.scroll_offset_lines = 0.0;
                                self.mech.carriage_column_smooth = 0.0;
                                self.auto_follow_cursor = true;
                            }
                            Key::B => {
                                self.show_sidebar = !self.show_sidebar;
                            }
                            Key::R => {
                                self.mech.ink_color = self.mech.ink_color.toggle();
                                self.audio.play(MechanicalSoundEvent::BackspaceClick);
                            }
                            _ => {}
                        }
                        continue;
                    }

                    match key {
                        Key::Enter => {
                            let sounds = self
                                .store
                                .active_mut()
                                .type_char('\n', &mut self.mech, false);
                            self.emit_sounds(&sounds);
                            self.mark_dirty();
                        }
                        Key::Backspace => {
                            if let Some(ev) = self.store.active_mut().backspace(&mut self.mech) {
                                self.audio.play(ev);
                                self.mark_dirty();
                            } else {
                                self.mech.trigger_backspace();
                                self.audio.play(MechanicalSoundEvent::BackspaceClick);
                            }
                        }
                        Key::Delete => {
                            if let Some(ev) =
                                self.store.active_mut().delete_forward(&mut self.mech)
                            {
                                self.audio.play(ev);
                                self.mark_dirty();
                            }
                        }
                        Key::Tab => {
                            self.mech.key_depression.insert(KeyId::Tab, 1.0);
                            for _ in 0..4 {
                                let sounds = self
                                    .store
                                    .active_mut()
                                    .type_char(' ', &mut self.mech, false);
                                if let Some(first) = sounds.first() {
                                    self.audio.play(*first);
                                }
                            }
                            self.mark_dirty();
                        }
                        Key::ArrowLeft => {
                            self.store.active_mut().move_left();
                            self.auto_follow_cursor = true;
                        }
                        Key::ArrowRight => {
                            self.store.active_mut().move_right();
                            self.auto_follow_cursor = true;
                        }
                        Key::ArrowUp => {
                            self.store.active_mut().move_up();
                            self.auto_follow_cursor = true;
                        }
                        Key::ArrowDown => {
                            self.store.active_mut().move_down();
                            self.auto_follow_cursor = true;
                        }
                        Key::Home => {
                            self.store.active_mut().move_line_home();
                            self.auto_follow_cursor = true;
                        }
                        Key::End => {
                            self.store.active_mut().move_line_end();
                            self.auto_follow_cursor = true;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn handle_machine_action(&mut self, action: TypewriterUiAction) {
        match action {
            TypewriterUiAction::ToggleInkColor => {
                self.mech.ink_color = self.mech.ink_color.toggle();
                self.audio.play(MechanicalSoundEvent::BackspaceClick);
            }
            TypewriterUiAction::CarriageReturnLever => {
                let sounds = self
                    .store
                    .active_mut()
                    .type_char('\n', &mut self.mech, false);
                self.emit_sounds(&sounds);
                self.mark_dirty();
            }
            TypewriterUiAction::ClickKey(key_id) => match key_id {
                KeyId::LeftShift | KeyId::RightShift => {
                    self.virtual_shift = !self.virtual_shift;
                    self.audio.play(MechanicalSoundEvent::BackspaceClick);
                }
                KeyId::Space => {
                    let sounds = self
                        .store
                        .active_mut()
                        .type_char(' ', &mut self.mech, self.auto_wrap);
                    self.emit_sounds(&sounds);
                    self.record_keystroke_wpm();
                    self.mark_dirty();
                }
                KeyId::Enter => {
                    let sounds = self
                        .store
                        .active_mut()
                        .type_char('\n', &mut self.mech, false);
                    self.emit_sounds(&sounds);
                    self.mark_dirty();
                }
                KeyId::Backspace => {
                    if let Some(ev) = self.store.active_mut().backspace(&mut self.mech) {
                        self.audio.play(ev);
                        self.mark_dirty();
                    }
                }
                KeyId::Tab => {
                    self.mech.key_depression.insert(KeyId::Tab, 1.0);
                    for _ in 0..4 {
                        let _ = self
                            .store
                            .active_mut()
                            .type_char(' ', &mut self.mech, false);
                    }
                    self.audio.play(MechanicalSoundEvent::SpaceThud);
                    self.mark_dirty();
                }
                KeyId::Char(base) => {
                    let mut ch = base;
                    if let Some(def) = KEYBOARD_LAYOUT.iter().find(|d| d.id == key_id)
                        && let Some((normal, shifted)) = def.output
                    {
                        ch = if self.virtual_shift { shifted } else { normal };
                    }
                    let sounds = self
                        .store
                        .active_mut()
                        .type_char(ch, &mut self.mech, self.auto_wrap);
                    self.emit_sounds(&sounds);
                    self.record_keystroke_wpm();
                    self.virtual_shift = false;
                    self.mark_dirty();
                }
            },
        }
    }
}

impl eframe::App for TypewriterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        if !self.update_checked_on_boot {
            self.update_checked_on_boot = true;
            self.updater.check_for_updates(ctx.clone(), true);
        }

        // Expire toast after 2.6 seconds.
        if let Some((_, ts)) = &self.status_toast
            && now.duration_since(*ts) > Duration::from_millis(2600)
        {
            self.status_toast = None;
        }

        // Ctrl+W closes the app cleanly (prompting if unsaved edits exist).
        if ctx.input(|i| (i.modifiers.ctrl || i.modifiers.command) && i.key_pressed(Key::W)) {
            self.request_app_close(ctx);
        }

        // Intercept window close if there are unsaved changes.
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_close_prompt = true;
        }

        // Debounced auto-save only when enabled.
        if self.auto_save
            && self.dirty
            && now.duration_since(self.last_edit) > Duration::from_millis(650)
            && self.store.save().is_ok()
        {
            self.dirty = false;
        }

        self.handle_keyboard_input(ctx);

        let (cursor_line, cursor_col) = self.store.active().cursor_line_col();
        self.mech.step(dt, cursor_col as f32);

        // Top editorial toolbar.
        egui::TopBottomPanel::top("editorial_bar")
            .exact_height(36.0)
            .frame(
                egui::Frame::new()
                    .fill(Palette::TOPBAR_BG)
                    .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let binder_tip = if self.show_sidebar {
                        "Hide Binder (Ctrl+B)"
                    } else {
                        "Show Binder (Ctrl+B)"
                    };
                    if icon_button(ui, ToolbarIcon::Binder, self.show_sidebar, binder_tip).clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }

                    ui.separator();
                    ui.label(
                        RichText::new(&self.store.active().title)
                            .font(FontId::new(13.5, editorial_family()))
                            .color(Palette::UI_TEXT),
                    );
                    if self.dirty {
                        ui.label(
                            RichText::new("• Unsaved")
                                .font(FontId::new(10.5, typewriter_family()))
                                .color(Palette::BRASS_ACCENT),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        let upd_status = self.updater.status();
                        let upd_available = matches!(
                            upd_status,
                            UpdateStatus::Available(_) | UpdateStatus::ReadyToRestart(_)
                        );
                        let upd_checking =
                            matches!(upd_status, UpdateStatus::Checking | UpdateStatus::Downloading);
                        let upd_tip = match &upd_status {
                            UpdateStatus::Available(info) => {
                                format!("Update available: {} (click to install)", info.version)
                            }
                            UpdateStatus::ReadyToRestart(_) => {
                                "Update downloaded — click to restart".into()
                            }
                            UpdateStatus::Checking => "Checking GitHub for updates...".into(),
                            UpdateStatus::Downloading => "Downloading update...".into(),
                            _ => format!(
                                "Check for updates (v{})",
                                updater::current_version()
                            ),
                        };
                        if icon_button(
                            ui,
                            ToolbarIcon::Update {
                                available: upd_available,
                                checking: upd_checking,
                            },
                            upd_available || self.show_update_modal,
                            &upd_tip,
                        )
                        .clicked()
                        {
                            self.update_apply_error = None;
                            match upd_status {
                                UpdateStatus::Available(_)
                                | UpdateStatus::Downloading
                                | UpdateStatus::ReadyToRestart(_)
                                | UpdateStatus::Error(_) => {
                                    self.show_update_modal = true;
                                }
                                _ => {
                                    self.updater.check_for_updates(ctx.clone(), false);
                                    self.show_update_modal = true;
                                }
                            }
                        }

                        let chassis_tip = if self.show_machine {
                            "Hide Typewriter Chassis"
                        } else {
                            "Show Typewriter Chassis"
                        };
                        if icon_button(ui, ToolbarIcon::Chassis, self.show_machine, chassis_tip)
                            .clicked()
                        {
                            self.show_machine = !self.show_machine;
                        }

                        let sound_tip = if self.audio.enabled {
                            "Sound: On (click to mute)"
                        } else {
                            "Sound: Muted (click to unmute)"
                        };
                        if icon_button(
                            ui,
                            ToolbarIcon::Sound {
                                enabled: self.audio.enabled,
                            },
                            self.audio.enabled,
                            sound_tip,
                        )
                        .clicked()
                        {
                            self.audio.enabled = !self.audio.enabled;
                        }

                        let wrap_tip = if self.auto_wrap {
                            "Line Wrap: Auto-Return"
                        } else {
                            "Line Wrap: Manual Return"
                        };
                        if icon_button(ui, ToolbarIcon::AutoReturn, self.auto_wrap, wrap_tip)
                            .clicked()
                        {
                            self.auto_wrap = !self.auto_wrap;
                        }

                        let auto_save_tip = if self.auto_save {
                            "Auto-Save: On"
                        } else {
                            "Auto-Save: Off"
                        };
                        if icon_button(ui, ToolbarIcon::AutoSave, self.auto_save, auto_save_tip)
                            .clicked()
                        {
                            self.auto_save = !self.auto_save;
                            if self.auto_save && self.dirty && self.store.save().is_ok() {
                                self.dirty = false;
                                self.set_toast("Saved");
                            }
                        }

                        let save_tip = if self.dirty {
                            "Save Unsaved Changes (Ctrl+S)"
                        } else {
                            "Saved (Ctrl+S)"
                        };
                        if icon_button(
                            ui,
                            ToolbarIcon::Save { dirty: self.dirty },
                            self.dirty,
                            save_tip,
                        )
                        .clicked()
                            && self.store.save().is_ok()
                        {
                            self.dirty = false;
                            self.set_toast("Saved");
                        }

                        let is_red = self.mech.ink_color == InkColor::Red;
                        let ink_tip = if is_red {
                            "Ribbon Ink: Red (Ctrl+R)"
                        } else {
                            "Ribbon Ink: Black (Ctrl+R)"
                        };
                        if icon_button(ui, ToolbarIcon::Ribbon { red: is_red }, is_red, ink_tip)
                            .clicked()
                        {
                            self.mech.ink_color = self.mech.ink_color.toggle();
                            self.audio.play(MechanicalSoundEvent::BackspaceClick);
                        }

                        ui.separator();
                        let wpm = self.current_wpm();
                        let words = self.store.active().word_count();
                        ui.label(
                            RichText::new(format!(
                                "LN {} · COL {}  |  {} w  |  {} wpm",
                                cursor_line + 1,
                                cursor_col + 1,
                                words,
                                wpm
                            ))
                            .font(FontId::new(11.0, typewriter_family()))
                            .color(Palette::UI_MUTED),
                        );
                    });
                });
            });

        // Collapsible left manuscript binder.
        if self.show_sidebar {
            egui::SidePanel::left("manuscript_binder")
                .exact_width(268.0)
                .frame(
                    egui::Frame::new()
                        .fill(Palette::SIDEBAR_BG)
                        .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
                        .inner_margin(egui::Margin::symmetric(10, 8)),
                )
                .show(ctx, |ui| {
                    let toast_ref = self.status_toast.as_ref().map(|(s, _)| s.as_str());
                    if let Some(action) = render_manuscript_sidebar(
                        ui,
                        &self.store,
                        &mut self.binder_ui,
                        toast_ref,
                    ) {
                        match action {
                            SidebarAction::SelectNote(idx) => {
                                if idx != self.store.active_index {
                                    self.store.active_index = idx;
                                    let (l, c) = self.store.active().cursor_line_col();
                                    self.scroll_offset_lines = l as f32;
                                    self.mech.carriage_column_smooth = c as f32;
                                    self.auto_follow_cursor = true;
                                    let _ = self.store.save();
                                }
                            }
                            SidebarAction::NewNote => {
                                let num = self.store.notes.len() + 1;
                                self.store.create_note(format!("Untitled Sheet {num}"), "");
                                self.scroll_offset_lines = 0.0;
                                self.mech.carriage_column_smooth = 0.0;
                                self.auto_follow_cursor = true;
                            }
                            SidebarAction::DuplicateNote(idx) => {
                                self.store.duplicate_note(idx);
                                let (l, c) = self.store.active().cursor_line_col();
                                self.scroll_offset_lines = l as f32;
                                self.mech.carriage_column_smooth = c as f32;
                                self.auto_follow_cursor = true;
                                self.set_toast("Duplicated sheet");
                            }
                            SidebarAction::DeleteNote(idx) => {
                                self.store.delete_note(idx);
                                let (l, c) = self.store.active().cursor_line_col();
                                self.scroll_offset_lines = l as f32;
                                self.mech.carriage_column_smooth = c as f32;
                                self.auto_follow_cursor = true;
                                self.set_toast("Sheet removed");
                            }
                            SidebarAction::TogglePin(idx) => {
                                self.store.toggle_pin(idx);
                            }
                            SidebarAction::ToggleSort => {
                                self.store.sort_mode = self.store.sort_mode.toggle();
                                self.store.apply_sort();
                            }
                            SidebarAction::CommitRename(idx, title) => {
                                self.store.rename_note(idx, title);
                            }
                            SidebarAction::ExportTxt | SidebarAction::ExportMd => {
                                let ext = if matches!(action, SidebarAction::ExportMd) {
                                    "md"
                                } else {
                                    "txt"
                                };
                                match self.store.export_active(ext) {
                                    Ok(path) => {
                                        let name = path
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("exported");
                                        self.set_toast(format!("Exported {name}"));
                                    }
                                    Err(_) => {
                                        self.set_toast("Export failed");
                                    }
                                }
                            }
                            SidebarAction::OpenExportFolder => {
                                let dir = NotebookStore::export_dir();
                                let _ = std::fs::create_dir_all(&dir);
                                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                            }
                            SidebarAction::CopyActive => {
                                ctx.copy_text(self.store.active().plain_text());
                                self.set_toast("Copied sheet to clipboard");
                            }
                        }
                    }
                });
        }

        // Main central desk stage: paper sheet above, realistic typewriter below.
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Palette::DESK_BG))
            .show(ctx, |ui| {
                let full_rect = ui.available_rect_before_wrap();
                let machine_h = if self.show_machine {
                    (full_rect.height() * 0.44).clamp(260.0, 385.0)
                } else {
                    0.0
                };

                let paper_rect = egui::Rect::from_min_max(
                    full_rect.min,
                    egui::Pos2::new(full_rect.right(), full_rect.bottom() - machine_h),
                );
                let machine_rect = egui::Rect::from_min_max(
                    egui::Pos2::new(full_rect.left(), full_rect.bottom() - machine_h),
                    full_rect.max,
                );

                let blink_phase = self.start_time.elapsed().as_secs_f64();
                let (carriage_shift, char_advance) = render_paper_stage(
                    ui,
                    paper_rect,
                    self.store.active_mut(),
                    &self.mech,
                    &mut self.scroll_offset_lines,
                    &mut self.auto_follow_cursor,
                    blink_phase,
                );

                if self.show_machine
                    && let Some(action) = render_typewriter_machine(
                        ui,
                        machine_rect,
                        carriage_shift,
                        char_advance,
                        cursor_col,
                        &self.mech,
                    )
                {
                    self.handle_machine_action(action);
                }
            });

        if self.show_close_prompt {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.show_close_prompt = false;
            }
            egui::Window::new("Unsaved Manuscript")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .frame(
                    egui::Frame::window(&ctx.style())
                        .fill(Palette::SIDEBAR_BG)
                        .stroke(Stroke::new(1.2, Palette::BRASS_ACCENT))
                        .inner_margin(egui::Margin::same(16)),
                )
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "\"{}\" has unsaved changes.\nSave before closing?",
                            self.store.active().title
                        ))
                        .font(FontId::new(12.5, editorial_family()))
                        .color(Palette::UI_TEXT),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let save_close = egui::Button::new(
                            RichText::new("Save & Close")
                                .font(FontId::new(11.0, typewriter_family()))
                                .color(Palette::UI_TEXT),
                        )
                        .fill(Palette::SIDEBAR_ACTIVE)
                        .stroke(Stroke::new(1.0, Palette::BRASS_ACCENT))
                        .corner_radius(CornerRadius::same(4));
                        if ui.add(save_close).clicked() && self.store.save().is_ok() {
                            self.dirty = false;
                            self.allow_close = true;
                            self.show_close_prompt = false;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let discard = egui::Button::new(
                            RichText::new("Don't Save")
                                .font(FontId::new(11.0, typewriter_family()))
                                .color(Color32::from_rgb(225, 102, 102)),
                        )
                        .fill(Palette::SIDEBAR_ACTIVE)
                        .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
                        .corner_radius(CornerRadius::same(4));
                        if ui.add(discard).clicked() {
                            self.discard_on_exit = true;
                            self.allow_close = true;
                            self.show_close_prompt = false;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let cancel = egui::Button::new(
                            RichText::new("Cancel")
                                .font(FontId::new(11.0, typewriter_family()))
                                .color(Palette::UI_MUTED),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, Palette::SIDEBAR_BORDER))
                        .corner_radius(CornerRadius::same(4));
                        if ui.add(cancel).clicked() {
                            self.show_close_prompt = false;
                        }
                    });
                });
        }

        if self.show_update_modal {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.show_update_modal = false;
            }
            let upd_status = self.updater.status();
            egui::Window::new("Software Update")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .frame(
                    egui::Frame::window(&ctx.style())
                        .fill(Palette::SIDEBAR_BG)
                        .stroke(Stroke::new(1.2, Palette::BRASS_ACCENT))
                        .inner_margin(egui::Margin::same(16)),
                )
                .show(ctx, |ui| {
                    ui.set_min_width(340.0);
                    ui.label(
                        RichText::new(format!("Current version: v{}", updater::current_version()))
                            .font(FontId::new(11.0, typewriter_family()))
                            .color(Palette::UI_MUTED),
                    );
                    ui.add_space(8.0);

                    match upd_status {
                        UpdateStatus::Checking => {
                            ui.label(
                                RichText::new("Checking GitHub releases...")
                                    .font(FontId::new(13.0, editorial_family()))
                                    .color(Palette::UI_TEXT),
                            );
                        }
                        UpdateStatus::UpToDate | UpdateStatus::Idle => {
                            ui.label(
                                RichText::new("You are on the latest version.")
                                    .font(FontId::new(13.0, editorial_family()))
                                    .color(Palette::UI_TEXT),
                            );
                            ui.add_space(12.0);
                            if ui.button("Check Again").clicked() {
                                self.updater.check_for_updates(ctx.clone(), false);
                            }
                        }
                        UpdateStatus::Available(info) => {
                            ui.label(
                                RichText::new(format!("New version available: {}", info.version))
                                    .font(FontId::new(13.5, editorial_family()))
                                    .color(Palette::BRASS_ACCENT),
                            );
                            if !info.notes.trim().is_empty() {
                                ui.add_space(6.0);
                                let snippet: String = info.notes.chars().take(240).collect();
                                ui.label(
                                    RichText::new(snippet)
                                        .font(FontId::new(11.0, typewriter_family()))
                                        .color(Palette::UI_MUTED),
                                );
                            }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if info.exe_download_url.is_some()
                                    && modal_btn(ui, "Download & Update", true).clicked()
                                {
                                    self.updater.download_update(info.clone(), ctx.clone());
                                }
                                if modal_btn(ui, "Open Release Page", false).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(info.html_url.clone()));
                                }
                                if modal_btn(ui, "Later", false).clicked() {
                                    self.show_update_modal = false;
                                }
                            });
                        }
                        UpdateStatus::Downloading => {
                            ui.label(
                                RichText::new("Downloading update from GitHub...")
                                    .font(FontId::new(13.0, editorial_family()))
                                    .color(Palette::UI_TEXT),
                            );
                        }
                        UpdateStatus::ReadyToRestart(staged) => {
                            ui.label(
                                RichText::new("Update downloaded and verified.")
                                    .font(FontId::new(13.5, editorial_family()))
                                    .color(Palette::BRASS_ACCENT),
                            );
                            if let Some(err) = &self.update_apply_error {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(err)
                                        .font(FontId::new(11.0, typewriter_family()))
                                        .color(Color32::from_rgb(220, 96, 96)),
                                );
                            }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let label = if self.dirty {
                                    "Save Notes & Restart"
                                } else {
                                    "Restart & Apply Update"
                                };
                                if modal_btn(ui, label, true).clicked() {
                                    if self.dirty && self.store.save().is_ok() {
                                        self.dirty = false;
                                    }
                                    match updater::apply_update_and_relaunch(&staged) {
                                        Ok(()) => {
                                            self.allow_close = true;
                                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                        }
                                        Err(e) => {
                                            self.update_apply_error = Some(e);
                                        }
                                    }
                                }
                                if modal_btn(ui, "Later", false).clicked() {
                                    self.show_update_modal = false;
                                }
                            });
                        }
                        UpdateStatus::Error(err) => {
                            ui.label(
                                RichText::new(err)
                                    .font(FontId::new(11.5, typewriter_family()))
                                    .color(Color32::from_rgb(220, 96, 96)),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if modal_btn(ui, "Retry", true).clicked() {
                                    self.updater.set_idle();
                                    self.updater.check_for_updates(ctx.clone(), false);
                                }
                                if modal_btn(ui, "Close", false).clicked() {
                                    self.show_update_modal = false;
                                }
                            });
                        }
                    }
                });
        }

        // Request 60fps while springs/typebars/carriage are moving, else gentle 2Hz caret blink.
        if self.mech.is_animating(cursor_col as f32) || (self.dirty && self.auto_save) {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(450));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.discard_on_exit && (!self.dirty || self.auto_save) {
            let _ = self.store.save();
        }
    }
}

fn modal_btn(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(FontId::new(11.0, typewriter_family()))
            .color(if primary {
                Palette::UI_TEXT
            } else {
                Palette::UI_MUTED
            }),
    )
    .fill(if primary {
        Palette::SIDEBAR_ACTIVE
    } else {
        Color32::TRANSPARENT
    })
    .stroke(Stroke::new(
        1.0,
        if primary {
            Palette::BRASS_ACCENT
        } else {
            Palette::SIDEBAR_BORDER
        },
    ))
    .corner_radius(CornerRadius::same(4));
    ui.add(btn)
}

fn apply_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Palette::DESK_BG;
    visuals.window_fill = Palette::SIDEBAR_BG;
    visuals.extreme_bg_color = Palette::IRON_WELL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Palette::SIDEBAR_BORDER);
    ctx.set_visuals(visuals);
}
