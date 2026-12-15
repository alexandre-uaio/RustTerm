//! The main window: menu bar, toolbar, side panel (sessions, files, tools,
//! macros), tabs with terminals in split layouts, and the dialogs.

mod demo;
mod dialogs;
mod panels;

pub use demo::Launch;

use std::path::PathBuf;
use std::time::Instant;

use egui::{vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Rounding, Sense, Stroke, Ui};

use crate::config::{Config, LocalShell, Macro, Session, SessionKind, TunnelDef};
use crate::sftp;
use crate::terminal::{TermOutput, Terminal};
use crate::theme::{self, Scheme, ACCENT, ACCENT_SOFT, GREEN, ORANGE, RED};
use crate::tools::PortScanner;
use crate::widgets::*;
use crate::i18n::tr;

pub use crate::widgets::window_icon;

enum TabKind {
    Home,
    Term {
        term: Terminal,
        session: Session,
        sftp: Option<sftp::Client>,
        sftp_password: String,
    },
    Editor {
        path: String,
        owner: u64,
        text: String,
        saved: String,
    },
}

struct Tab {
    id: u64,
    kind: TabKind,
    /// Name the person gave this tab (replaces the automatic title).
    label: Option<String>,
}

impl Tab {
    /// The title shown on the tab and on split-pane headers.
    fn title(&self) -> String {
        if let Some(l) = &self.label {
            return l.clone();
        }
        match &self.kind {
            TabKind::Home => tr("Home").to_string(),
            TabKind::Term { term, session, .. } => {
                let live = term.title();
                let name = session.display_name();
                if live.is_empty() || live == name || live.len() > 40 {
                    name
                } else {
                    format!("{} — {}", name, live)
                }
            }
            TabKind::Editor { path, text, saved, .. } => {
                let name = path.rsplit('/').next().unwrap_or(path).to_string();
                if text != saved {
                    format!("{} •", name)
                } else {
                    name
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum SplitMode {
    Single,
    Columns,
    Rows,
    Grid,
}

impl SplitMode {
    const ALL: [SplitMode; 4] = [SplitMode::Single, SplitMode::Columns, SplitMode::Rows, SplitMode::Grid];
    fn label(&self) -> &'static str {
        match self {
            SplitMode::Single => tr("Single terminal"),
            SplitMode::Columns => tr("Two side by side"),
            SplitMode::Rows => tr("Two stacked"),
            SplitMode::Grid => tr("Four in a grid"),
        }
    }
    fn panes(&self) -> usize {
        match self {
            SplitMode::Single => 1,
            SplitMode::Columns | SplitMode::Rows => 2,
            SplitMode::Grid => 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum SideTab {
    Sessions,
    Files,
    Tools,
    Macros,
}

struct TunnelRun {
    def_id: u64,
    term: Terminal,
    console: bool,
}

struct Shot {
    path: PathBuf,
    frames: u32,
    requested: bool,
    /// Take the picture at this moment instead of after 120 frames.
    wait: Option<Instant>,
}

enum Action {
    OpenSession(Session),
    NewLocal(LocalShell),
    CloseTab(u64, bool),
    Restart(u64),
    NewSession,
    EditSession(u64),
    DuplicateSession(u64),
    DeleteSession(u64),
    SaveEditor(u64),
    SendText(String),
    StartTunnel(u64),
    StopTunnel(u64),
    OpenCommand(String, String),
    Activate(usize),
}

pub struct App {
    cfg: Config,
    tabs: Vec<Tab>,
    active: usize,
    next_tab: u64,
    split: SplitMode,
    split_first: u64,
    multiexec: bool,
    side: SideTab,
    filter: String,
    quick: String,
    session_editor: Option<(Session, bool)>,
    tunnel_editor: Option<(TunnelDef, bool)>,
    macro_editor: Option<(Macro, Option<usize>)>,
    show_settings: bool,
    show_tunnels: bool,
    show_scanner: bool,
    show_help: bool,
    show_about: bool,
    show_export: bool,
    export_passwords: bool,
    /// Tab being renamed and the name typed so far.
    renaming: Option<(u64, String)>,
    scanner: PortScanner,
    tunnel_runs: Vec<TunnelRun>,
    focus_term: bool,
    confirm_close: Option<u64>,
    shot: Option<Shot>,
    toast: Option<(String, Instant)>,
    actions: Vec<Action>,
    clipboard: Option<arboard::Clipboard>,
    applied_dark: Option<bool>,
    capturing: bool,
    typist: Option<demo::Typist>,
    recorder: Option<demo::Recorder>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, launch: Launch) -> App {
        let screenshot = launch.screenshot.clone();
        let open_local = launch.open_local;
        let open_sessions = launch.open_sessions.clone();
        let mut cfg = Config::load();
        if launch.side.as_deref() == Some("hidden") {
            cfg.settings.show_side_panel = false;
        }
        crate::i18n::set(cfg.settings.language);
        crate::fonts::install(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, cfg.settings.dark);
        let dark = cfg.settings.dark;
        let mut app = App {
            cfg,
            tabs: vec![Tab { id: 1, kind: TabKind::Home, label: None }],
            active: 0,
            next_tab: 2,
            split: SplitMode::Single,
            split_first: 0,
            multiexec: false,
            side: SideTab::Sessions,
            filter: String::new(),
            quick: String::new(),
            session_editor: None,
            tunnel_editor: None,
            macro_editor: None,
            show_settings: false,
            show_tunnels: false,
            show_scanner: false,
            show_help: false,
            show_about: false,
            show_export: false,
            export_passwords: false,
            renaming: None,
            scanner: PortScanner::default(),
            tunnel_runs: vec![],
            focus_term: false,
            confirm_close: None,
            shot: screenshot.map(|path| Shot { path, frames: 0, requested: false, wait: launch.shot_delay.map(|s| Instant::now() + std::time::Duration::from_secs_f32(s)) }),
            toast: None,
            actions: vec![],
            clipboard: arboard::Clipboard::new().ok(),
            applied_dark: Some(dark),
            capturing: launch.capturing(),
            typist: demo::Typist::new(launch.typing.clone(), launch.type_delay.unwrap_or(2.5)),
            recorder: launch.record.clone().map(|d| demo::Recorder::new(d, launch.seconds.unwrap_or(8.0), launch.fps.unwrap_or(15.0))),
        };
        app.split = match launch.split.as_deref() {
            Some("columns") | Some("cols") => SplitMode::Columns,
            Some("rows") => SplitMode::Rows,
            Some("grid") => SplitMode::Grid,
            _ => SplitMode::Single,
        };
        app.multiexec = launch.multiexec;
        app.side = match launch.side.as_deref() {
            Some("files") => SideTab::Files,
            Some("tools") => SideTab::Tools,
            Some("macros") => SideTab::Macros,
            _ => SideTab::Sessions,
        };
        for w in &launch.show {
            match w.as_str() {
                "about" => app.show_about = true,
                "settings" => app.show_settings = true,
                "tunnels" => app.show_tunnels = true,
                "help" => app.show_help = true,
                "scanner" => app.show_scanner = true,
                "export" => app.show_export = true,
                "rename" => app.renaming = Some((0, "Gateway IoT - produção".into())),
                _ => {}
            }
        }
        if open_local {
            app.actions.push(Action::NewLocal(app.cfg.settings.default_shell));
        }
        for name in open_sessions {
            let found = app.cfg.sessions.iter().find(|s| s.display_name().eq_ignore_ascii_case(name.trim())).cloned();
            match found {
                Some(s) => app.actions.push(Action::OpenSession(s)),
                None => app.notify(crate::i18n::f(tr("Session \"{}\" not found"), &[&name])),
            }
        }
        if !app.capturing {
            let auto: Vec<u64> = app.cfg.tunnels.iter().filter(|t| t.autostart).map(|t| t.id).collect();
            for id in auto {
                app.start_tunnel(id, &cc.egui_ctx);
            }
        }
        app
    }

    fn save(&mut self) {
        if self.capturing {
            return;
        }
        if let Err(e) = self.cfg.save() {
            self.notify(crate::i18n::f(tr("Could not save settings: {}"), &[&e]));
        }
    }

    fn open_settings_folder(&mut self) {
        if let Some(p) = Config::path().parent() {
            let _ = std::fs::create_dir_all(p);
            open_folder(p);
        }
    }

    fn export_sessions(&mut self) {
        let name = format!("rustterm-sessoes-{}.json", chrono::Local::now().format("%Y-%m-%d"));
        let Some(path) = rfd::FileDialog::new().set_file_name(&name).add_filter("RustTerm", &["json"]).save_file() else { return };
        match self.cfg.export_to(&path, self.export_passwords) {
            Ok(n) => self.notify(crate::i18n::f(tr("{} sessions exported to {}"), &[&n, &path.display()])),
            Err(e) => self.notify(crate::i18n::f(tr("Could not export: {}"), &[&e])),
        }
    }

    fn import_sessions(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("RustTerm", &["json"]).pick_file() else { return };
        match self.cfg.import_from(&path) {
            Ok(r) => {
                self.save();
                let mut msg = crate::i18n::f(tr("Imported {} sessions, {} tunnels and {} macros"), &[&r.sessions, &r.tunnels, &r.macros]);
                if r.skipped > 0 {
                    msg.push_str(&crate::i18n::f(tr(" ({} already here were skipped)"), &[&r.skipped]));
                }
                if r.missing_keys > 0 {
                    msg.push_str(&crate::i18n::f(tr(". {} use a key file that is not on this computer: copy your .ssh folder too"), &[&r.missing_keys]));
                }
                self.notify(msg);
            }
            Err(e) => self.notify(crate::i18n::f(tr("Could not import: {}"), &[&e])),
        }
    }

    fn set_language(&mut self, lang: crate::i18n::Language) {
        self.cfg.settings.language = lang;
        crate::i18n::set(lang);
        self.save();
    }

    fn notify(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }

    fn new_tab_id(&mut self) -> u64 {
        let id = self.next_tab;
        self.next_tab += 1;
        id
    }

    fn open_session(&mut self, mut s: Session, ctx: &egui::Context) {
        let now = chrono::Utc::now().timestamp();
        if s.id != 0 {
            if let Some(saved) = self.cfg.sessions.iter_mut().find(|x| x.id == s.id) {
                saved.last_used = now;
                s.last_used = now;
                self.save();
            }
        }
        let term = Terminal::spawn_deferred(s.spawn_spec(), self.cfg.settings.scrollback);
        let sftp = if s.kind == SessionKind::Ssh && s.auto_sftp {
            Some(sftp::Client::connect(sftp_info(&s, &s.password), ctx))
        } else {
            None
        };
        let id = self.new_tab_id();
        self.tabs.push(Tab { id, kind: TabKind::Term { term, session: s, sftp, sftp_password: String::new() }, label: None });
        self.active = self.tabs.len() - 1;
        self.focus_term = true;
    }

    fn local_session(shell: LocalShell) -> Session {
        Session { kind: SessionKind::Local, shell, name: shell.label().to_string(), ..Default::default() }
    }

    fn tab_index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    fn close_tab(&mut self, id: u64) {
        if let Some(i) = self.tab_index(id) {
            self.tabs.remove(i);
            if self.tabs.is_empty() {
                let nid = self.new_tab_id();
                self.tabs.push(Tab { id: nid, kind: TabKind::Home, label: None });
            }
            if self.active >= i && self.active > 0 {
                self.active -= 1;
            }
            self.active = self.active.min(self.tabs.len() - 1);
            self.focus_term = true;
        }
    }

    fn write_to_terminals(&mut self, origin: usize, bytes: &[u8], paste: Option<&str>) {
        let multi = self.multiexec;
        for (i, tab) in self.tabs.iter_mut().enumerate() {
            if i != origin && !multi {
                continue;
            }
            if let TabKind::Term { term, .. } = &mut tab.kind {
                match paste {
                    Some(t) => term.paste(t),
                    None => term.write(bytes),
                }
            }
        }
    }

    fn start_tunnel(&mut self, id: u64, ctx: &egui::Context) {
        let Some(def) = self.cfg.tunnels.iter().find(|t| t.id == id).cloned() else { return };
        self.tunnel_runs.retain(|r| r.def_id != id);
        if def.ssh_host.trim().is_empty() {
            self.notify(tr("This tunnel has no SSH server set."));
            return;
        }
        let term = Terminal::spawn(def.spawn_spec(), ctx, 500);
        self.tunnel_runs.push(TunnelRun { def_id: id, term, console: false });
        self.notify(crate::i18n::f(tr("Tunnel \"{}\" started"), &[&def.name]));
    }

    fn running_tunnels(&mut self) -> usize {
        self.tunnel_runs.iter_mut().map(|r| !r.term.is_exited()).filter(|b| *b).count()
    }

    // ----------------------------------------------------------------- frame

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut hits = vec![];
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                if let egui::Event::Key { key, pressed: true, modifiers, .. } = e {
                    if modifiers.ctrl && modifiers.shift {
                        use egui::Key::*;
                        if matches!(key, T | W | N | M | ArrowLeft | ArrowRight) {
                            hits.push(*key);
                            return false;
                        }
                    }
                }
                true
            })
        });
        for k in hits {
            match k {
                egui::Key::T => self.actions.push(Action::NewLocal(self.cfg.settings.default_shell)),
                egui::Key::W => {
                    let id = self.tabs[self.active].id;
                    self.actions.push(Action::CloseTab(id, false));
                }
                egui::Key::N => self.actions.push(Action::NewSession),
                egui::Key::M => self.multiexec = !self.multiexec,
                egui::Key::ArrowLeft => {
                    self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
                    self.focus_term = true;
                }
                egui::Key::ArrowRight => {
                    self.active = (self.active + 1) % self.tabs.len();
                    self.focus_term = true;
                }
                _ => {}
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        shot.frames += 1;
        ctx.request_repaint();
        let mut image = None;
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Screenshot { image: img, .. } = e {
                    image = Some(img.clone());
                }
            }
        });
        if let Some(img) = image {
            let [w, h] = img.size;
            let mut bytes = Vec::with_capacity(w * h * 4);
            for p in &img.pixels {
                bytes.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
            }
            if let Some(dir) = shot.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = image::save_buffer(&shot.path, &bytes, w as u32, h as u32, image::ColorType::Rgba8);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !shot.requested && shot.wait.map_or(shot.frames >= 120, |t| Instant::now() >= t) {
            shot.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        } else if shot.wait.is_none() && shot.frames > 900 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn handle_demo(&mut self, ctx: &egui::Context) {
        if let Some(rec) = &mut self.recorder {
            if rec.tick(ctx) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if self.typist.is_some() {
            ctx.request_repaint();
            let on_terminal = matches!(self.tabs.get(self.active).map(|t| &t.kind), Some(TabKind::Term { .. }));
            if on_terminal {
                if let Some(keys) = self.typist.as_mut().and_then(|t| t.tick()) {
                    let active = self.active;
                    self.write_to_terminals(active, keys.as_bytes(), None);
                }
            }
        }
    }

    fn poll_sftp(&mut self) {
        let mut opened = vec![];
        for tab in &mut self.tabs {
            if let TabKind::Term { sftp: Some(c), .. } = &mut tab.kind {
                for (path, data) in c.poll() {
                    opened.push((tab.id, path, data));
                }
            }
        }
        for (owner, path, data) in opened {
            if data.iter().take(8000).any(|b| *b == 0) {
                self.notify(tr("That file looks binary; download it instead."));
                continue;
            }
            let text = String::from_utf8_lossy(&data).to_string();
            let id = self.new_tab_id();
            self.tabs.push(Tab { id, kind: TabKind::Editor { path, owner, saved: text.clone(), text }, label: None });
            self.active = self.tabs.len() - 1;
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if dropped.is_empty() {
            return;
        }
        if let Some(Tab { kind: TabKind::Term { sftp: Some(c), .. }, .. }) = self.tabs.get_mut(self.active) {
            if c.state == sftp::State::Connected {
                let dir = c.cwd.clone();
                for p in dropped {
                    c.send(sftp::Cmd::Upload { local: p, remote_dir: dir.clone() });
                }
                c.status = tr("Uploading…").into();
                return;
            }
        }
        self.notify(tr("Open an SSH session with the file browser connected to upload files."));
    }

    fn run_actions(&mut self, ctx: &egui::Context) {
        let actions = std::mem::take(&mut self.actions);
        for a in actions {
            match a {
                Action::OpenSession(s) => self.open_session(s, ctx),
                Action::NewLocal(shell) => self.open_session(Self::local_session(shell), ctx),
                Action::OpenCommand(name, cmd) => {
                    let s = Session { kind: SessionKind::Command, name, command: cmd, ..Default::default() };
                    self.open_session(s, ctx);
                }
                Action::CloseTab(id, force) => {
                    let busy = match self.tab_index(id) {
                        Some(i) => match &mut self.tabs[i].kind {
                            TabKind::Term { term, .. } => !term.is_exited(),
                            TabKind::Editor { text, saved, .. } => text != saved,
                            TabKind::Home => false,
                        },
                        None => false,
                    };
                    if busy && !force && self.cfg.settings.confirm_close {
                        self.confirm_close = Some(id);
                    } else {
                        self.close_tab(id);
                    }
                }
                Action::Restart(id) => {
                    if let Some(i) = self.tab_index(id) {
                        if let TabKind::Term { term, .. } = &mut self.tabs[i].kind {
                            term.restart(ctx);
                        }
                    }
                    self.focus_term = true;
                }
                Action::NewSession => {
                    self.session_editor = Some((Session::default(), true));
                }
                Action::EditSession(id) => {
                    if let Some(s) = self.cfg.session(id) {
                        self.session_editor = Some((s.clone(), false));
                    }
                }
                Action::DuplicateSession(id) => {
                    if let Some(mut s) = self.cfg.session(id).cloned() {
                        s.id = self.cfg.new_id();
                        s.name = format!("{} (copy)", s.display_name());
                        self.cfg.sessions.push(s);
                        self.save();
                    }
                }
                Action::DeleteSession(id) => {
                    self.cfg.sessions.retain(|s| s.id != id);
                    self.save();
                }
                Action::SaveEditor(id) => {
                    let Some(i) = self.tab_index(id) else { continue };
                    let (path, owner, text) = match &mut self.tabs[i].kind {
                        TabKind::Editor { path, owner, text, saved } => {
                            *saved = text.clone();
                            (path.clone(), *owner, text.clone())
                        }
                        _ => continue,
                    };
                    let mut sent = false;
                    if let Some(oi) = self.tab_index(owner) {
                        if let TabKind::Term { sftp: Some(c), .. } = &mut self.tabs[oi].kind {
                            c.send(sftp::Cmd::WriteFile { path: path.clone(), data: text.into_bytes() });
                            sent = true;
                        }
                    }
                    if sent {
                        self.notify(crate::i18n::f(tr("Saving {}"), &[&path]));
                    } else {
                        self.notify(tr("The SSH session for this file is closed; cannot save."));
                    }
                }
                Action::SendText(t) => {
                    let active = self.active;
                    self.write_to_terminals(active, t.as_bytes(), None);
                    self.focus_term = true;
                }
                Action::StartTunnel(id) => self.start_tunnel(id, ctx),
                Action::StopTunnel(id) => self.tunnel_runs.retain(|r| r.def_id != id),
                Action::Activate(i) => {
                    self.active = i.min(self.tabs.len() - 1);
                    self.focus_term = true;
                }
            }
        }
    }

    // ------------------------------------------------------------- top area

    fn menu_bar(&mut self, ui: &mut Ui) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button(tr("Terminal"), |ui| {
                for shell in LocalShell::all() {
                    if ui.button(crate::i18n::f(tr("🖥  New {}"), &[&shell.label()])).clicked() {
                        self.actions.push(Action::NewLocal(shell));
                        ui.close_menu();
                    }
                }
                ui.separator();
                if !matches!(self.tabs[self.active].kind, TabKind::Home) && ui.button(tr("✏  Rename tab…")).clicked() {
                    let t = &self.tabs[self.active];
                    self.renaming = Some((t.id, t.title()));
                    ui.close_menu();
                }
                if ui.button(tr("Close tab        Ctrl+Shift+W")).clicked() {
                    let id = self.tabs[self.active].id;
                    self.actions.push(Action::CloseTab(id, false));
                    ui.close_menu();
                }
                if ui.button(tr("Quit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(tr("Sessions"), |ui| {
                if ui.button(tr("✚  New session…   Ctrl+Shift+N")).clicked() {
                    self.actions.push(Action::NewSession);
                    ui.close_menu();
                }
                if ui.button(tr("⬆  Export sessions…")).on_hover_text(tr("Save your sessions to a file to use on another computer")).clicked() {
                    self.show_export = true;
                    ui.close_menu();
                }
                if ui.button(tr("⬇  Import sessions…")).on_hover_text(tr("Add the sessions from a file exported on another computer")).clicked() {
                    self.import_sessions();
                    ui.close_menu();
                }
                if ui.button(tr("🗁  Open settings folder")).clicked() {
                    self.open_settings_folder();
                    ui.close_menu();
                }
                ui.separator();
                let mut sessions = self.cfg.sessions.clone();
                sessions.sort_by_key(|s| -s.last_used);
                for s in sessions.into_iter().take(12) {
                    if ui.button(format!("{}  {}", s.kind.icon(), s.display_name())).clicked() {
                        self.actions.push(Action::OpenSession(s));
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button(tr("View"), |ui| {
                if ui.checkbox(&mut self.cfg.settings.show_side_panel, tr("Side panel")).changed() {
                    self.save();
                }
                ui.separator();
                for m in SplitMode::ALL {
                    if ui.radio(self.split == m, m.label()).clicked() {
                        self.split = m;
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button(tr("Larger text")).clicked() {
                    self.cfg.settings.font_size = (self.cfg.settings.font_size + 1.0).min(32.0);
                    self.save();
                }
                if ui.button(tr("Smaller text")).clicked() {
                    self.cfg.settings.font_size = (self.cfg.settings.font_size - 1.0).max(8.0);
                    self.save();
                }
            });
            ui.menu_button(tr("Tools"), |ui| {
                if ui.button(tr("🔀  SSH tunnels…")).clicked() {
                    self.show_tunnels = true;
                    ui.close_menu();
                }
                if ui.button(tr("📡  Port scanner…")).clicked() {
                    self.show_scanner = true;
                    ui.close_menu();
                }
                if ui.button(tr("🔑  Generate an SSH key…")).clicked() {
                    self.actions.push(Action::OpenCommand(tr("SSH key generator").into(), keygen_command()));
                    ui.close_menu();
                }
                if ui.checkbox(&mut self.multiexec, tr("Type in all terminals (MultiExec)")).clicked() {
                    ui.close_menu();
                }
            });
            ui.menu_button(tr("Settings"), |ui| {
                if ui.button(tr("⚙  Preferences…")).clicked() {
                    self.show_settings = true;
                    ui.close_menu();
                }
                let label = if self.cfg.settings.dark { tr("☀  Light theme") } else { tr("🌙  Dark theme") };
                if ui.button(label).clicked() {
                    self.cfg.settings.dark = !self.cfg.settings.dark;
                    self.save();
                    ui.close_menu();
                }
                ui.menu_button(tr("🌐  Language"), |ui| {
                    for lang in crate::i18n::Language::ALL {
                        if ui.radio(self.cfg.settings.language == lang, lang.label()).clicked() {
                            self.set_language(lang);
                            ui.close_menu();
                        }
                    }
                });
            });
            ui.menu_button(tr("Help"), |ui| {
                if ui.button(tr("⌨  Shortcuts and tips")).clicked() {
                    self.show_help = true;
                    ui.close_menu();
                }
                if ui.button(tr("ℹ  About RustTerm")).clicked() {
                    self.show_about = true;
                    ui.close_menu();
                }
            });
        });
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if tool_button(ui, "✚", tr("Session"), false).on_hover_text(tr("Create a new saved session")).clicked() {
                self.actions.push(Action::NewSession);
            }
            if tool_button(ui, "🖥", tr("Terminal"), false).on_hover_text(tr("Open a local terminal (Ctrl+Shift+T)")).clicked() {
                self.actions.push(Action::NewLocal(self.cfg.settings.default_shell));
            }
            let split = tool_button(ui, "⊞", tr("Split"), self.split != SplitMode::Single).on_hover_text(tr("Show several terminals at once"));
            let pid = ui.make_persistent_id("split_popup");
            if split.clicked() {
                ui.memory_mut(|m| m.toggle_popup(pid));
            }
            egui::popup::popup_below_widget(ui, pid, &split, |ui| {
                ui.set_min_width(170.0);
                for m in SplitMode::ALL {
                    if ui.selectable_label(self.split == m, m.label()).clicked() {
                        self.split = m;
                    }
                }
            });
            if tool_button(ui, "⌨", tr("MultiExec"), self.multiexec)
                .on_hover_text(tr("Type in every open terminal at the same time (Ctrl+Shift+M)"))
                .clicked()
            {
                self.multiexec = !self.multiexec;
            }
            if tool_button(ui, "🔀", tr("Tunneling"), self.show_tunnels).on_hover_text(tr("SSH port forwarding")).clicked() {
                self.show_tunnels = !self.show_tunnels;
            }
            if tool_button(ui, "📡", tr("Scanner"), self.show_scanner).on_hover_text(tr("Find open ports on a host")).clicked() {
                self.show_scanner = !self.show_scanner;
            }
            if tool_button(ui, "🔑", tr("Keygen"), false).on_hover_text(tr("Create an SSH key pair")).clicked() {
                self.actions.push(Action::OpenCommand(tr("SSH key generator").into(), keygen_command()));
            }
            if tool_button(ui, "⚙", tr("Settings"), self.show_settings).clicked() {
                self.show_settings = !self.show_settings;
            }
            if tool_button(ui, "❓", tr("Help"), self.show_help).clicked() {
                self.show_help = !self.show_help;
            }
            if tool_button(ui, "ℹ", tr("About"), self.show_about).clicked() {
                self.show_about = !self.show_about;
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // On a narrow window the quick-connect box shrinks, then hides,
                // instead of covering the toolbar buttons.
                let room = ui.available_width() - 8.0;
                if room < 190.0 {
                    return;
                }
                ui.add_space(8.0);
                let go = egui::Button::new(RichText::new(tr("Connect")).strong().color(Color32::WHITE)).fill(ACCENT);
                if ui.add(go).clicked() {
                    self.quick_connect();
                }
                let field = (room - 120.0).min(240.0);
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.quick)
                        .hint_text(tr("Quick connect: user@host:port"))
                        .desired_width(field)
                        .margin(vec2(8.0, 5.0)),
                );
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.quick_connect();
                }
                if room > field + 130.0 {
                    ui.label(RichText::new("🖧").size(16.0).color(theme::muted(dark)));
                }
            });
        });
    }

    fn quick_connect(&mut self) {
        let q = self.quick.trim().trim_start_matches("ssh ").trim().to_string();
        if q.is_empty() {
            return;
        }
        let saved = self.cfg.sessions.iter().find(|s| s.display_name().eq_ignore_ascii_case(&q)).cloned();
        if let Some(s) = saved {
            self.actions.push(Action::OpenSession(s));
        } else {
            let (user, rest) = match q.split_once('@') {
                Some((u, r)) => (u.to_string(), r.to_string()),
                None => (String::new(), q.clone()),
            };
            let (host, port) = match rest.rsplit_once(':') {
                Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.parse().unwrap()),
                _ => (rest, 22),
            };
            let s = Session { kind: SessionKind::Ssh, user, host, port, ..Default::default() };
            self.actions.push(Action::OpenSession(s));
        }
        self.quick.clear();
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        let muted = theme::muted(dark);
        let tunnels = self.running_tunnels();
        let info = match self.tabs.get_mut(self.active).map(|t| &mut t.kind) {
            Some(TabKind::Term { term, session, .. }) => {
                let (c, r) = term.size();
                let state = if term.is_exited() { tr("stopped") } else { tr("running") };
                format!("{} {}  ·  {}  ·  {}×{}  ·  {}", session.kind.icon(), session.kind.label(), session.subtitle(), c, r, state)
            }
            Some(TabKind::Editor { path, text, saved, .. }) => {
                format!("📝 {}{}", path, if text != saved { tr("  ·  not saved") } else { "" })
            }
            _ => crate::i18n::f(tr("{} saved sessions  ·  ready"), &[&self.cfg.sessions.len()]),
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(info).size(12.0).color(muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(chrono::Local::now().format("%H:%M").to_string()).size(12.0).color(muted));
                ui.separator();
                if Config::is_portable() {
                    ui.label(RichText::new(tr("Portable mode")).size(12.0).color(muted));
                    ui.separator();
                }
                let tcol = if tunnels > 0 { GREEN } else { muted };
                let word = if tunnels == 1 { tr("tunnel") } else { tr("tunnels") };
                let txt = format!("🔀 {} {}", tunnels, word);
                if ui.add(egui::Label::new(RichText::new(txt).size(12.0).color(tcol)).sense(Sense::click())).clicked() {
                    self.show_tunnels = true;
                }
                if self.multiexec {
                    ui.separator();
                    ui.label(RichText::new(tr("⌨ MultiExec ON")).size(12.0).strong().color(ORANGE));
                }
                if let Some((t, at)) = &self.toast {
                    if at.elapsed().as_secs() < 4 {
                        ui.separator();
                        ui.label(RichText::new(t).size(12.0).color(ACCENT));
                    }
                }
            });
        });
    }

    // --------------------------------------------------------- central area

    fn tab_strip(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        ui.horizontal(|ui| {
            egui::ScrollArea::horizontal().id_source("tabs").max_width(ui.available_width() - 40.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for i in 0..self.tabs.len() {
                        let active = i == self.active;
                        let is_home = matches!(self.tabs[i].kind, TabKind::Home);
                        let title = self.tabs[i].title();
                        let renamed = self.tabs[i].label.is_some();
                        let (icon, alive) = match &mut self.tabs[i].kind {
                            TabKind::Home => ("🏠".to_string(), true),
                            TabKind::Term { term, session, .. } => (session.kind.icon().to_string(), !term.is_exited()),
                            TabKind::Editor { .. } => ("📝".to_string(), true),
                        };
                        let fill = if active {
                            if dark {
                                Color32::from_rgb(0x2a, 0x31, 0x3c)
                            } else {
                                Color32::WHITE
                            }
                        } else {
                            Color32::TRANSPARENT
                        };
                        let id = self.tabs[i].id;
                        let mut close = false;
                        let inner = egui::Frame::none()
                            .fill(fill)
                            .rounding(Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 })
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if !is_home {
                                        let (r, _) = ui.allocate_exact_size(vec2(7.0, 7.0), Sense::hover());
                                        ui.painter().circle_filled(r.center(), 3.5, if alive { GREEN } else { RED });
                                    }
                                    ui.label(RichText::new(icon).size(13.0));
                                    let short: String = if title.chars().count() > 26 {
                                        title.chars().take(25).collect::<String>() + "…"
                                    } else {
                                        title.clone()
                                    };
                                    ui.label(if active { RichText::new(short).strong() } else { RichText::new(short) });
                                    if !is_home {
                                        let x = egui::Button::new(RichText::new("✖").size(10.0)).frame(false);
                                        if ui.add(x).on_hover_text(tr("Close tab")).clicked() {
                                            close = true;
                                        }
                                    }
                                });
                            });
                        let r = inner.response.interact(Sense::click());
                        if active {
                            let rr = r.rect;
                            ui.painter().rect_filled(Rect::from_min_max(rr.left_bottom() - vec2(0.0, 2.0), rr.right_bottom()), 0.0, ACCENT);
                        }
                        if close || (r.middle_clicked() && !is_home) {
                            self.actions.push(Action::CloseTab(id, false));
                        } else if r.double_clicked() && !is_home {
                            self.renaming = Some((id, title.clone()));
                        } else if r.clicked() {
                            self.actions.push(Action::Activate(i));
                        }
                        let r = r.on_hover_text(if is_home { title.clone() } else { format!("{}\n{}", title, tr("Double-click or right-click to rename")) });
                        if !is_home {
                            r.context_menu(|ui| {
                                if ui.button(tr("✏  Rename tab…")).clicked() {
                                    self.renaming = Some((id, title.clone()));
                                    ui.close_menu();
                                }
                                if renamed && ui.button(tr("↺  Automatic name")).clicked() {
                                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                                        t.label = None;
                                    }
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button(tr("✖  Close tab")).clicked() {
                                    self.actions.push(Action::CloseTab(id, false));
                                    ui.close_menu();
                                }
                            });
                        }
                    }
                });
            });
            let plus = ui.add(egui::Button::new(RichText::new("✚").size(14.0)).frame(false)).on_hover_text(tr("New terminal"));
            let pid = ui.make_persistent_id("new_tab_popup");
            if plus.clicked() {
                ui.memory_mut(|m| m.toggle_popup(pid));
            }
            egui::popup::popup_below_widget(ui, pid, &plus, |ui| {
                ui.set_min_width(190.0);
                for shell in LocalShell::all() {
                    if ui.button(crate::i18n::f(tr("🖥  {}"), &[&shell.label()])).clicked() {
                        self.actions.push(Action::NewLocal(shell));
                    }
                }
                ui.separator();
                if ui.button(tr("✚  New session…")).clicked() {
                    self.actions.push(Action::NewSession);
                }
            });
        });
    }

    fn home(&mut self, ui: &mut Ui) {
        let dark = self.cfg.settings.dark;
        let muted = theme::muted(dark);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(34.0);
                let (rect, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, 16.0, ACCENT);
                p.text(rect.center(), Align2::CENTER_CENTER, ">_", FontId::monospace(30.0), Color32::WHITE);
                ui.add_space(10.0);
                ui.label(RichText::new("RustTerm").size(30.0).strong());
                ui.label(RichText::new(tr("Terminals, SSH, file transfer and tunnels in one window")).size(15.0).color(muted));
                ui.add_space(22.0);
            });
            ui.horizontal(|ui| {
                let total = 2.0 * 260.0 + 16.0;
                ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
                ui.spacing_mut().item_spacing.x = 16.0;
                let shell = self.cfg.settings.default_shell;
                if big_action(ui, "🖥", tr("Start local terminal"), shell.label(), true).clicked() {
                    self.actions.push(Action::NewLocal(shell));
                }
                if big_action(ui, "✚", tr("New session"), tr("SSH server, shell or program"), false).clicked() {
                    self.actions.push(Action::NewSession);
                }
            });
            ui.add_space(28.0);

            let width = ui.available_width().min(860.0);
            let margin = ((ui.available_width() - width) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.label(RichText::new(tr("Recent sessions")).size(16.0).strong());
                    ui.add_space(6.0);
                    let mut list = self.cfg.sessions.clone();
                    list.sort_by_key(|s| -s.last_used);
                    if list.is_empty() {
                        ui.label(RichText::new(tr("Saved sessions will show up here.")).color(muted));
                    }
                    let cols = ((width / 280.0).floor() as usize).max(1);
                    let card_w = (width - (cols as f32 - 1.0) * 10.0) / cols as f32;
                    for row in list.chunks(cols).take(3) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            for s in row {
                                let r = session_card(ui, s, card_w, dark);
                                if r.clicked() {
                                    self.actions.push(Action::OpenSession(s.clone()));
                                }
                                r.context_menu(|ui| {
                                    if ui.button(tr("✏  Edit")).clicked() {
                                        self.actions.push(Action::EditSession(s.id));
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                        ui.add_space(10.0);
                    }
                    ui.add_space(16.0);
                    ui.label(RichText::new(tr("Good to know")).size(16.0).strong());
                    ui.add_space(4.0);
                    for tip in [
                        tr("Select text in a terminal to copy it; right-click to paste."),
                        tr("MultiExec types the same keys in every open terminal — handy for several servers."),
                        tr("The 🗀 panel on the left browses the files of the SSH session you're looking at."),
                        tr("Split shows two or four terminals at once; click one to type in it."),
                        tr("Ctrl+Shift+T opens a terminal, Ctrl+Shift+W closes a tab, Ctrl+Shift+⬅/➡ switches tabs."),
                    ] {
                        ui.label(RichText::new(format!("•  {}", tip)).color(muted));
                    }
                });
            });
        });
    }

    fn editor(&mut self, ui: &mut Ui, i: usize) {
        let dark = self.cfg.settings.dark;
        let font_size = self.cfg.settings.font_size;
        let id = self.tabs[i].id;
        let TabKind::Editor { path, text, saved, .. } = &mut self.tabs[i].kind else { return };
        let mut save = ui.input_mut(|inp| inp.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        ui.horizontal(|ui| {
            let b = egui::Button::new(RichText::new(tr("💾 Save")).color(Color32::WHITE)).fill(ACCENT);
            if ui.add(b).on_hover_text("Ctrl+S").clicked() {
                save = true;
            }
            if ui.button(tr("↺ Revert")).clicked() {
                *text = saved.clone();
            }
            ui.label(RichText::new(path.as_str()).monospace().color(theme::muted(dark)));
            if text != saved {
                ui.label(RichText::new(tr("💾 not saved")).color(ORANGE));
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_sized(
                ui.available_size(),
                egui::TextEdit::multiline(text).font(FontId::monospace(font_size)).code_editor().lock_focus(true),
            );
        });
        if save {
            self.actions.push(Action::SaveEditor(id));
        }
    }

    fn terminals(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let term_tabs: Vec<usize> = (0..self.tabs.len()).filter(|i| matches!(self.tabs[*i].kind, TabKind::Term { .. })).collect();
        if term_tabs.is_empty() {
            return;
        }
        let n = self.split.panes().min(term_tabs.len()).max(1);
        // Keep the panes where they are while the active tab is already visible.
        let active_pos = term_tabs.iter().position(|i| *i == self.active).unwrap_or(0);
        let mut start = term_tabs.iter().position(|i| self.tabs[*i].id == self.split_first).unwrap_or(active_pos);
        if !(0..n).any(|k| (start + k) % term_tabs.len() == active_pos) {
            start = active_pos;
        }
        self.split_first = self.tabs[term_tabs[start]].id;
        let shown: Vec<usize> = (0..n).map(|k| term_tabs[(start + k) % term_tabs.len()]).collect();
        let gap = 4.0;
        let rects: Vec<Rect> = match (self.split, n) {
            (_, 1) => vec![full],
            (SplitMode::Rows, _) => {
                let h = (full.height() - gap) / 2.0;
                vec![
                    Rect::from_min_size(full.min, vec2(full.width(), h)),
                    Rect::from_min_size(full.min + vec2(0.0, h + gap), vec2(full.width(), h)),
                ]
            }
            (SplitMode::Grid, _) if n > 2 => {
                let w = (full.width() - gap) / 2.0;
                let h = (full.height() - gap) / 2.0;
                (0..n)
                    .map(|k| Rect::from_min_size(full.min + vec2((k % 2) as f32 * (w + gap), (k / 2) as f32 * (h + gap)), vec2(w, h)))
                    .collect()
            }
            _ => {
                let w = (full.width() - gap) / 2.0;
                vec![
                    Rect::from_min_size(full.min, vec2(w, full.height())),
                    Rect::from_min_size(full.min + vec2(w + gap, 0.0), vec2(w, full.height())),
                ]
            }
        };
        let scheme = Scheme::get(self.cfg.settings.scheme);
        let s = self.cfg.settings.clone();
        let look = crate::terminal::Look::from_settings(&s);
        let muted = theme::muted(s.dark);
        let mut outputs: Vec<(usize, TermOutput, bool)> = vec![];
        for (k, &ti) in shown.iter().enumerate() {
            let mut rect = rects[k];
            let tab_id = self.tabs[ti].id;
            let is_active = ti == self.active;
            if n > 1 {
                let head = Rect::from_min_size(rect.min, vec2(rect.width(), 22.0));
                let fill = if is_active { ACCENT_SOFT } else { ui.visuals().faint_bg_color };
                ui.painter().rect_filled(head, Rounding { nw: 5.0, ne: 5.0, sw: 0.0, se: 0.0 }, fill);
                if let TabKind::Term { session, .. } = &self.tabs[ti].kind {
                    let name = self.tabs[ti].label.clone().unwrap_or_else(|| session.display_name());
                    ui.painter().text(
                        head.left_center() + vec2(8.0, 0.0),
                        Align2::LEFT_CENTER,
                        format!("{}  {}", session.kind.icon(), name),
                        FontId::proportional(12.5),
                        if is_active { Color32::WHITE } else { muted },
                    );
                }
                if ui.interact(head, egui::Id::new(("pane_head", tab_id)), Sense::click()).clicked() {
                    self.actions.push(Action::Activate(ti));
                }
                rect.min.y += 22.0;
            }
            let want_focus = is_active && self.focus_term;
            let TabKind::Term { term, .. } = &mut self.tabs[ti].kind else { continue };
            let out = term.ui(
                ui,
                rect,
                egui::Id::new(("term", tab_id)),
                &scheme,
                &look,
                s.copy_on_select,
                s.paste_on_right_click,
                want_focus,
            );
            let exited = term.is_exited();
            if exited {
                let banner = Rect::from_min_size(rect.left_bottom() - vec2(0.0, 34.0), vec2(rect.width(), 34.0));
                ui.painter().rect_filled(banner, 0.0, Color32::from_rgba_unmultiplied(120, 30, 30, 230));
                let msg = match &term.error {
                    Some(_) => tr("Could not start   ·   R: try again   ·   Enter: close tab").to_string(),
                    None => tr("Session ended   ·   R: restart   ·   Enter: close tab").to_string(),
                };
                ui.painter().text(banner.center(), Align2::CENTER_CENTER, msg, FontId::proportional(13.0), Color32::WHITE);
            }
            if n > 1 && is_active {
                ui.painter().rect_stroke(rects[k], 5.0, Stroke::new(1.5_f32, ACCENT));
            }
            outputs.push((ti, out, exited));
        }
        if self.focus_term && shown.contains(&self.active) {
            self.focus_term = false;
        }
        for (ti, out, exited) in outputs {
            if out.clicked && ti != self.active {
                self.active = ti;
            }
            if let Some(t) = out.copied {
                ui.ctx().output_mut(|o| o.copied_text = t);
                self.notify(tr("Copied to clipboard"));
            }
            let id = self.tabs[ti].id;
            if exited {
                if out.typed == b"\r" {
                    self.actions.push(Action::CloseTab(id, true));
                } else if out.typed.eq_ignore_ascii_case(b"r") {
                    self.actions.push(Action::Restart(id));
                }
                continue;
            }
            if !out.typed.is_empty() {
                self.write_to_terminals(ti, &out.typed, None);
            }
            if out.paste_request {
                let text = self.clipboard.as_mut().and_then(|c| c.get_text().ok());
                if let Some(t) = text {
                    self.write_to_terminals(ti, &[], Some(&t));
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.applied_dark != Some(self.cfg.settings.dark) {
            theme::apply(ctx, self.cfg.settings.dark);
            self.applied_dark = Some(self.cfg.settings.dark);
        }
        self.handle_screenshot(ctx);
        self.handle_demo(ctx);
        self.handle_shortcuts(ctx);
        self.poll_sftp();
        self.handle_dropped_files(ctx);
        let dark = self.cfg.settings.dark;
        let bar = theme::toolbar_bg(dark);

        egui::TopBottomPanel::top("menu")
            .frame(egui::Frame::none().fill(bar).inner_margin(egui::Margin::symmetric(8.0, 3.0)))
            .show(ctx, |ui| self.menu_bar(ui));
        egui::TopBottomPanel::top("toolbar")
            .frame(egui::Frame::none().fill(bar).inner_margin(egui::Margin { left: 6.0, right: 6.0, top: 2.0, bottom: 6.0 }))
            .show(ctx, |ui| self.toolbar(ui));
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::none().fill(bar).inner_margin(egui::Margin::symmetric(10.0, 4.0)))
            .show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::left("rail")
            .exact_width(46.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(bar).inner_margin(egui::Margin::symmetric(5.0, 4.0)))
            .show(ctx, |ui| self.side_rail(ui));
        if self.cfg.settings.show_side_panel {
            let fill = ctx.style().visuals.panel_fill;
            egui::SidePanel::left("side")
                .default_width(270.0)
                .width_range(200.0..=520.0)
                .resizable(true)
                .frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(10.0, 6.0)))
                .show(ctx, |ui| self.side_content(ui));
        }
        let center_fill = ctx.style().visuals.extreme_bg_color;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(center_fill).inner_margin(egui::Margin::same(4.0)))
            .show(ctx, |ui| {
                self.tab_strip(ui);
                ui.add_space(2.0);
                let i = self.active.min(self.tabs.len() - 1);
                self.active = i;
                match &self.tabs[i].kind {
                    TabKind::Home => {
                        self.focus_term = false;
                        self.home(ui)
                    }
                    TabKind::Term { .. } => self.terminals(ui),
                    TabKind::Editor { .. } => self.editor(ui, i),
                }
            });
        self.dialogs(ctx);
        self.run_actions(ctx);
        // keep the clock and the process states fresh
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}
