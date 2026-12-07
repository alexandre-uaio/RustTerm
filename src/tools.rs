//! Small network tools: a TCP port scanner.

use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use crate::i18n::tr;

pub struct PortScanner {
    pub host: String,
    pub from: u16,
    pub to: u16,
    pub timeout_ms: u64,
    pub open: Arc<Mutex<Vec<u16>>>,
    pub done: Arc<AtomicUsize>,
    pub total: usize,
    pub running: Arc<AtomicBool>,
    pub error: Option<String>,
}

impl Default for PortScanner {
    fn default() -> Self {
        PortScanner {
            host: "127.0.0.1".into(),
            from: 1,
            to: 1024,
            timeout_ms: 300,
            open: Arc::new(Mutex::new(vec![])),
            done: Arc::new(AtomicUsize::new(0)),
            total: 0,
            running: Arc::new(AtomicBool::new(false)),
            error: None,
        }
    }
}

pub fn service_name(port: u16) -> &'static str {
    match port {
        21 => "FTP",
        22 => tr("SSH"),
        23 => "Telnet",
        25 => "SMTP",
        53 => "DNS",
        80 => "HTTP",
        110 => "POP3",
        135 => "RPC",
        139 => "NetBIOS",
        143 => "IMAP",
        443 => "HTTPS",
        445 => "SMB",
        3306 => "MySQL",
        3389 => "RDP",
        5432 => "PostgreSQL",
        5900 => "VNC",
        6379 => "Redis",
        8080 => "HTTP alt",
        _ => "",
    }
}

impl PortScanner {
    pub fn start(&mut self, ctx: &egui::Context) {
        self.error = None;
        let addr = match (self.host.trim(), 0u16).to_socket_addrs().ok().and_then(|mut a| a.next()) {
            Some(a) => a.ip(),
            None => {
                self.error = Some(crate::i18n::f(tr("Cannot find host \"{}\""), &[&self.host]));
                return;
            }
        };
        let (from, to) = (self.from.min(self.to), self.from.max(self.to));
        self.open = Arc::new(Mutex::new(vec![]));
        self.done = Arc::new(AtomicUsize::new(0));
        self.total = (to - from) as usize + 1;
        self.running = Arc::new(AtomicBool::new(true));
        let next = Arc::new(AtomicUsize::new(from as usize));
        let workers = 64.min(self.total);
        let finished = Arc::new(AtomicUsize::new(0));
        for _ in 0..workers {
            let (open, done, running, next, finished, ctx) =
                (self.open.clone(), self.done.clone(), self.running.clone(), next.clone(), finished.clone(), ctx.clone());
            let timeout = Duration::from_millis(self.timeout_ms.max(50));
            std::thread::spawn(move || {
                loop {
                    if !running.load(Ordering::SeqCst) {
                        break;
                    }
                    let p = next.fetch_add(1, Ordering::SeqCst);
                    if p > to as usize {
                        break;
                    }
                    let sa = std::net::SocketAddr::new(addr, p as u16);
                    if TcpStream::connect_timeout(&sa, timeout).is_ok() {
                        let mut o = open.lock().unwrap();
                        o.push(p as u16);
                        o.sort();
                    }
                    done.fetch_add(1, Ordering::SeqCst);
                    ctx.request_repaint();
                }
                if finished.fetch_add(1, Ordering::SeqCst) + 1 == workers {
                    running.store(false, Ordering::SeqCst);
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}
