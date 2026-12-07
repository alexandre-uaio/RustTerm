//! RustTerm installer for Windows.
//!
//! Installs for the current user only (no administrator rights needed):
//! - the program in %LOCALAPPDATA%\Programs\RustTerm
//! - shortcuts in the Start menu (and on the desktop, if chosen)
//! - an entry in Settings › Apps so it can be removed like any other program.
//!
//! The same file, copied as `uninstall.exe`, removes everything again when
//! started with `--uninstall`.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("The RustTerm installer is for Windows only.");
}

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    windows_installer::run()
}

#[cfg(windows)]
mod windows_installer {
    use egui::{vec2, Color32, RichText};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PAYLOAD: &[u8] = include_bytes!(env!("RUSTTERM_PAYLOAD"));
    const ICON_PNG: &[u8] = include_bytes!("../../packaging/rustterm.png");
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RustTerm";
    const NO_WINDOW: u32 = 0x0800_0000;
    const ACCENT: Color32 = Color32::from_rgb(0x3d, 0x8b, 0xfd);

    #[derive(PartialEq)]
    enum Page {
        Ask,
        Done,
        Failed(String),
    }

    struct Setup {
        uninstall: bool,
        dir: String,
        desktop: bool,
        launch: bool,
        remove_settings: bool,
        page: Page,
        already: bool,
        logo: Option<egui::TextureHandle>,
        shot: Option<(PathBuf, u32)>,
    }

    pub fn run() -> eframe::Result<()> {
        let args: Vec<String> = std::env::args().collect();
        let uninstall = args.iter().any(|a| a == "--uninstall");
        let silent = args.iter().any(|a| a == "--silent" || a == "/S");
        let shot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(|p| (PathBuf::from(p), 0));

        if silent {
            let given = args.iter().position(|a| a == "--dir").and_then(|i| args.get(i + 1)).map(PathBuf::from);
            let dir = given.or_else(|| installed_location().map(PathBuf::from)).unwrap_or_else(default_dir);
            let desktop = !args.iter().any(|a| a == "--no-desktop");
            let result = if uninstall { do_uninstall(&dir, false) } else { do_install(&dir, desktop).map(|_| ()) };
            if let Err(e) = &result {
                eprintln!("{}", e);
            }
            std::process::exit(if result.is_ok() { 0 } else { 1 });
        }

        let icon = image::load_from_memory(ICON_PNG).ok().map(|i| {
            let i = i.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
            egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
        });
        let mut viewport = egui::ViewportBuilder::default()
            .with_title(if uninstall { "Remover o RustTerm" } else { "Instalar o RustTerm" })
            .with_inner_size([560.0, 430.0])
            .with_resizable(false);
        if let Some(i) = icon {
            viewport = viewport.with_icon(i);
        }
        if shot.is_some() {
            viewport = viewport.with_active(false).with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        let installed_dir = installed_location();
        let given_dir = args.iter().position(|a| a == "--dir").and_then(|i| args.get(i + 1)).cloned();
        let setup = Setup {
            uninstall,
            dir: given_dir.or_else(|| installed_dir.clone()).unwrap_or_else(|| default_dir().display().to_string()),
            desktop: true,
            launch: true,
            remove_settings: false,
            page: Page::Ask,
            already: installed_dir.is_some(),
            logo: None,
            shot,
        };
        eframe::run_native(
            "RustTerm Setup",
            eframe::NativeOptions { viewport, ..Default::default() },
            Box::new(|cc| {
                let mut v = egui::Visuals::dark();
                v.panel_fill = Color32::from_rgb(0x1a, 0x1e, 0x25);
                cc.egui_ctx.set_visuals(v);
                Box::new(setup)
            }),
        )
    }

    fn default_dir() -> PathBuf {
        dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(r"C:\RustTerm")).join("Programs").join("RustTerm")
    }

    fn hidden(cmd: &mut Command) -> &mut Command {
        cmd.creation_flags(NO_WINDOW)
    }

    /// Where an earlier install put RustTerm, read from the Apps list entry.
    fn installed_location() -> Option<String> {
        let out = hidden(Command::new("reg").args(["query", UNINSTALL_KEY, "/v", "InstallLocation"])).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let line = text.lines().find(|l| l.contains("InstallLocation"))?;
        let value = line.split("REG_SZ").nth(1)?.trim().to_string();
        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    }

    fn reg_set(name: &str, kind: &str, value: &str) -> Result<(), String> {
        let ok = hidden(Command::new("reg").args(["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", value, "/f"]))
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if ok {
            Ok(())
        } else {
            Err(format!("Não foi possível registrar o programa ({})", name))
        }
    }

    fn ps_quote(p: &Path) -> String {
        format!("'{}'", p.display().to_string().replace('\'', "''"))
    }

    fn make_shortcuts(exe: &Path, dir: &Path, desktop: bool) -> Result<(), String> {
        let start_menu = dirs::data_dir()
            .ok_or("Pasta do menu Iniciar não encontrada")?
            .join(r"Microsoft\Windows\Start Menu\Programs\RustTerm.lnk");
        let mut script = format!(
            "$w = New-Object -ComObject WScript.Shell; \
             function Make($p) {{ $s = $w.CreateShortcut($p); $s.TargetPath = {exe}; $s.WorkingDirectory = {dir}; \
             $s.IconLocation = {exe} + ',0'; $s.Description = 'Terminal, SSH e SFTP'; $s.Save() }}; \
             Make {menu};",
            exe = ps_quote(exe),
            dir = ps_quote(dir),
            menu = ps_quote(&start_menu)
        );
        if desktop {
            script.push_str(" Make (Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustTerm.lnk');");
        }
        let ok = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]))
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if ok {
            Ok(())
        } else {
            Err("Não foi possível criar os atalhos".into())
        }
    }

    fn remove_shortcuts() {
        let script = "Remove-Item -ErrorAction SilentlyContinue (Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustTerm.lnk'); \
                      Remove-Item -ErrorAction SilentlyContinue (Join-Path ([Environment]::GetFolderPath('Programs')) 'RustTerm.lnk')";
        let _ = hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script])).status();
    }

    /// Writes a file even when an older copy is running: the old one is moved aside first.
    fn write_replacing(path: &Path, data: &[u8]) -> Result<(), String> {
        if path.exists() {
            let old = path.with_extension("old.exe");
            let _ = std::fs::remove_file(&old);
            if std::fs::remove_file(path).is_err() {
                std::fs::rename(path, &old).map_err(|_| "Feche o RustTerm e tente de novo.".to_string())?;
            }
        }
        std::fs::write(path, data).map_err(|e| format!("Não foi possível gravar {}: {}", path.display(), e))
    }

    pub fn do_install(dir: &Path, desktop: bool) -> Result<PathBuf, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("Não foi possível criar a pasta {}: {}", dir.display(), e))?;
        let exe = dir.join("RustTerm.exe");
        write_replacing(&exe, PAYLOAD)?;
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        let uninstaller = dir.join("uninstall.exe");
        if me.canonicalize().ok() != uninstaller.canonicalize().ok() {
            let data = std::fs::read(&me).map_err(|e| e.to_string())?;
            write_replacing(&uninstaller, &data)?;
        }
        make_shortcuts(&exe, dir, desktop)?;
        let size_kb = ((PAYLOAD.len() as u64 * 2) / 1024).to_string();
        reg_set("DisplayName", "REG_SZ", "RustTerm")?;
        reg_set("DisplayVersion", "REG_SZ", VERSION)?;
        reg_set("Publisher", "REG_SZ", "Alexandre Souza")?;
        reg_set("DisplayIcon", "REG_SZ", &format!("{},0", exe.display()))?;
        reg_set("InstallLocation", "REG_SZ", &dir.display().to_string())?;
        reg_set("UninstallString", "REG_SZ", &format!("\"{}\" --uninstall", uninstaller.display()))?;
        reg_set("QuietUninstallString", "REG_SZ", &format!("\"{}\" --uninstall --silent", uninstaller.display()))?;
        reg_set("URLInfoAbout", "REG_SZ", "https://www.uaio.com.br")?;
        reg_set("HelpLink", "REG_SZ", "https://github.com/alexandre-uaio/RustTerm")?;
        reg_set("NoModify", "REG_DWORD", "1")?;
        reg_set("NoRepair", "REG_DWORD", "1")?;
        reg_set("EstimatedSize", "REG_DWORD", &size_kb)?;
        Ok(exe)
    }

    pub fn do_uninstall(dir: &Path, remove_settings: bool) -> Result<(), String> {
        let exe = dir.join("RustTerm.exe");
        if exe.exists() && std::fs::remove_file(&exe).is_err() {
            return Err("O RustTerm está aberto. Feche-o e tente de novo.".into());
        }
        let _ = std::fs::remove_file(dir.join("RustTerm.old.exe"));
        remove_shortcuts();
        let _ = hidden(Command::new("reg").args(["delete", UNINSTALL_KEY, "/f"])).status();
        if remove_settings {
            if let Some(cfg) = dirs::config_dir() {
                let _ = std::fs::remove_dir_all(cfg.join("RustTerm"));
            }
        }
        // The uninstaller can't delete itself while running: a short-lived
        // hidden command removes the folder once this window has closed.
        // Only our own files are deleted; the folder goes only if it is then empty.
        let cmd = format!(
            "ping -n 3 127.0.0.1 >nul & del /f /q \"{0}\\uninstall.exe\" \"{0}\\uninstall.old.exe\" & rmdir \"{0}\"",
            dir.display()
        );
        let _ = hidden(Command::new("cmd").arg("/c").raw_arg(&cmd)).spawn();
        Ok(())
    }

    impl Setup {
        fn header(&mut self, ui: &mut egui::Ui) {
            let logo = self.logo.get_or_insert_with(|| {
                let img = image::load_from_memory(ICON_PNG).unwrap().resize(128, 128, image::imageops::FilterType::Lanczos3).to_rgba8();
                let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
                ui.ctx().load_texture("logo", ci, Default::default())
            });
            ui.horizontal(|ui| {
                ui.add(egui::Image::new((logo.id(), vec2(64.0, 64.0))));
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("RustTerm {}", VERSION)).size(24.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Terminal, SSH, SFTP e túneis em uma só janela").size(14.0));
                });
            });
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(10.0);
        }

        fn primary(ui: &mut egui::Ui, text: &str) -> bool {
            ui.add(egui::Button::new(RichText::new(text).size(15.0).color(Color32::WHITE)).fill(ACCENT).min_size(vec2(130.0, 34.0)))
                .clicked()
        }

        fn install_page(&mut self, ui: &mut egui::Ui) {
            ui.label(RichText::new(if self.already { "Atualizar a instalação existente" } else { "Instalar no seu computador" }).size(17.0).strong());
            ui.add_space(8.0);
            ui.label("Pasta de instalação:");
            ui.add(egui::TextEdit::singleline(&mut self.dir).desired_width(f32::INFINITY));
            ui.add_space(8.0);
            ui.checkbox(&mut self.desktop, "Criar atalho na área de trabalho");
            ui.checkbox(&mut self.launch, "Abrir o RustTerm ao terminar");
            ui.add_space(6.0);
            ui.label(RichText::new("Instala só para o seu usuário — não precisa de permissão de administrador. Suas sessões e configurações são mantidas.").size(12.0).weak());
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                ui.horizontal(|ui| {
                    if Self::primary(ui, if self.already { "Atualizar" } else { "Instalar" }) {
                        let dir = PathBuf::from(self.dir.trim());
                        self.page = match do_install(&dir, self.desktop) {
                            Ok(exe) => {
                                if self.launch {
                                    let _ = Command::new(&exe).current_dir(&dir).spawn();
                                }
                                Page::Done
                            }
                            Err(e) => Page::Failed(e),
                        };
                    }
                    if ui.add(egui::Button::new("Cancelar").min_size(vec2(100.0, 34.0))).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        }

        fn uninstall_page(&mut self, ui: &mut egui::Ui) {
            ui.label(RichText::new("Remover o RustTerm deste computador?").size(17.0).strong());
            ui.add_space(8.0);
            ui.label(format!("Pasta: {}", self.dir));
            ui.add_space(8.0);
            ui.checkbox(&mut self.remove_settings, "Apagar também minhas sessões salvas e configurações");
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                ui.horizontal(|ui| {
                    if Self::primary(ui, "Remover") {
                        let dir = PathBuf::from(self.dir.trim());
                        self.page = match do_uninstall(&dir, self.remove_settings) {
                            Ok(()) => Page::Done,
                            Err(e) => Page::Failed(e),
                        };
                    }
                    if ui.add(egui::Button::new("Cancelar").min_size(vec2(100.0, 34.0))).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        }
    }

    impl eframe::App for Setup {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            if let Some((path, frames)) = &mut self.shot {
                *frames += 1;
                ctx.request_repaint();
                let shot = ctx.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        egui::Event::Screenshot { image, .. } => Some(image.clone()),
                        _ => None,
                    })
                });
                if let Some(img) = shot {
                    let [w, h] = img.size;
                    let bytes: Vec<u8> = img.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b(), 255]).collect();
                    let _ = image::save_buffer(&*path, &bytes, w as u32, h as u32, image::ColorType::Rgba8);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else if *frames == 60 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                }
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill).inner_margin(egui::Margin::same(22.0)))
                .show(ctx, |ui| {
                    self.header(ui);
                    match &self.page {
                        Page::Ask => {
                            if self.uninstall {
                                self.uninstall_page(ui)
                            } else {
                                self.install_page(ui)
                            }
                        }
                        Page::Done => {
                            ui.label(RichText::new("✔ Pronto!").size(20.0).strong().color(Color32::from_rgb(0x3f, 0xb9, 0x50)));
                            ui.add_space(6.0);
                            ui.label(if self.uninstall {
                                "O RustTerm foi removido."
                            } else {
                                "O RustTerm foi instalado. Ele está no menu Iniciar e pode ser removido em Configurações › Aplicativos."
                            });
                            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                                if Self::primary(ui, "Concluir") {
                                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });
                        }
                        Page::Failed(e) => {
                            let e = e.clone();
                            ui.label(RichText::new("Algo deu errado").size(20.0).strong().color(Color32::from_rgb(0xe5, 0x53, 0x4b)));
                            ui.add_space(6.0);
                            ui.label(e);
                            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                                ui.horizontal(|ui| {
                                    if Self::primary(ui, "Tentar de novo") {
                                        self.page = Page::Ask;
                                    }
                                    if ui.button("Fechar").clicked() {
                                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                });
                            });
                        }
                    }
                });
        }
    }
}
