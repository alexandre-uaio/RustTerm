//! Windows that float above the main view: session editor, preferences,
//! tunnels, port scanner, macros, help and close confirmation.

use egui::{vec2, Align2, Color32, RichText, Sense};

use super::{Action, App};
use crate::config::{Config, LocalShell, Session, SessionKind, TunnelDef, TunnelKind};
use crate::theme::{self, Scheme, SchemeName, ACCENT, GREEN, ORANGE, RED};
use crate::tools::service_name;
use crate::i18n::tr;

impl App {
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        self.session_dialog(ctx);
        self.settings_dialog(ctx);
        self.tunnels_dialog(ctx);
        self.tunnel_editor_dialog(ctx);
        self.scanner_dialog(ctx);
        self.macro_dialog(ctx);
        self.help_dialog(ctx);
        self.about_dialog(ctx);
        self.export_dialog(ctx);
        self.rename_tab_dialog(ctx);
        self.close_dialog(ctx);
        self.tunnel_consoles(ctx);
    }

    fn session_dialog(&mut self, ctx: &egui::Context) {
        let folders: Vec<String> = {
            let mut f: Vec<String> = self.cfg.sessions.iter().map(|s| s.folder.clone()).filter(|f| !f.is_empty()).collect();
            f.sort();
            f.dedup();
            f
        };
        let muted = theme::muted(self.cfg.settings.dark);
        let Some((s, is_new)) = &mut self.session_editor else { return };
        let mut open = true;
        let mut result: Option<bool> = None;
        let mut cancel = false;
        egui::Window::new(if *is_new { tr("New session") } else { tr("Edit session") })
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for k in SessionKind::ALL {
                        let on = s.kind == k;
                        let col = if on { Color32::WHITE } else { ui.visuals().text_color() };
                        let b = egui::Button::new(RichText::new(format!("{}\n{}", k.icon(), k.label())).size(14.0).color(col))
                            .fill(if on { ACCENT } else { ui.visuals().widgets.inactive.weak_bg_fill })
                            .min_size(vec2(110.0, 52.0));
                        if ui.add(b).clicked() {
                            s.kind = k;
                        }
                    }
                });
                ui.add_space(8.0);
                egui::Grid::new("session_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    match s.kind {
                        SessionKind::Ssh => {
                            ui.label(tr("Server"));
                            ui.add(egui::TextEdit::singleline(&mut s.host).hint_text(tr("example.com or 192.168.1.10")).desired_width(300.0));
                            ui.end_row();
                            ui.label(tr("User name"));
                            ui.add(egui::TextEdit::singleline(&mut s.user).hint_text(tr("optional")).desired_width(300.0));
                            ui.end_row();
                            ui.label(tr("Port"));
                            ui.add(egui::DragValue::new(&mut s.port).clamp_range(1..=65535));
                            ui.end_row();
                        }
                        SessionKind::Local => {
                            ui.label(tr("Shell"));
                            egui::ComboBox::from_id_source("shell").selected_text(s.shell.label()).show_ui(ui, |ui| {
                                for sh in LocalShell::all() {
                                    ui.selectable_value(&mut s.shell, sh, sh.label());
                                }
                            });
                            ui.end_row();
                            ui.label(tr("Start folder"));
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut s.start_dir).hint_text(tr("home folder")).desired_width(220.0));
                                if ui.button(tr("Browse…")).clicked() {
                                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                        s.start_dir = d.display().to_string();
                                    }
                                }
                            });
                            ui.end_row();
                        }
                        SessionKind::Command => {
                            ui.label(tr("Command line"));
                            ui.add(
                                egui::TextEdit::singleline(&mut s.command)
                                    .hint_text(tr("e.g. python, docker exec -it web sh"))
                                    .desired_width(300.0),
                            );
                            ui.end_row();
                            ui.label(tr("Start folder"));
                            ui.add(egui::TextEdit::singleline(&mut s.start_dir).hint_text(tr("home folder")).desired_width(300.0));
                            ui.end_row();
                        }
                    }
                    ui.label(tr("Name"));
                    ui.add(egui::TextEdit::singleline(&mut s.name).hint_text(tr("shown in the list")).desired_width(300.0));
                    ui.end_row();
                    ui.label(tr("Folder"));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.folder).hint_text(tr("User sessions")).desired_width(200.0));
                        if !folders.is_empty() {
                            egui::ComboBox::from_id_source("folders").selected_text(tr("pick")).width(80.0).show_ui(ui, |ui| {
                                for f in &folders {
                                    if ui.selectable_label(&s.folder == f, f).clicked() {
                                        s.folder = f.clone();
                                    }
                                }
                            });
                        }
                    });
                    ui.end_row();
                });
                if s.kind == SessionKind::Ssh {
                    ui.add_space(6.0);
                    egui::CollapsingHeader::new(tr("Advanced SSH settings")).default_open(false).show(ui, |ui| {
                        egui::Grid::new("adv_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                            ui.label(tr("Private key"));
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut s.key_path).hint_text(tr("optional")).desired_width(220.0));
                                if ui.button(tr("Browse…")).clicked() {
                                    let mut d = rfd::FileDialog::new();
                                    if let Some(h) = dirs::home_dir() {
                                        d = d.set_directory(h.join(".ssh"));
                                    }
                                    if let Some(f) = d.pick_file() {
                                        s.key_path = f.display().to_string();
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label(tr("Saved password"));
                            ui.add(egui::TextEdit::singleline(&mut s.password).password(true).hint_text(tr("optional")).desired_width(220.0));
                            ui.end_row();
                            ui.label(tr("Extra options"));
                            ui.add(egui::TextEdit::singleline(&mut s.extra_args).hint_text(tr("e.g. -J jump@host")).desired_width(220.0));
                            ui.end_row();
                        });
                        ui.checkbox(&mut s.keepalive, tr("Keep the connection alive"));
                        ui.checkbox(&mut s.compression, tr("Compress traffic"));
                        ui.checkbox(&mut s.auto_sftp, tr("Open the file browser automatically"));
                        ui.label(
                            RichText::new(tr("A saved password is stored unencrypted in your settings file; keys are safer."))
                                .size(11.0)
                                .color(muted),
                        );
                    });
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let valid = match s.kind {
                        SessionKind::Ssh => !s.host.trim().is_empty(),
                        SessionKind::Command => !s.command.trim().is_empty(),
                        SessionKind::Local => true,
                    };
                    let primary = egui::Button::new(RichText::new(tr("Save and connect")).color(Color32::WHITE)).fill(ACCENT);
                    if ui.add_enabled(valid, primary).clicked() {
                        result = Some(true);
                    }
                    if ui.add_enabled(valid, egui::Button::new(tr("Save"))).clicked() {
                        result = Some(false);
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if let Some(connect) = result {
            if let Some((mut s, is_new)) = self.session_editor.take() {
                if is_new {
                    s.id = self.cfg.new_id();
                    self.cfg.sessions.push(s.clone());
                } else if let Some(x) = self.cfg.sessions.iter_mut().find(|x| x.id == s.id) {
                    *x = s.clone();
                }
                self.save();
                if connect {
                    self.actions.push(Action::OpenSession(s));
                }
            }
        } else if !open {
            self.session_editor = None;
            self.focus_term = true;
        }
    }

    fn settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let mut open = true;
        let mut changed = false;
        let (mut want_folder, mut want_export, mut want_import) = (false, false, false);
        let file = Config::path().display().to_string();
        let st = &mut self.cfg.settings;
        egui::Window::new(tr("Preferences")).open(&mut open).collapsible(false).resizable(false).default_width(420.0).show(ctx, |ui| {
            egui::Grid::new("settings_grid").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                ui.label(tr("Language"));
                egui::ComboBox::from_id_source("language").selected_text(st.language.label()).show_ui(ui, |ui| {
                    for lang in crate::i18n::Language::ALL {
                        if ui.selectable_value(&mut st.language, lang, lang.label()).changed() {
                            crate::i18n::set(lang);
                            changed = true;
                        }
                    }
                });
                ui.end_row();
                ui.label(tr("Window theme"));
                ui.horizontal(|ui| {
                    changed |= ui.selectable_value(&mut st.dark, true, tr("🌙 Dark")).changed();
                    changed |= ui.selectable_value(&mut st.dark, false, tr("☀ Light")).changed();
                });
                ui.end_row();
                ui.label(tr("Terminal colours"));
                egui::ComboBox::from_id_source("scheme").selected_text(st.scheme.label()).show_ui(ui, |ui| {
                    for sc in SchemeName::ALL {
                        changed |= ui.selectable_value(&mut st.scheme, sc, sc.label()).changed();
                    }
                });
                ui.end_row();
                ui.label(tr("Text size"));
                changed |= ui.add(egui::Slider::new(&mut st.font_size, 8.0..=28.0).step_by(1.0)).changed();
                ui.end_row();
                ui.label(tr("Terminal font"));
                egui::ComboBox::from_id_source("termfont").selected_text(st.term_font.label()).show_ui(ui, |ui| {
                    for f in crate::fonts::TermFont::ALL.into_iter().filter(|f| f.available()) {
                        changed |= ui.selectable_value(&mut st.term_font, f, f.label()).changed();
                    }
                });
                ui.end_row();
                ui.label(tr("Line spacing"));
                changed |= ui
                    .add(egui::Slider::new(&mut st.line_spacing, 0.8..=1.6).step_by(0.05).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)))
                    .on_hover_text(tr("Smaller values join the lines of drawings made with characters (banners, boxes)"))
                    .changed();
                ui.end_row();
                ui.label(tr("Default terminal"));
                egui::ComboBox::from_id_source("defshell").selected_text(st.default_shell.label()).show_ui(ui, |ui| {
                    for sh in LocalShell::all() {
                        changed |= ui.selectable_value(&mut st.default_shell, sh, sh.label()).changed();
                    }
                });
                ui.end_row();
                ui.label(tr("History lines"));
                changed |= ui.add(egui::DragValue::new(&mut st.scrollback).clamp_range(100..=100000).speed(100)).changed();
                ui.end_row();
            });
            ui.add_space(6.0);
            changed |= ui.checkbox(&mut st.copy_on_select, tr("Copy text as soon as it is selected")).changed();
            changed |= ui.checkbox(&mut st.paste_on_right_click, tr("Paste with a right-click")).changed();
            changed |= ui.checkbox(&mut st.confirm_close, tr("Ask before closing a running terminal")).changed();
            changed |= ui
                .checkbox(&mut st.readable_colors, tr("Keep text readable on coloured backgrounds"))
                .on_hover_text(tr("Shows the text in black or white when its colour would be hard to read on the background (for example folders listed by ls on green)"))
                .changed();
            ui.add_space(6.0);
            ui.label(RichText::new(tr("History lines apply to terminals opened from now on.")).size(11.0).color(theme::muted(st.dark)));
            ui.separator();
            ui.label(RichText::new(tr("Your sessions and settings are saved in:")).strong());
            ui.add(egui::Label::new(RichText::new(&file).monospace().size(11.5)).wrap(true));
            ui.horizontal(|ui| {
                want_folder = ui.button(tr("🗁 Open folder")).clicked();
                want_export = ui.button(tr("⬆ Export…")).clicked();
                want_import = ui.button(tr("⬇ Import…")).clicked();
            });
            ui.label(RichText::new(tr("To use them on another computer, export here and import there.")).size(11.0).color(theme::muted(st.dark)));
        });
        if changed {
            self.save();
        }
        self.show_settings = open;
        if want_folder {
            self.open_settings_folder();
        }
        if want_export {
            self.show_export = true;
        }
        if want_import {
            self.import_sessions();
        }
    }

    fn rename_tab_dialog(&mut self, ctx: &egui::Context) {
        let Some((id, mut name)) = self.renaming.take() else { return };
        let mut open = true;
        let mut done = false;
        let mut cancel = false;
        let muted = theme::muted(self.cfg.settings.dark);
        egui::Window::new(tr("Rename tab"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 120.0))
            .show(ctx, |ui| {
                let te = ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY).hint_text(tr("Name for this tab")));
                if !te.has_focus() && !te.lost_focus() {
                    te.request_focus();
                }
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    done = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                }
                ui.label(RichText::new(tr("Leave it empty to go back to the automatic name.")).size(11.5).color(muted));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(tr("Save")).color(Color32::WHITE)).fill(ACCENT)).clicked() {
                        done = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if done {
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                let n = name.trim();
                t.label = if n.is_empty() { None } else { Some(n.to_string()) };
            }
            self.focus_term = true;
        } else if open && !cancel {
            self.renaming = Some((id, name));
        } else {
            self.focus_term = true;
        }
    }

    fn export_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_export {
            return;
        }
        let mut open = true;
        let mut go = false;
        let mut cancel = false;
        let muted = theme::muted(self.cfg.settings.dark);
        egui::Window::new(tr("Export sessions"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(crate::i18n::f(
                    tr("Saves your {} sessions, {} tunnels, macros and preferences to one file. On the other computer, open RustTerm and use Sessions › Import sessions."),
                    &[&self.cfg.sessions.len(), &self.cfg.tunnels.len()],
                ));
                ui.add_space(8.0);
                ui.checkbox(&mut self.export_passwords, tr("Include saved passwords"));
                if self.export_passwords {
                    ui.label(RichText::new(tr("⚠ Passwords are written to the file as plain text. Keep it safe and delete it after importing.")).size(12.0).color(ORANGE));
                }
                ui.label(RichText::new(tr("Private key files are not copied: also copy your .ssh folder if your sessions use keys.")).size(12.0).color(muted));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    go = ui.add(egui::Button::new(RichText::new(tr("⬆ Export…")).color(Color32::WHITE)).fill(ACCENT)).clicked();
                    cancel = ui.button(tr("Cancel")).clicked();
                });
            });
        self.show_export = open && !go && !cancel;
        if go {
            self.export_sessions();
        }
    }

    fn tunnels_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_tunnels {
            return;
        }
        let muted = theme::muted(self.cfg.settings.dark);
        let mut open = true;
        let mut delete = None;
        let defs = self.cfg.tunnels.clone();
        egui::Window::new(tr("🔀 SSH tunnels")).open(&mut open).collapsible(false).default_width(660.0).show(ctx, |ui| {
            ui.label(RichText::new(tr("Forward ports through an SSH server. Tunnels keep running while this window is closed.")).color(muted));
            ui.add_space(6.0);
            if defs.is_empty() {
                ui.add_space(8.0);
                ui.label(tr("No tunnels yet."));
            } else {
                egui::Grid::new("tunnels_grid").num_columns(5).striped(true).spacing([14.0, 8.0]).show(ui, |ui| {
                    for h in [tr("Status"), tr("Name"), tr("Forwarding"), tr("Through"), ""] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for d in &defs {
                        let (running, has_run) = match self.tunnel_runs.iter_mut().find(|r| r.def_id == d.id) {
                            Some(r) => (!r.term.is_exited(), true),
                            None => (false, false),
                        };
                        let (label, col) = if running {
                            (tr("▶ running"), GREEN)
                        } else if has_run {
                            (tr("⏹ stopped (see console)"), RED)
                        } else {
                            (tr("⏹ stopped"), muted)
                        };
                        ui.label(RichText::new(label).color(col));
                        ui.label(format!("[{}] {}", d.kind.short(), d.name));
                        ui.label(RichText::new(d.describe()).monospace().size(12.0));
                        ui.label(format!("{}@{}:{}", d.ssh_user, d.ssh_host, d.ssh_port));
                        ui.horizontal(|ui| {
                            if running {
                                if ui.button(tr("⏹ Stop")).clicked() {
                                    self.actions.push(Action::StopTunnel(d.id));
                                }
                            } else {
                                let b = egui::Button::new(RichText::new(tr("▶ Start")).color(Color32::WHITE)).fill(GREEN);
                                if ui.add(b).clicked() {
                                    self.actions.push(Action::StartTunnel(d.id));
                                }
                            }
                            if let Some(r) = self.tunnel_runs.iter_mut().find(|r| r.def_id == d.id) {
                                if ui.button(tr("🖵 Console")).on_hover_text(tr("See the connection output and answer prompts")).clicked() {
                                    r.console = !r.console;
                                }
                            }
                            if ui.button("✏").on_hover_text(tr("Edit")).clicked() {
                                self.tunnel_editor = Some((d.clone(), false));
                            }
                            if ui.button("🗑").on_hover_text(tr("Delete")).clicked() {
                                delete = Some(d.id);
                            }
                        });
                        ui.end_row();
                    }
                });
            }
            ui.add_space(10.0);
            let b = egui::Button::new(RichText::new(tr("✚ New tunnel")).color(Color32::WHITE)).fill(ACCENT);
            if ui.add(b).clicked() {
                self.tunnel_editor = Some((TunnelDef::default(), true));
            }
        });
        if let Some(id) = delete {
            self.tunnel_runs.retain(|r| r.def_id != id);
            self.cfg.tunnels.retain(|t| t.id != id);
            self.save();
        }
        self.show_tunnels = open;
    }

    fn tunnel_editor_dialog(&mut self, ctx: &egui::Context) {
        let muted = theme::muted(self.cfg.settings.dark);
        let sessions: Vec<Session> = self.cfg.sessions.iter().filter(|s| s.kind == SessionKind::Ssh).cloned().collect();
        let Some((t, is_new)) = &mut self.tunnel_editor else { return };
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        egui::Window::new(if *is_new { tr("New tunnel") } else { tr("Edit tunnel") })
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                egui::Grid::new("tgrid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label(tr("Name"));
                    ui.add(egui::TextEdit::singleline(&mut t.name).hint_text(tr("e.g. Database")).desired_width(260.0));
                    ui.end_row();
                    ui.label(tr("Type"));
                    egui::ComboBox::from_id_source("tkind").selected_text(t.kind.label()).show_ui(ui, |ui| {
                        for k in TunnelKind::ALL {
                            ui.selectable_value(&mut t.kind, k, k.label());
                        }
                    });
                    ui.end_row();
                    ui.label(if t.kind == TunnelKind::Remote { tr("Port on the server") } else { tr("Port on this PC") });
                    ui.add(egui::DragValue::new(&mut t.listen_port).clamp_range(1..=65535));
                    ui.end_row();
                    if t.kind != TunnelKind::Dynamic {
                        ui.label(tr("Destination host"));
                        ui.add(egui::TextEdit::singleline(&mut t.dest_host).desired_width(260.0));
                        ui.end_row();
                        ui.label(tr("Destination port"));
                        ui.add(egui::DragValue::new(&mut t.dest_port).clamp_range(1..=65535));
                        ui.end_row();
                    }
                    ui.label(RichText::new(tr("SSH server")).strong());
                    if sessions.is_empty() {
                        ui.label("");
                    } else {
                        egui::ComboBox::from_id_source("tsess").selected_text(tr("copy from a saved session")).show_ui(ui, |ui| {
                            for s in &sessions {
                                if ui.selectable_label(false, s.display_name()).clicked() {
                                    t.ssh_host = s.host.clone();
                                    t.ssh_port = s.port;
                                    t.ssh_user = s.user.clone();
                                    t.key_path = s.key_path.clone();
                                    t.password = s.password.clone();
                                }
                            }
                        });
                    }
                    ui.end_row();
                    ui.label(tr("Server"));
                    ui.add(egui::TextEdit::singleline(&mut t.ssh_host).desired_width(260.0));
                    ui.end_row();
                    ui.label(tr("User name"));
                    ui.add(egui::TextEdit::singleline(&mut t.ssh_user).desired_width(260.0));
                    ui.end_row();
                    ui.label(tr("SSH port"));
                    ui.add(egui::DragValue::new(&mut t.ssh_port).clamp_range(1..=65535));
                    ui.end_row();
                    ui.label(tr("Private key"));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut t.key_path).hint_text(tr("optional")).desired_width(180.0));
                        if ui.button(tr("Browse…")).clicked() {
                            if let Some(f) = rfd::FileDialog::new().pick_file() {
                                t.key_path = f.display().to_string();
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Saved password"));
                    ui.add(egui::TextEdit::singleline(&mut t.password).password(true).hint_text(tr("optional")).desired_width(260.0));
                    ui.end_row();
                });
                ui.checkbox(&mut t.autostart, tr("Start when the app opens"));
                ui.label(RichText::new(crate::i18n::f(tr("Preview: {}"), &[&t.describe()])).monospace().size(12.0).color(muted));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new(tr("Save")).color(Color32::WHITE)).fill(ACCENT);
                    if ui.add_enabled(!t.ssh_host.trim().is_empty(), b).clicked() {
                        save = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if save {
            if let Some((mut t, is_new)) = self.tunnel_editor.take() {
                if t.name.trim().is_empty() {
                    t.name = crate::i18n::f(tr("Tunnel {}"), &[&t.listen_port]);
                }
                if is_new {
                    t.id = self.cfg.new_id();
                    self.cfg.tunnels.push(t);
                } else if let Some(x) = self.cfg.tunnels.iter_mut().find(|x| x.id == t.id) {
                    *x = t;
                }
                self.save();
            }
        } else if !open {
            self.tunnel_editor = None;
        }
    }

    fn tunnel_consoles(&mut self, ctx: &egui::Context) {
        let scheme = Scheme::get(self.cfg.settings.scheme);
        let names: Vec<(u64, String)> = self.cfg.tunnels.iter().map(|t| (t.id, t.name.clone())).collect();
        for r in &mut self.tunnel_runs {
            if !r.console {
                continue;
            }
            let name = names.iter().find(|(i, _)| *i == r.def_id).map(|(_, n)| n.clone()).unwrap_or_default();
            let mut open = true;
            let mut typed = vec![];
            let mut copied = None;
            egui::Window::new(crate::i18n::f(tr("Tunnel console — {}"), &[&name]))
                .id(egui::Id::new(("tconsole", r.def_id)))
                .open(&mut open)
                .default_size(vec2(620.0, 300.0))
                .resizable(true)
                .show(ctx, |ui| {
                    let size = vec2(ui.available_width().max(400.0), ui.available_height().max(220.0));
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    let out = r.term.ui(ui, rect, egui::Id::new(("tterm", r.def_id)), &scheme, &crate::terminal::Look { font: egui::FontId::new(13.0, self.cfg.settings.term_font.family()), ..crate::terminal::Look::from_settings(&self.cfg.settings) }, true, true, false);
                    typed = out.typed;
                    copied = out.copied;
                });
            if let Some(t) = copied {
                ctx.output_mut(|o| o.copied_text = t);
            }
            r.term.write(&typed);
            r.console = open;
        }
    }

    fn scanner_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_scanner {
            return;
        }
        let muted = theme::muted(self.cfg.settings.dark);
        let mut open = true;
        let sc = &mut self.scanner;
        egui::Window::new(tr("📡 Port scanner")).open(&mut open).collapsible(false).default_width(380.0).show(ctx, |ui| {
            let running = sc.running.load(std::sync::atomic::Ordering::SeqCst);
            egui::Grid::new("scan_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                ui.label(tr("Host"));
                ui.add(egui::TextEdit::singleline(&mut sc.host).desired_width(220.0));
                ui.end_row();
                ui.label(tr("Ports"));
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut sc.from).clamp_range(1..=65535));
                    ui.label(tr("to"));
                    ui.add(egui::DragValue::new(&mut sc.to).clamp_range(1..=65535));
                });
                ui.end_row();
                ui.label(tr("Wait per port"));
                ui.add(egui::DragValue::new(&mut sc.timeout_ms).clamp_range(50..=5000).suffix(" ms"));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                if running {
                    if ui.button(tr("⏹ Stop")).clicked() {
                        sc.stop();
                    }
                } else {
                    let b = egui::Button::new(RichText::new(tr("▶ Scan")).color(Color32::WHITE)).fill(ACCENT);
                    if ui.add(b).clicked() {
                        sc.start(ui.ctx());
                    }
                }
                if sc.total > 0 {
                    let done = sc.done.load(std::sync::atomic::Ordering::SeqCst);
                    ui.add(
                        egui::ProgressBar::new(done as f32 / sc.total as f32)
                            .desired_width(180.0)
                            .text(format!("{}/{}", done, sc.total)),
                    );
                }
            });
            if let Some(e) = &sc.error {
                ui.label(RichText::new(e).color(RED));
            }
            ui.separator();
            let open_ports = sc.open.lock().unwrap().clone();
            if open_ports.is_empty() {
                let msg = if sc.total > 0 && !running { tr("No open ports found.") } else { tr("Open ports will be listed here.") };
                ui.label(RichText::new(msg).color(muted));
            }
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for p in open_ports {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▶").color(GREEN));
                        ui.label(RichText::new(format!("{:>5}", p)).monospace().strong());
                        ui.label(RichText::new(service_name(p)).color(muted));
                    });
                }
            });
        });
        self.show_scanner = open;
    }

    fn macro_dialog(&mut self, ctx: &egui::Context) {
        let Some((m, _)) = &mut self.macro_editor else { return };
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        egui::Window::new(tr("Macro"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(tr("Name"));
                ui.add(egui::TextEdit::singleline(&mut m.name).desired_width(360.0));
                ui.label(tr("Commands (one per line; Enter is pressed after each)"));
                ui.add(egui::TextEdit::multiline(&mut m.text).font(egui::TextStyle::Monospace).desired_rows(6).desired_width(360.0));
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new(tr("Save")).color(Color32::WHITE)).fill(ACCENT);
                    if ui.add_enabled(!m.text.trim().is_empty(), b).clicked() {
                        save = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if save {
            if let Some((mut m, idx)) = self.macro_editor.take() {
                m.text = m.text.trim_end().to_string();
                if m.name.trim().is_empty() {
                    m.name = m.text.lines().next().unwrap_or(tr("Macro")).to_string();
                }
                match idx {
                    Some(i) if i < self.cfg.macros.len() => self.cfg.macros[i] = m,
                    _ => self.cfg.macros.push(m),
                }
                self.save();
            }
        } else if !open {
            self.macro_editor = None;
        }
    }

    fn about_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let muted = theme::muted(self.cfg.settings.dark);
        let mut open = true;
        let mut ok = false;
        egui::Window::new(tr("About RustTerm"))
            .id(egui::Id::new("about_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_min_width(380.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                    ui.painter().rect_filled(rect, 14.0, ACCENT);
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, ">_", egui::FontId::monospace(26.0), Color32::WHITE);
                    ui.add_space(8.0);
                    ui.label(RichText::new("RustTerm").size(24.0).strong());
                    ui.label(RichText::new(crate::i18n::f(tr("Version {}"), &[&env!("CARGO_PKG_VERSION")])).color(muted));
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr("Terminals, SSH, file transfer and tunnels in one window")).color(muted));
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                egui::Grid::new("about_grid").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
                    ui.label(RichText::new(tr("Developer")).strong());
                    ui.label("Alexandre Souza");
                    ui.end_row();
                    ui.label(RichText::new(tr("Website")).strong());
                    ui.hyperlink_to("www.uaio.com.br", "https://www.uaio.com.br");
                    ui.end_row();
                    ui.label(RichText::new(tr("Instagram")).strong());
                    ui.hyperlink_to("@alexandre.souza.eng", "https://www.instagram.com/alexandre.souza.eng");
                    ui.end_row();
                    ui.label(RichText::new(tr("E-mail")).strong());
                    ui.hyperlink_to("alexandre@uaio.com.br", "mailto:alexandre@uaio.com.br");
                    ui.end_row();
                });
                ui.add_space(10.0);
                ui.label(RichText::new(tr("Built with Rust and egui.")).size(11.0).color(muted));
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    let b = egui::Button::new(RichText::new(tr("OK")).color(Color32::WHITE)).fill(ACCENT).min_size(vec2(90.0, 0.0));
                    if ui.add(b).clicked() {
                        ok = true;
                    }
                });
            });
        self.show_about = open && !ok;
    }

    fn help_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let mut open = true;
        egui::Window::new(tr("Shortcuts and tips")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            egui::Grid::new("help").num_columns(2).spacing([20.0, 6.0]).striped(true).show(ui, |ui| {
                for (k, v) in [
                    ("Ctrl+Shift+T", tr("New local terminal")),
                    ("Ctrl+Shift+N", tr("New session")),
                    ("Ctrl+Shift+W", tr("Close tab")),
                    ("Ctrl+Shift+⬅ / ➡", tr("Previous / next tab")),
                    ("Ctrl+Shift+M", tr("MultiExec on / off")),
                    (tr("Select with the mouse"), tr("Copy")),
                    (tr("Right-click, Ctrl+V, Shift+Insert"), tr("Paste")),
                    (tr("Ctrl+C with a selection"), tr("Copy (otherwise interrupts)")),
                    (tr("Mouse wheel"), tr("Scroll back through history")),
                    (tr("Ctrl+S in the editor"), tr("Save the remote file")),
                ] {
                    ui.label(RichText::new(k).monospace().strong());
                    ui.label(v);
                    ui.end_row();
                }
            });
            ui.add_space(6.0);
            ui.label(tr("SSH connections use the OpenSSH client that comes with Windows."));
        });
        self.show_help = open;
    }

    fn close_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.confirm_close else { return };
        let mut decision = None;
        egui::Window::new(tr("Close this tab?"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(tr("It is still running (or has unsaved changes). Close it anyway?"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new(tr("Close")).color(Color32::WHITE)).fill(RED);
                    if ui.add(b).clicked() {
                        decision = Some(true);
                    }
                    if ui.button(tr("Keep open")).clicked() {
                        decision = Some(false);
                    }
                });
            });
        match decision {
            Some(true) => {
                self.confirm_close = None;
                self.close_tab(id);
            }
            Some(false) => {
                self.confirm_close = None;
                self.focus_term = true;
            }
            None => {}
        }
    }
}
