#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, IconData, RichText, Stroke, Vec2};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

include!("../../src/crest_sdf.rs");

const APP_PAYLOAD: &[u8] = include_bytes!("../../target/release/nevermore-typewriter.exe");
const APP_EXE_NAME: &str = "nevermore-typewriter.exe";
const APP_DISPLAY_NAME: &str = "Nevermore Typewriter";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        let _ = perform_uninstall(&default_install_dir());
        return Ok(());
    }

    let icon = Arc::new(IconData {
        rgba: render_wa_crest_pixels(64, false),
        width: 64,
        height: 64,
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Nevermore Typewriter — Setup")
            .with_icon(icon)
            .with_inner_size([520.0, 350.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Nevermore Typewriter Setup",
        options,
        Box::new(|_cc| Ok(Box::new(SetupApp::new()))),
    )
}

#[derive(PartialEq, Eq)]
enum InstallState {
    Ready,
    Done,
    Uninstalled,
    Error(String),
}

struct SetupApp {
    install_dir: String,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    state: InstallState,
    crest_tex: Option<egui::TextureHandle>,
}

impl SetupApp {
    fn new() -> Self {
        Self {
            install_dir: default_install_dir().to_string_lossy().into_owned(),
            desktop_shortcut: true,
            start_menu_shortcut: true,
            state: InstallState::Ready,
            crest_tex: None,
        }
    }

    fn installed_exe_path(&self) -> PathBuf {
        PathBuf::from(self.install_dir.trim()).join(APP_EXE_NAME)
    }

    fn run_install(&mut self) {
        let dir = PathBuf::from(self.install_dir.trim());
        match perform_install(
            &dir,
            self.desktop_shortcut,
            self.start_menu_shortcut,
        ) {
            Ok(()) => self.state = InstallState::Done,
            Err(e) => self.state = InstallState::Error(e),
        }
    }

    fn run_uninstall(&mut self) {
        let dir = PathBuf::from(self.install_dir.trim());
        match perform_uninstall(&dir) {
            Ok(()) => self.state = InstallState::Uninstalled,
            Err(e) => self.state = InstallState::Error(e),
        }
    }
}

impl eframe::App for SetupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let tex_id = self
            .crest_tex
            .get_or_insert_with(|| {
                let rgba = render_wa_crest_pixels(64, false);
                let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], &rgba);
                ctx.load_texture("wa_crest", image, egui::TextureOptions::LINEAR)
            })
            .id();

        let bg = Color32::from_rgb(16, 16, 19);
        let card = Color32::from_rgb(24, 24, 28);
        let border = Color32::from_rgb(56, 53, 50);
        let text_main = Color32::from_rgb(225, 220, 208);
        let text_muted = Color32::from_rgb(144, 139, 130);
        let brass = Color32::from_rgb(184, 152, 86);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin::same(22)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.image((tex_id, Vec2::splat(48.0)));
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Nevermore Typewriter")
                                .size(19.0)
                                .strong()
                                .color(text_main),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Version {}  ·  Standalone Setup ({:.1} MB)",
                                env!("CARGO_PKG_VERSION"),
                                APP_PAYLOAD.len() as f64 / (1024.0 * 1024.0)
                            ))
                            .size(12.0)
                            .color(text_muted),
                        );
                    });
                });

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(14.0);

                match &self.state {
                    InstallState::Ready | InstallState::Uninstalled => {
                        if matches!(self.state, InstallState::Uninstalled) {
                            ui.label(
                                RichText::new("Previous installation removed.")
                                    .size(12.5)
                                    .color(brass),
                            );
                            ui.add_space(8.0);
                        }

                        ui.label(
                            RichText::new("Install folder:")
                                .size(12.5)
                                .color(text_main),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.install_dir)
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(12.0);
                        ui.checkbox(&mut self.desktop_shortcut, "Create Desktop shortcut");
                        ui.checkbox(&mut self.start_menu_shortcut, "Create Start Menu shortcut");

                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            ui.horizontal(|ui| {
                                let install_btn = egui::Button::new(
                                    RichText::new("Install").size(13.0).color(text_main),
                                )
                                .min_size(Vec2::new(124.0, 32.0))
                                .fill(card)
                                .stroke(Stroke::new(1.2, brass))
                                .corner_radius(CornerRadius::same(4));
                                if ui.add(install_btn).clicked() {
                                    self.run_install();
                                }

                                if self.installed_exe_path().exists() {
                                    let uninst_btn = egui::Button::new(
                                        RichText::new("Uninstall")
                                            .size(12.5)
                                            .color(Color32::from_rgb(215, 102, 102)),
                                    )
                                    .min_size(Vec2::new(100.0, 32.0))
                                    .fill(card)
                                    .stroke(Stroke::new(1.0, border))
                                    .corner_radius(CornerRadius::same(4));
                                    if ui.add(uninst_btn).clicked() {
                                        self.run_uninstall();
                                    }
                                }
                            });
                        });
                    }
                    InstallState::Done => {
                        ui.label(
                            RichText::new("Installation complete.")
                                .size(15.0)
                                .strong()
                                .color(brass),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "Installed to:\n{}",
                                self.installed_exe_path().display()
                            ))
                            .size(12.0)
                            .color(text_muted),
                        );

                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            ui.horizontal(|ui| {
                                let launch_btn = egui::Button::new(
                                    RichText::new("Launch Nevermore Typewriter")
                                        .size(13.0)
                                        .color(text_main),
                                )
                                .min_size(Vec2::new(210.0, 32.0))
                                .fill(card)
                                .stroke(Stroke::new(1.2, brass))
                                .corner_radius(CornerRadius::same(4));
                                if ui.add(launch_btn).clicked() {
                                    let _ = Command::new(self.installed_exe_path()).spawn();
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }

                                let close_btn = egui::Button::new(
                                    RichText::new("Finish").size(12.5).color(text_muted),
                                )
                                .min_size(Vec2::new(90.0, 32.0))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0, border))
                                .corner_radius(CornerRadius::same(4));
                                if ui.add(close_btn).clicked() {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });
                        });
                    }
                    InstallState::Error(err) => {
                        let msg = err.clone();
                        ui.label(
                            RichText::new("Installation error:")
                                .size(14.0)
                                .color(Color32::from_rgb(220, 96, 96)),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new(msg).size(12.0).color(text_muted));
                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            if ui.button("Back").clicked() {
                                self.state = InstallState::Ready;
                            }
                        });
                    }
                }
            });
    }
}

fn default_install_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
        .join("Programs")
        .join("NevermoreTypewriter")
}

fn perform_install(dir: &Path, desktop: bool, start_menu: bool) -> Result<(), String> {
    if dir.as_os_str().is_empty() {
        return Err("Install folder path cannot be empty.".into());
    }
    let _ = Command::new("taskkill")
        .args(["/IM", APP_EXE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    fs::create_dir_all(dir).map_err(|e| format!("Cannot create folder: {e}"))?;
    let exe_path = dir.join(APP_EXE_NAME);
    fs::write(&exe_path, APP_PAYLOAD).map_err(|e| format!("Cannot write executable: {e}"))?;

    // Copy setup executable into install folder for Windows Apps & Features uninstallation.
    let uninstaller_path = dir.join("NevermoreTypewriter-Uninstall.exe");
    if let Ok(current_exe) = std::env::current_exe() {
        let _ = fs::copy(current_exe, &uninstaller_path);
    }

    if desktop && let Some(desk) = dirs::desktop_dir() {
        create_shortcut(&desk.join(format!("{APP_DISPLAY_NAME}.lnk")), &exe_path, dir)?;
    }
    if start_menu && let Some(data_dir) = dirs::data_dir() {
        let programs = data_dir
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        let _ = fs::create_dir_all(&programs);
        create_shortcut(
            &programs.join(format!("{APP_DISPLAY_NAME}.lnk")),
            &exe_path,
            dir,
        )?;
    }

    register_uninstall_entry(dir, &exe_path, &uninstaller_path);
    Ok(())
}

fn perform_uninstall(dir: &Path) -> Result<(), String> {
    let _ = Command::new("taskkill")
        .args(["/IM", APP_EXE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    let exe_path = dir.join(APP_EXE_NAME);
    if exe_path.exists() {
        fs::remove_file(&exe_path).map_err(|e| format!("Cannot remove executable: {e}"))?;
    }
    if let Some(desk) = dirs::desktop_dir() {
        let _ = fs::remove_file(desk.join(format!("{APP_DISPLAY_NAME}.lnk")));
    }
    if let Some(data_dir) = dirs::data_dir() {
        let lnk = data_dir
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(format!("{APP_DISPLAY_NAME}.lnk"));
        let _ = fs::remove_file(lnk);
    }
    let _ = Command::new("reg")
        .args([
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\NevermoreTypewriter",
            "/f",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    Ok(())
}

fn create_shortcut(lnk_path: &Path, target: &Path, work_dir: &Path) -> Result<(), String> {
    let esc = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';\
         $s.WorkingDirectory='{}';\
         $s.IconLocation='{},0';\
         $s.Description='Wednesday-inspired mechanical typewriter and notes app';\
         $s.Save()",
        esc(lnk_path),
        esc(target),
        esc(work_dir),
        esc(target)
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Shortcut error: {e}"))?;
    if !status.success() {
        return Err("Failed to create Windows shortcut.".into());
    }
    Ok(())
}

fn register_uninstall_entry(dir: &Path, exe: &Path, uninstaller: &Path) {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\NevermoreTypewriter";
    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller.display());
    let entries = [
        ("DisplayName", APP_DISPLAY_NAME),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", "Nevermore Typewriter"),
        ("InstallLocation", &dir.to_string_lossy()),
        ("DisplayIcon", &exe.to_string_lossy()),
        ("UninstallString", &uninstall_cmd),
    ];
    for (name, val) in entries {
        let _ = Command::new("reg")
            .args(["add", key, "/v", name, "/t", "REG_SZ", "/d", val, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}
