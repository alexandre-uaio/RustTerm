//! Saved sessions, tunnels and settings, kept in a JSON file in the
//! person's configuration folder.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::terminal::SpawnSpec;
use crate::theme::SchemeName;
use crate::i18n::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionKind {
    Ssh,
    Local,
    Command,
}

impl SessionKind {
    pub const ALL: [SessionKind; 3] = [SessionKind::Ssh, SessionKind::Local, SessionKind::Command];
    pub fn label(&self) -> &'static str {
        match self {
            SessionKind::Ssh => tr("SSH"),
            SessionKind::Local => tr("Local shell"),
            SessionKind::Command => tr("Program"),
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            SessionKind::Ssh => "🖧",
            SessionKind::Local => "🖥",
            SessionKind::Command => "▶",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalShell {
    PowerShell,
    Pwsh,
    Cmd,
    Wsl,
    GitBash,
    Unix,
}

impl LocalShell {
    pub fn all() -> Vec<LocalShell> {
        if cfg!(windows) {
            vec![LocalShell::PowerShell, LocalShell::Pwsh, LocalShell::Cmd, LocalShell::Wsl, LocalShell::GitBash]
        } else {
            vec![LocalShell::Unix]
        }
    }
    pub fn default_for_os() -> LocalShell {
        if cfg!(windows) {
            LocalShell::PowerShell
        } else {
            LocalShell::Unix
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            LocalShell::PowerShell => tr("Windows PowerShell"),
            LocalShell::Pwsh => tr("PowerShell 7"),
            LocalShell::Cmd => tr("Command Prompt"),
            LocalShell::Wsl => tr("WSL (Linux)"),
            LocalShell::GitBash => tr("Git Bash"),
            LocalShell::Unix => tr("Login shell"),
        }
    }
    pub fn program(&self) -> (String, Vec<String>) {
        match self {
            LocalShell::PowerShell => ("powershell.exe".into(), vec!["-NoLogo".into()]),
            LocalShell::Pwsh => ("pwsh.exe".into(), vec!["-NoLogo".into()]),
            LocalShell::Cmd => ("cmd.exe".into(), vec![]),
            LocalShell::Wsl => ("wsl.exe".into(), vec![]),
            LocalShell::GitBash => {
                let candidates = [r"C:\Program Files\Git\bin\bash.exe", r"C:\Program Files (x86)\Git\bin\bash.exe"];
                let p = candidates
                    .iter()
                    .find(|p| std::path::Path::new(p).exists())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "bash.exe".into());
                (p, vec!["--login".into(), "-i".into()])
            }
            LocalShell::Unix => (std::env::var("SHELL").unwrap_or_else(|_| if cfg!(target_os = "macos") { "/bin/zsh".into() } else { "/bin/bash".into() }), vec!["-l".into()]),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub id: u64,
    pub name: String,
    pub folder: String,
    pub kind: SessionKind,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_path: String,
    pub password: String,
    pub keepalive: bool,
    pub compression: bool,
    pub extra_args: String,
    pub shell: LocalShell,
    pub command: String,
    pub start_dir: String,
    pub auto_sftp: bool,
    pub last_used: i64,
}

impl Default for Session {
    fn default() -> Self {
        Session {
            id: 0,
            name: String::new(),
            folder: String::new(),
            kind: SessionKind::Ssh,
            host: String::new(),
            port: 22,
            user: String::new(),
            key_path: String::new(),
            password: String::new(),
            keepalive: true,
            compression: false,
            extra_args: String::new(),
            shell: LocalShell::default_for_os(),
            command: String::new(),
            start_dir: String::new(),
            auto_sftp: true,
            last_used: 0,
        }
    }
}

pub fn ssh_program() -> String {
    let p = r"C:\Windows\System32\OpenSSH\ssh.exe";
    if cfg!(windows) && std::path::Path::new(p).exists() {
        p.into()
    } else {
        "ssh".into()
    }
}

pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in s.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') | (None, '\'') => quote = Some(ch),
            (None, c) if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

impl Session {
    pub fn display_name(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.clone();
        }
        match self.kind {
            SessionKind::Ssh => self.target(),
            SessionKind::Local => self.shell.label().to_string(),
            SessionKind::Command => self.command.clone(),
        }
    }

    pub fn target(&self) -> String {
        if self.user.trim().is_empty() {
            self.host.trim().to_string()
        } else {
            format!("{}@{}", self.user.trim(), self.host.trim())
        }
    }

    pub fn subtitle(&self) -> String {
        match self.kind {
            SessionKind::Ssh => {
                if self.port == 22 {
                    self.target()
                } else {
                    format!("{}:{}", self.target(), self.port)
                }
            }
            SessionKind::Local => self.shell.label().to_string(),
            SessionKind::Command => self.command.clone(),
        }
    }

    pub fn spawn_spec(&self) -> SpawnSpec {
        let title = self.display_name();
        let cwd = if self.start_dir.trim().is_empty() { None } else { Some(self.start_dir.clone()) };
        match self.kind {
            SessionKind::Ssh => {
                let mut args = vec!["-p".to_string(), self.port.to_string()];
                if !self.key_path.trim().is_empty() {
                    args.push("-i".into());
                    args.push(self.key_path.trim().into());
                }
                if self.keepalive {
                    args.push("-o".into());
                    args.push("ServerAliveInterval=60".into());
                }
                if self.compression {
                    args.push("-C".into());
                }
                args.extend(split_args(&self.extra_args));
                args.push(self.target());
                SpawnSpec {
                    program: ssh_program(),
                    args,
                    cwd: None,
                    title,
                    password: Some(self.password.clone()).filter(|p| !p.is_empty()),
                }
            }
            SessionKind::Local => {
                let (program, args) = self.shell.program();
                SpawnSpec { program, args, cwd, title, password: None }
            }
            SessionKind::Command => {
                let mut parts = split_args(&self.command);
                let program = if parts.is_empty() { "cmd.exe".to_string() } else { parts.remove(0) };
                SpawnSpec { program, args: parts, cwd, title, password: None }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TunnelKind {
    Local,
    Remote,
    Dynamic,
}

impl TunnelKind {
    pub const ALL: [TunnelKind; 3] = [TunnelKind::Local, TunnelKind::Remote, TunnelKind::Dynamic];
    pub fn label(&self) -> &'static str {
        match self {
            TunnelKind::Local => "Local (this PC ➡ remote)",
            TunnelKind::Remote => "Remote (remote ➡ this PC)",
            TunnelKind::Dynamic => "Dynamic (SOCKS proxy)",
        }
    }
    pub fn short(&self) -> &'static str {
        match self {
            TunnelKind::Local => "L",
            TunnelKind::Remote => "R",
            TunnelKind::Dynamic => "D",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelDef {
    pub id: u64,
    pub name: String,
    pub kind: TunnelKind,
    pub listen_port: u16,
    pub dest_host: String,
    pub dest_port: u16,
    pub ssh_host: String,
    pub ssh_port: u16,
    pub ssh_user: String,
    pub key_path: String,
    pub password: String,
    pub autostart: bool,
}

impl Default for TunnelDef {
    fn default() -> Self {
        TunnelDef {
            id: 0,
            name: String::new(),
            kind: TunnelKind::Local,
            listen_port: 8080,
            dest_host: "localhost".into(),
            dest_port: 80,
            ssh_host: String::new(),
            ssh_port: 22,
            ssh_user: String::new(),
            key_path: String::new(),
            password: String::new(),
            autostart: false,
        }
    }
}

impl TunnelDef {
    pub fn describe(&self) -> String {
        match self.kind {
            TunnelKind::Local => format!("localhost:{} ➡ {}:{}", self.listen_port, self.dest_host, self.dest_port),
            TunnelKind::Remote => format!("remote:{} ➡ {}:{}", self.listen_port, self.dest_host, self.dest_port),
            TunnelKind::Dynamic => crate::i18n::f(tr("SOCKS on localhost:{}"), &[&self.listen_port]),
        }
    }

    pub fn spawn_spec(&self) -> SpawnSpec {
        let mut args = vec![
            "-N".to_string(),
            "-p".into(),
            self.ssh_port.to_string(),
            "-o".into(),
            "ExitOnForwardFailure=yes".into(),
            "-o".into(),
            "ServerAliveInterval=30".into(),
        ];
        if !self.key_path.trim().is_empty() {
            args.push("-i".into());
            args.push(self.key_path.trim().into());
        }
        match self.kind {
            TunnelKind::Local => {
                args.push("-L".into());
                args.push(format!("{}:{}:{}", self.listen_port, self.dest_host, self.dest_port));
            }
            TunnelKind::Remote => {
                args.push("-R".into());
                args.push(format!("{}:{}:{}", self.listen_port, self.dest_host, self.dest_port));
            }
            TunnelKind::Dynamic => {
                args.push("-D".into());
                args.push(self.listen_port.to_string());
            }
        }
        let target = if self.ssh_user.trim().is_empty() {
            self.ssh_host.trim().to_string()
        } else {
            format!("{}@{}", self.ssh_user.trim(), self.ssh_host.trim())
        };
        args.push(target);
        SpawnSpec {
            program: ssh_program(),
            args,
            cwd: None,
            title: format!("Tunnel: {}", self.name),
            password: Some(self.password.clone()).filter(|p| !p.is_empty()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: f32,
    pub dark: bool,
    pub scheme: SchemeName,
    pub default_shell: LocalShell,
    pub scrollback: usize,
    pub copy_on_select: bool,
    pub paste_on_right_click: bool,
    pub confirm_close: bool,
    pub show_side_panel: bool,
    pub language: crate::i18n::Language,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            font_size: 14.0,
            dark: true,
            scheme: SchemeName::Midnight,
            default_shell: LocalShell::default_for_os(),
            scrollback: 10000,
            copy_on_select: true,
            paste_on_right_click: true,
            confirm_close: true,
            show_side_panel: true,
            language: crate::i18n::Language::PortugueseBr,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Macro {
    pub name: String,
    pub text: String,
}

impl Default for Macro {
    fn default() -> Self {
        Macro { name: String::new(), text: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub sessions: Vec<Session>,
    pub tunnels: Vec<TunnelDef>,
    pub macros: Vec<Macro>,
    pub settings: Settings,
    pub next_id: u64,
}

impl Default for Config {
    fn default() -> Self {
        let mut cfg = Config { sessions: vec![], tunnels: vec![], macros: vec![], settings: Settings::default(), next_id: 1 };
        // Starter sessions so the list isn't empty on first start.
        for shell in LocalShell::all().into_iter().take(3) {
            let id = cfg.new_id();
            cfg.sessions.push(Session {
                id,
                name: shell.label().to_string(),
                folder: "Local".into(),
                kind: SessionKind::Local,
                shell,
                ..Default::default()
            });
        }
        cfg.macros.push(Macro { name: "System info".into(), text: "uname -a && uptime".into() });
        cfg.macros.push(Macro { name: "Disk usage".into(), text: "df -h".into() });
        cfg.macros.push(Macro { name: "Busiest processes".into(), text: "top -b -n 1 | head -n 15".into() });
        cfg
    }
}

impl Config {
    /// Where settings are kept, in this order:
    /// 1. the file named by the RUSTTERM_CONFIG environment variable;
    /// 2. portable mode: `rustterm.json` next to the program (e.g. on a USB stick);
    /// 3. the person's configuration folder.
    pub fn path() -> PathBuf {
        if let Ok(p) = std::env::var("RUSTTERM_CONFIG") {
            if !p.trim().is_empty() {
                return PathBuf::from(p);
            }
        }
        if let Some(portable) = Self::portable_path() {
            if portable.exists() {
                return portable;
            }
        }
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("RustTerm").join("config.json")
    }

    pub fn portable_path() -> Option<PathBuf> {
        Some(std::env::current_exe().ok()?.parent()?.join("rustterm.json"))
    }

    pub fn is_portable() -> bool {
        static PORTABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *PORTABLE.get_or_init(|| std::env::var("RUSTTERM_CONFIG").is_err() && Self::portable_path().map_or(false, |p| p.exists()))
    }

    pub fn load() -> Config {
        match std::fs::read_to_string(Self::path()) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => Config::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let p = Self::path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let s = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&p, s).map_err(|e| e.to_string())
    }

    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    pub fn session(&self, id: u64) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }
}
