//! Remote file browser: an SFTP connection living in its own thread, driven
//! by commands and answering with messages.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use russh::keys::{load_secret_key, PrivateKeyWithHashAlg};
use russh_sftp::client::SftpSession;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use crate::i18n::tr;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: u64,
    pub perm: u32,
}

#[derive(Clone, Debug)]
pub struct ConnectInfo {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub key_path: String,
}

pub enum Cmd {
    List(String),
    Download { remote: String, local: PathBuf },
    Upload { local: PathBuf, remote_dir: String },
    Mkdir(String),
    Delete { path: String, is_dir: bool },
    Rename { from: String, to: String },
    ReadFile(String),
    WriteFile { path: String, data: Vec<u8> },
}

pub enum Msg {
    Connected { home: String },
    Listing { path: String, entries: Vec<Entry> },
    FileContent { path: String, data: Vec<u8> },
    Saved(String),
    Info(String),
    Error(String),
    Failed(String),
}

#[derive(PartialEq)]
pub enum State {
    Connecting,
    Connected,
    Failed(String),
}

pub struct Client {
    tx: UnboundedSender<Cmd>,
    rx: Receiver<Msg>,
    pub state: State,
    pub info: ConnectInfo,
    pub cwd: String,
    pub path_edit: String,
    pub entries: Vec<Entry>,
    pub selected: Option<String>,
    pub busy: u32,
    pub status: String,
    pub rename: Option<(String, String)>,
    pub new_folder: Option<String>,
    pub confirm_delete: Option<(String, bool)>,
}

pub fn join(dir: &str, name: &str) -> String {
    if dir.ends_with('/') {
        format!("{}{}", dir, name)
    } else {
        format!("{}/{}", dir, name)
    }
}

pub fn parent(dir: &str) -> String {
    let t = dir.trim_end_matches('/');
    match t.rfind('/') {
        Some(0) | None => "/".into(),
        Some(i) => t[..i].to_string(),
    }
}

impl Client {
    pub fn connect(info: ConnectInfo, ctx: &egui::Context) -> Client {
        let (tx, crx) = unbounded_channel::<Cmd>();
        let (mtx, rx) = channel::<Msg>();
        let ctx2 = ctx.clone();
        let info2 = info.clone();
        std::thread::spawn(move || worker(info2, crx, mtx, ctx2));
        Client {
            tx,
            rx,
            state: State::Connecting,
            info,
            cwd: String::new(),
            path_edit: String::new(),
            entries: vec![],
            selected: None,
            busy: 1,
            status: tr("Connecting…").into(),
            rename: None,
            new_folder: None,
            confirm_delete: None,
        }
    }

    pub fn send(&mut self, cmd: Cmd) {
        self.busy += 1;
        let _ = self.tx.send(cmd);
    }

    pub fn list(&mut self, path: &str) {
        self.send(Cmd::List(path.to_string()));
    }

    /// Takes the worker's answers; returns files that were opened for editing.
    pub fn poll(&mut self) -> Vec<(String, Vec<u8>)> {
        let mut opened = vec![];
        while let Ok(m) = self.rx.try_recv() {
            self.busy = self.busy.saturating_sub(1);
            match m {
                Msg::Connected { home } => {
                    self.state = State::Connected;
                    self.status = crate::i18n::f(tr("Connected to {}"), &[&self.info.host]);
                    self.list(&home);
                }
                Msg::Listing { path, mut entries } => {
                    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
                    self.cwd = path.clone();
                    self.path_edit = path;
                    self.entries = entries;
                    self.selected = None;
                }
                Msg::FileContent { path, data } => opened.push((path, data)),
                Msg::Saved(p) => self.status = crate::i18n::f(tr("Saved {}"), &[&p]),
                Msg::Info(s) => {
                    self.status = s;
                    let cwd = self.cwd.clone();
                    if !cwd.is_empty() {
                        self.list(&cwd);
                    }
                }
                Msg::Error(e) => self.status = format!("⚠ {}", e),
                Msg::Failed(e) => {
                    self.state = State::Failed(e.clone());
                    self.status = e;
                    self.busy = 0;
                }
            }
        }
        opened
    }
}

struct Handler;

impl russh::client::Handler for Handler {
    type Error = russh::Error;

    async fn check_server_key(&mut self, _key: &russh::keys::PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        // The terminal tab (OpenSSH) already checks the server against known_hosts.
        Ok(true)
    }
}

fn worker(info: ConnectInfo, rx: UnboundedReceiver<Cmd>, tx: Sender<Msg>, ctx: egui::Context) {
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            let _ = tx.send(Msg::Failed(crate::i18n::f(tr("Could not start the network engine: {}"), &[&e])));
            ctx.request_repaint();
            return;
        }
    };
    rt.block_on(run(info, rx, tx, ctx));
}

async fn run(info: ConnectInfo, mut rx: UnboundedReceiver<Cmd>, tx: Sender<Msg>, ctx: egui::Context) {
    let send = |m: Msg| {
        let _ = tx.send(m);
        ctx.request_repaint();
    };
    let (_handle, sftp) = match open_session(&info).await {
        Ok(x) => x,
        Err(e) => {
            send(Msg::Failed(e));
            return;
        }
    };
    let home = sftp.canonicalize(".").await.unwrap_or_else(|_| "/".into());
    send(Msg::Connected { home });

    while let Some(cmd) = rx.recv().await {
        let result = handle(&sftp, cmd).await;
        match result {
            Ok(m) => send(m),
            Err(e) => send(Msg::Error(e)),
        }
    }
}

async fn handle(sftp: &SftpSession, cmd: Cmd) -> Result<Msg, String> {
    let es = |e: russh_sftp::client::error::Error| e.to_string();
    match cmd {
        Cmd::List(path) => {
            let path = sftp.canonicalize(path.as_str()).await.unwrap_or(path);
            let list = sftp.read_dir(path.as_str()).await.map_err(|e| crate::i18n::f(tr("Cannot open {}: {}"), &[&path, &e]))?;
            let entries = list
                .filter_map(|e| {
                    let name = e.file_name();
                    if name == "." || name == ".." {
                        return None;
                    }
                    let m = e.metadata();
                    Some(Entry {
                        name,
                        is_dir: e.file_type().is_dir(),
                        size: m.size.unwrap_or(0),
                        mtime: m.mtime.unwrap_or(0) as u64,
                        perm: m.permissions.unwrap_or(0),
                    })
                })
                .collect();
            Ok(Msg::Listing { path, entries })
        }
        Cmd::Download { remote, local } => {
            let mut f = sftp.open(remote.as_str()).await.map_err(es)?;
            let mut out = tokio::fs::File::create(&local).await.map_err(|e| e.to_string())?;
            let n = tokio::io::copy(&mut f, &mut out).await.map_err(|e| e.to_string())?;
            out.flush().await.map_err(|e| e.to_string())?;
            let _ = f.shutdown().await;
            Ok(Msg::Info(crate::i18n::f(tr("Downloaded {} ({})"), &[&remote, &human_size(n)])))
        }
        Cmd::Upload { local, remote_dir } => {
            let name = local.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let remote = join(&remote_dir, &name);
            let mut inp = tokio::fs::File::open(&local).await.map_err(|e| e.to_string())?;
            let mut f = sftp.create(remote.as_str()).await.map_err(es)?;
            let n = tokio::io::copy(&mut inp, &mut f).await.map_err(|e| e.to_string())?;
            f.shutdown().await.map_err(|e| e.to_string())?;
            Ok(Msg::Info(crate::i18n::f(tr("Uploaded {} ({})"), &[&name, &human_size(n)])))
        }
        Cmd::Mkdir(p) => {
            sftp.create_dir(p.as_str()).await.map_err(es)?;
            Ok(Msg::Info(crate::i18n::f(tr("Created folder {}"), &[&p])))
        }
        Cmd::Delete { path, is_dir } => {
            if is_dir {
                remove_tree(sftp, &path).await?;
            } else {
                sftp.remove_file(path.as_str()).await.map_err(es)?;
            }
            Ok(Msg::Info(crate::i18n::f(tr("Deleted {}"), &[&path])))
        }
        Cmd::Rename { from, to } => {
            sftp.rename(from.as_str(), to.as_str()).await.map_err(es)?;
            Ok(Msg::Info(crate::i18n::f(tr("Renamed to {}"), &[&to])))
        }
        Cmd::ReadFile(path) => {
            let data = sftp.read(path.as_str()).await.map_err(es)?;
            Ok(Msg::FileContent { path, data })
        }
        Cmd::WriteFile { path, data } => {
            sftp.write(path.as_str(), &data).await.map_err(es)?;
            Ok(Msg::Saved(path))
        }
    }
}

/// Deletes a folder and everything inside it (deepest first).
async fn remove_tree(sftp: &SftpSession, root: &str) -> Result<(), String> {
    let mut dirs = vec![root.to_string()];
    let mut order = vec![];
    while let Some(dir) = dirs.pop() {
        let list = sftp.read_dir(dir.as_str()).await.map_err(|e| e.to_string())?;
        for e in list {
            let name = e.file_name();
            if name == "." || name == ".." {
                continue;
            }
            let child = join(&dir, &name);
            if e.file_type().is_dir() {
                dirs.push(child);
            } else {
                sftp.remove_file(child.as_str()).await.map_err(|e| e.to_string())?;
            }
        }
        order.push(dir);
    }
    for dir in order.into_iter().rev() {
        sftp.remove_dir(dir.as_str()).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn open_session(info: &ConnectInfo) -> Result<(russh::client::Handle<Handler>, SftpSession), String> {
    let config = Arc::new(russh::client::Config {
        inactivity_timeout: None,
        keepalive_interval: Some(Duration::from_secs(30)),
        ..Default::default()
    });
    let addr = (info.host.clone(), info.port);
    let mut h = match tokio::time::timeout(Duration::from_secs(15), russh::client::connect(config, addr, Handler)).await {
        Err(_) => return Err(crate::i18n::f(tr("{}:{} did not answer in time."), &[&info.host, &info.port])),
        Ok(Err(e)) => return Err(crate::i18n::f(tr("Could not connect to {}:{}: {}"), &[&info.host, &info.port, &e])),
        Ok(Ok(h)) => h,
    };
    let user = if info.user.trim().is_empty() { whoami() } else { info.user.trim().to_string() };

    // 1. Keys: the session's key file, then the usual files in ~/.ssh.
    let mut keys: Vec<(PathBuf, Option<String>)> = vec![];
    if !info.key_path.trim().is_empty() {
        let pass = if info.password.is_empty() { None } else { Some(info.password.clone()) };
        keys.push((PathBuf::from(info.key_path.trim()), pass));
    }
    if let Some(home) = dirs::home_dir() {
        for k in ["id_ed25519", "id_ecdsa", "id_rsa"] {
            let p = home.join(".ssh").join(k);
            if p.exists() {
                keys.push((p, None));
            }
        }
    }
    let mut authed = false;
    let mut tried: Vec<&str> = vec![];
    for (path, pass) in keys {
        let Ok(key) = load_secret_key(&path, pass.as_deref()) else { continue };
        tried.push(tr("key"));
        let hash = h.best_supported_rsa_hash().await.ok().flatten().flatten();
        if let Ok(r) = h.authenticate_publickey(user.clone(), PrivateKeyWithHashAlg::new(Arc::new(key), hash)).await {
            if r.success() {
                authed = true;
                break;
            }
        }
    }

    // 2. Password, then keyboard-interactive (servers that only ask "Password:" that way).
    if !authed && !info.password.is_empty() {
        tried.push(tr("password"));
        if let Ok(r) = h.authenticate_password(user.clone(), info.password.clone()).await {
            authed = r.success();
        }
        if !authed {
            use russh::client::KeyboardInteractiveAuthResponse as K;
            let mut step = h.authenticate_keyboard_interactive_start(user.clone(), None::<String>).await;
            for _ in 0..6 {
                match step {
                    Ok(K::Success) => {
                        authed = true;
                        break;
                    }
                    Ok(K::InfoRequest { prompts, .. }) => {
                        let answers = prompts.iter().map(|p| if p.echo { String::new() } else { info.password.clone() }).collect();
                        step = h.authenticate_keyboard_interactive_respond(answers).await;
                    }
                    _ => break,
                }
            }
        }
    }
    if !authed {
        return Err(if tried.is_empty() {
            tr("A password or key is needed to open the file browser.").into()
        } else {
            crate::i18n::f(tr("Sign-in refused ({} tried). Check the user name and password."), &[&tried.join(", ")])
        });
    }

    let channel = h.channel_open_session().await.map_err(|e| e.to_string())?;
    channel
        .request_subsystem(true, "sftp")
        .await
        .map_err(|e| crate::i18n::f(tr("The server refused the file transfer channel: {}"), &[&e]))?;
    let sftp = SftpSession::new(channel.into_stream())
        .await
        .map_err(|e| crate::i18n::f(tr("The server refused the file transfer channel: {}"), &[&e]))?;
    Ok((h, sftp))
}

fn whoami() -> String {
    std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "root".into())
}

pub fn human_size(n: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} {}", n, units[0])
    } else {
        format!("{:.1} {}", v, units[i])
    }
}

pub fn perm_string(p: u32) -> String {
    let mut s = String::new();
    s.push(if p & 0o040000 != 0 { 'd' } else { '-' });
    for shift in [6, 3, 0] {
        let b = (p >> shift) & 7;
        s.push(if b & 4 != 0 { 'r' } else { '-' });
        s.push(if b & 2 != 0 { 'w' } else { '-' });
        s.push(if b & 1 != 0 { 'x' } else { '-' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Key exchange with a modern public server (no credentials are sent).
    #[test]
    #[ignore]
    fn modern_key_exchange() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let config = Arc::new(russh::client::Config::default());
            let mut h = russh::client::connect(config, ("github.com", 22), Handler).await.expect("handshake");
            let r = h.authenticate_none("git").await.expect("auth none");
            assert!(!r.success());
        });
    }
}
