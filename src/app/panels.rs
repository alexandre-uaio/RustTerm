//! Side panels: the rail of icons, sessions tree, remote files, tools and macros.

use std::collections::BTreeMap;

use egui::{vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Ui};

use super::{Action, App, SideTab, TabKind};
use crate::config::{LocalShell, Macro, Session, SessionKind};
use crate::sftp::{self, human_size, perm_string};
use crate::theme::{self, ACCENT, ACCENT_SOFT, GREEN, ORANGE, RED};
use crate::widgets::*;
use crate::i18n::tr;

impl App {
    pub(super) fn side_rail(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            for (tab, icon, tip) in [
                (SideTab::Sessions, "🖧", tr("Sessions")),
                (SideTab::Files, "🗀", tr("Remote files (SFTP)")),
                (SideTab::Tools, "🔧", tr("Tools")),
                (SideTab::Macros, "⚡", tr("Macros")),
            ] {
                let on = self.side == tab && self.cfg.settings.show_side_panel;
                let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                if on {
                    ui.painter().rect_filled(rect, 6.0, ACCENT_SOFT);
                    ui.painter().rect_filled(Rect::from_min_size(rect.left_top() + vec2(-4.0, 6.0), vec2(3.0, 24.0)), 1.0, ACCENT);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 6.0, ui.visuals().widgets.hovered.weak_bg_fill);
                }
                let col = if on { ACCENT } else { ui.visuals().text_color() };
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(18.0), col);
                let resp = resp.on_hover_text(tip);
                if resp.clicked() {
                    if self.side == tab {
                        self.cfg.settings.show_side_panel = !self.cfg.settings.show_side_panel;
                    } else {
                        self.side = tab;
                        self.cfg.settings.show_side_panel = true;
                    }
                }
                ui.add_space(4.0);
            }
        });
    }

    pub(super) fn side_content(&mut self, ui: &mut Ui) {
        match self.side {
            SideTab::Sessions => self.sessions_panel(ui),
            SideTab::Files => self.files_panel(ui),
            SideTab::Tools => self.tools_panel(ui),
            SideTab::Macros => self.macros_panel(ui),
        }
    }

    fn sessions_panel(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        let muted = theme::muted(dark);
        ui.horizontal(|ui| {
            panel_header(ui, tr("Sessions"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(tr("✚ New")).on_hover_text(tr("New session")).clicked() {
                    self.actions.push(Action::NewSession);
                }
            });
        });
        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text(tr("🔍 Filter sessions")).desired_width(f32::INFINITY));
        ui.add_space(4.0);
        let filter = self.filter.to_lowercase();
        let mut folders: BTreeMap<String, Vec<Session>> = BTreeMap::new();
        for s in &self.cfg.sessions {
            let hit = filter.is_empty()
                || s.display_name().to_lowercase().contains(&filter)
                || s.subtitle().to_lowercase().contains(&filter);
            if !hit {
                continue;
            }
            let f = if s.folder.trim().is_empty() { tr("User sessions").to_string() } else { s.folder.trim().to_string() };
            folders.entry(f).or_default().push(s.clone());
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if folders.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new(tr("No sessions found. Click “✚ New” to add a server.")).color(muted));
            }
            for (folder, list) in folders {
                egui::CollapsingHeader::new(RichText::new(format!("🗁 {}", folder)).strong())
                    .id_source(("folder", &folder))
                    .default_open(true)
                    .show(ui, |ui| {
                        for s in list {
                            let r = session_row(ui, &s, dark);
                            if r.double_clicked() {
                                self.actions.push(Action::OpenSession(s.clone()));
                            }
                            r.context_menu(|ui| {
                                if ui.button(tr("▶  Connect")).clicked() {
                                    self.actions.push(Action::OpenSession(s.clone()));
                                    ui.close_menu();
                                }
                                if ui.button(tr("✏  Edit")).clicked() {
                                    self.actions.push(Action::EditSession(s.id));
                                    ui.close_menu();
                                }
                                if ui.button(tr("🗋  Duplicate")).clicked() {
                                    self.actions.push(Action::DuplicateSession(s.id));
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button(RichText::new(tr("🗑  Delete")).color(RED)).clicked() {
                                    self.actions.push(Action::DeleteSession(s.id));
                                    ui.close_menu();
                                }
                            });
                        }
                    });
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("Double-click to connect · right-click for more")).size(11.0).color(muted));
        });
    }

    fn files_panel(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        let muted = theme::muted(dark);
        let ctx = ui.ctx().clone();
        panel_header(ui, tr("Remote files"));
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        let TabKind::Term { session, sftp: client, sftp_password, .. } = &mut tab.kind else {
            ui.add_space(10.0);
            ui.label(RichText::new(tr("Open an SSH session: its files appear here, ready to download, upload, rename or edit.")).color(muted));
            return;
        };
        if session.kind != SessionKind::Ssh {
            ui.add_space(10.0);
            ui.label(RichText::new(tr("The file browser works with SSH sessions. This tab is a local terminal.")).color(muted));
            return;
        }
        let state = client.as_ref().map(|c| match &c.state {
            sftp::State::Connected => 2,
            sftp::State::Connecting => 1,
            sftp::State::Failed(_) => 0,
        });
        if state != Some(2) {
            ui.label(RichText::new(session.subtitle()).strong());
            if state == Some(1) {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Connecting…"));
                });
                return;
            }
            if let Some(sftp::Client { state: sftp::State::Failed(e), .. }) = client {
                ui.label(RichText::new(format!("⚠ {}", e)).color(ORANGE));
            }
            ui.add_space(6.0);
            ui.label(tr("Password (or key passphrase):"));
            let r = ui.add(egui::TextEdit::singleline(sftp_password).password(true).desired_width(f32::INFINITY));
            let b = egui::Button::new(RichText::new(tr("🗀 Open file browser")).color(Color32::WHITE)).fill(ACCENT);
            let go = ui.add(b).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
            if go {
                let pw = if sftp_password.is_empty() { session.password.clone() } else { sftp_password.clone() };
                *client = Some(sftp::Client::connect(sftp_info(session, &pw), &ctx));
            }
            ui.add_space(6.0);
            ui.label(RichText::new(tr("Keys in your .ssh folder and the SSH agent are tried first.")).size(11.0).color(muted));
            return;
        }
        let Some(c) = client.as_mut() else { return };

        // toolbar
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if ui.small_button("⬆").on_hover_text(tr("Parent folder")).clicked() {
                let p = sftp::parent(&c.cwd);
                c.list(&p);
            }
            if ui.small_button("⟳").on_hover_text(tr("Refresh")).clicked() {
                let p = c.cwd.clone();
                c.list(&p);
            }
            if ui.small_button("🏠").on_hover_text(tr("Home folder")).clicked() {
                c.list(".");
            }
            if ui.small_button("✚🗀").on_hover_text(tr("New folder")).clicked() {
                c.new_folder = Some(String::new());
            }
            if ui.small_button("⬆").on_hover_text(tr("Upload files here")).clicked() {
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    let dir = c.cwd.clone();
                    for f in files {
                        c.send(sftp::Cmd::Upload { local: f, remote_dir: dir.clone() });
                    }
                    c.status = tr("Uploading…").into();
                }
            }
            let sel = c.selected.clone().and_then(|n| c.entries.iter().find(|e| e.name == n).cloned());
            let is_file = sel.as_ref().map_or(false, |e| !e.is_dir);
            if ui.add_enabled(is_file, egui::Button::new("⬇").small()).on_hover_text(tr("Download")).clicked() {
                if let Some(e) = &sel {
                    download(c, e);
                }
            }
            if ui.add_enabled(sel.is_some(), egui::Button::new("✏").small()).on_hover_text(tr("Rename")).clicked() {
                if let Some(e) = &sel {
                    c.rename = Some((e.name.clone(), e.name.clone()));
                }
            }
            if ui.add_enabled(sel.is_some(), egui::Button::new("🗑").small()).on_hover_text(tr("Delete")).clicked() {
                if let Some(e) = &sel {
                    c.confirm_delete = Some((e.name.clone(), e.is_dir));
                }
            }
            if c.busy > 0 {
                ui.spinner();
            }
        });
        let pr = ui.add(egui::TextEdit::singleline(&mut c.path_edit).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
        if pr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let p = c.path_edit.clone();
            c.list(&p);
        }

        // inline prompts
        if let Some(name) = &mut c.new_folder {
            let mut done = None;
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(name).hint_text(tr("Folder name")).desired_width(140.0));
                if ui.small_button(tr("Create")).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                    done = Some(true);
                }
                if ui.small_button("✖").clicked() {
                    done = Some(false);
                }
            });
            if let Some(ok) = done {
                let n = name.trim().to_string();
                c.new_folder = None;
                if ok && !n.is_empty() {
                    let p = sftp::join(&c.cwd, &n);
                    c.send(sftp::Cmd::Mkdir(p));
                }
            }
        }
        if let Some((old, new)) = &mut c.rename {
            let mut done = None;
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(new).desired_width(140.0));
                if ui.small_button(tr("Rename")).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                    done = Some(true);
                }
                if ui.small_button("✖").clicked() {
                    done = Some(false);
                }
            });
            if let Some(ok) = done {
                let (o, n) = (old.clone(), new.trim().to_string());
                c.rename = None;
                if ok && !n.is_empty() && n != o {
                    let from = sftp::join(&c.cwd, &o);
                    let to = sftp::join(&c.cwd, &n);
                    c.send(sftp::Cmd::Rename { from, to });
                }
            }
        }
        if let Some((name, is_dir)) = c.confirm_delete.clone() {
            ui.horizontal_wrapped(|ui| {
                let what = crate::i18n::f(tr("Delete “{}”{}?"), &[&name, &if is_dir { tr(" and everything inside") } else { "" }]);
                ui.label(RichText::new(what).color(RED));
                if ui.small_button(tr("Delete")).clicked() {
                    let p = sftp::join(&c.cwd, &name);
                    c.send(sftp::Cmd::Delete { path: p, is_dir });
                    c.confirm_delete = None;
                }
                if ui.small_button(tr("Cancel")).clicked() {
                    c.confirm_delete = None;
                }
            });
        }

        ui.separator();
        let entries = c.entries.clone();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height((ui.available_height() - 48.0).max(60.0))
            .show(ui, |ui| {
                if c.cwd != "/" {
                    let r = file_row(ui, "🗀", "..", "", false, dark);
                    if r.double_clicked() {
                        let p = sftp::parent(&c.cwd);
                        c.list(&p);
                    }
                }
                for e in &entries {
                    let selected = c.selected.as_deref() == Some(e.name.as_str());
                    let size = if e.is_dir { String::new() } else { human_size(e.size) };
                    let when = if e.mtime > 0 {
                        chrono::DateTime::from_timestamp(e.mtime as i64, 0)
                            .map(|d| format!("  ·  {}", d.format("%Y-%m-%d %H:%M")))
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let r = file_row(ui, if e.is_dir { "🗀" } else { "📄" }, &e.name, &size, selected, dark)
                        .on_hover_text(format!("{}\n{}{}", e.name, perm_string(e.perm), when));
                    if r.clicked() {
                        c.selected = Some(e.name.clone());
                    }
                    if r.double_clicked() {
                        open_entry(c, e);
                    }
                    r.context_menu(|ui| {
                        c.selected = Some(e.name.clone());
                        if ui.button(if e.is_dir { tr("🗁  Open") } else { tr("📝  Edit") }).clicked() {
                            open_entry(c, e);
                            ui.close_menu();
                        }
                        if !e.is_dir && ui.button(tr("⬇  Download…")).clicked() {
                            download(c, e);
                            ui.close_menu();
                        }
                        if ui.button(tr("✏  Rename")).clicked() {
                            c.rename = Some((e.name.clone(), e.name.clone()));
                            ui.close_menu();
                        }
                        if ui.button(RichText::new(tr("🗑  Delete")).color(RED)).clicked() {
                            c.confirm_delete = Some((e.name.clone(), e.is_dir));
                            ui.close_menu();
                        }
                    });
                }
            });
        ui.separator();
        ui.label(RichText::new(&c.status).size(11.0).color(muted));
        ui.label(RichText::new(tr("Drop files on the window to upload them here.")).size(11.0).color(muted));
    }

    fn tools_panel(&mut self, ui: &mut Ui) {
        let muted = theme::muted(self.cfg.settings.dark);
        panel_header(ui, tr("Tools"));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new(tr("LOCAL TERMINALS")).size(11.0).color(muted));
            for shell in LocalShell::all() {
                if wide_button(ui, "🖥", shell.label()).clicked() {
                    self.actions.push(Action::NewLocal(shell));
                }
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("NETWORK")).size(11.0).color(muted));
            if wide_button(ui, "🔀", tr("SSH tunnels")).clicked() {
                self.show_tunnels = true;
            }
            if wide_button(ui, "📡", tr("Port scanner")).clicked() {
                self.show_scanner = true;
            }
            if wide_button(ui, "📶", tr("Ping a host")).clicked() {
                let target = if self.quick.trim().is_empty() { "8.8.8.8".to_string() } else { self.quick.trim().to_string() };
                let target = target.rsplit('@').next().unwrap_or(&target).split(':').next().unwrap_or("").to_string();
                let cmd = if cfg!(windows) { format!("ping -t {}", target) } else { format!("ping {}", target) };
                self.actions.push(Action::OpenCommand(crate::i18n::f(tr("Ping {}"), &[&target]), cmd));
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("KEYS")).size(11.0).color(muted));
            if wide_button(ui, "🔑", tr("Generate an SSH key")).clicked() {
                self.actions.push(Action::OpenCommand(tr("SSH key generator").into(), keygen_command()));
            }
            if wide_button(ui, "🗁", tr("Open my .ssh folder")).clicked() {
                if let Some(h) = dirs::home_dir() {
                    let p = h.join(".ssh");
                    let _ = std::fs::create_dir_all(&p);
                    open_folder(&p);
                }
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("THIS APP")).size(11.0).color(muted));
            if wide_button(ui, "⚙", tr("Preferences")).clicked() {
                self.show_settings = true;
            }
            if wide_button(ui, "🗁", tr("Open settings folder")).clicked() {
                self.open_settings_folder();
            }
            if wide_button(ui, "⬆", tr("Export sessions…")).clicked() {
                self.show_export = true;
            }
            if wide_button(ui, "⬇", tr("Import sessions…")).clicked() {
                self.import_sessions();
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("Ping uses the address typed in Quick connect.")).size(11.0).color(muted));
        });
    }

    fn macros_panel(&mut self, ui: &mut Ui) {
        let muted = theme::muted(self.cfg.settings.dark);
        ui.horizontal(|ui| {
            panel_header(ui, tr("Macros"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(tr("✚ New")).clicked() {
                    self.macro_editor = Some((Macro::default(), None));
                }
            });
        });
        ui.label(RichText::new(tr("Saved commands sent with one click. With MultiExec on, they go to every terminal.")).size(11.0).color(muted));
        ui.add_space(4.0);
        let mut delete = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (i, m) in self.cfg.macros.iter().enumerate() {
                egui::Frame::none()
                    .fill(ui.visuals().faint_bg_color)
                    .rounding(6.0)
                    .inner_margin(egui::Margin::same(6.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let play = egui::Button::new(RichText::new("▶").color(Color32::WHITE)).fill(GREEN);
                            if ui.add(play).on_hover_text(tr("Send to terminal")).clicked() {
                                let mut t = m.text.lines().collect::<Vec<_>>().join("\r");
                                t.push('\r');
                                self.actions.push(Action::SendText(t));
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&m.name).strong());
                                let first = m.text.lines().next().unwrap_or("");
                                ui.label(RichText::new(first).monospace().size(11.0).color(muted));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("🗑").clicked() {
                                    delete = Some(i);
                                }
                                if ui.small_button("✏").clicked() {
                                    self.macro_editor = Some((m.clone(), Some(i)));
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        });
        if let Some(i) = delete {
            self.cfg.macros.remove(i);
            self.save();
        }
    }
}

fn panel_header(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).size(15.0).strong());
    ui.add_space(2.0);
}
