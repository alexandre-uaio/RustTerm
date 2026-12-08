//! Demo and recording mode, used to make pictures and videos of RustTerm for
//! the documentation and for social media.
//!
//! Command line (all optional):
//!   --split columns|rows|grid   start with several terminals on screen
//!   --show about|settings|tunnels|help|scanner   open a window at start
//!   --side sessions|files|tools|macros|hidden    pick the side panel
//!   --multiexec                 start with MultiExec on
//!   --type "text"               type this into the terminal, like a person
//!                               (repeatable; "\n" presses Enter)
//!   --type-file <file>          type each line of the file, pressing Enter
//!   --type-delay <seconds>      wait before typing starts (default 2.5)
//!   --shot-delay <seconds>      with --screenshot: wait this long first
//!   --record <folder>          save the window as numbered PNG frames
//!   --seconds <n> / --fps <n>   how long and how often to record (8 s, 15)
//!   --size <width>x<height>     window size

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Default, Clone)]
pub struct Launch {
    pub screenshot: Option<PathBuf>,
    pub open_local: bool,
    pub open_sessions: Vec<String>,
    pub split: Option<String>,
    pub show: Vec<String>,
    pub side: Option<String>,
    pub multiexec: bool,
    pub typing: Vec<String>,
    pub type_delay: Option<f32>,
    pub shot_delay: Option<f32>,
    pub record: Option<PathBuf>,
    pub seconds: Option<f32>,
    pub fps: Option<f32>,
    pub size: Option<[f32; 2]>,
}

impl Launch {
    pub fn parse(args: &[String]) -> Launch {
        let mut l = Launch::default();
        let mut i = 1;
        while i < args.len() {
            let next = args.get(i + 1).cloned();
            let mut took = true;
            match (args[i].as_str(), next) {
                ("--screenshot", Some(v)) => l.screenshot = Some(PathBuf::from(v)),
                ("--session", Some(v)) => l.open_sessions.push(v),
                ("--split", Some(v)) => l.split = Some(v.to_lowercase()),
                ("--show", Some(v)) => l.show.push(v.to_lowercase()),
                ("--side", Some(v)) => l.side = Some(v.to_lowercase()),
                ("--type", Some(v)) => l.typing.push(v.replace("\\n", "\n")),
                ("--type-file", Some(v)) => {
                    // One command per line; each is typed and then Enter is pressed.
                    let text = std::fs::read_to_string(&v).unwrap_or_default();
                    l.typing.extend(text.lines().filter(|s| !s.trim().is_empty()).map(|s| format!("{}\n", s)));
                }
                ("--type-delay", Some(v)) => l.type_delay = v.parse().ok(),
                ("--shot-delay", Some(v)) => l.shot_delay = v.parse().ok(),
                ("--record", Some(v)) => l.record = Some(PathBuf::from(v)),
                ("--seconds", Some(v)) => l.seconds = v.parse().ok(),
                ("--fps", Some(v)) => l.fps = v.parse().ok(),
                ("--size", Some(v)) => {
                    let mut it = v.split(['x', 'X']).filter_map(|n| n.trim().parse::<f32>().ok());
                    if let (Some(w), Some(h)) = (it.next(), it.next()) {
                        l.size = Some([w, h]);
                    }
                }
                _ => {
                    took = false;
                    match args[i].as_str() {
                        "--local" => l.open_local = true,
                        "--multiexec" => l.multiexec = true,
                        _ => {}
                    }
                }
            }
            i += if took { 2 } else { 1 };
        }
        l
    }

    /// True when the window is being captured rather than used.
    pub fn capturing(&self) -> bool {
        self.screenshot.is_some() || self.record.is_some()
    }
}

/// Types text into the active terminal at a human pace.
pub struct Typist {
    queue: VecDeque<String>,
    current: Vec<char>,
    pos: usize,
    next_at: Instant,
}

impl Typist {
    pub fn new(lines: Vec<String>, delay: f32) -> Option<Typist> {
        if lines.is_empty() {
            return None;
        }
        Some(Typist {
            queue: lines.into(),
            current: vec![],
            pos: 0,
            next_at: Instant::now() + Duration::from_secs_f32(delay.max(0.0)),
        })
    }

    /// The next keystrokes to send, if it's time for them.
    pub fn tick(&mut self) -> Option<String> {
        let now = Instant::now();
        if now < self.next_at {
            return None;
        }
        if self.pos >= self.current.len() {
            self.current = self.queue.pop_front()?.chars().collect();
            self.pos = 0;
        }
        let c = self.current[self.pos];
        self.pos += 1;
        let pause = if self.pos >= self.current.len() {
            2.2 // let the output show before the next command
        } else if c == ' ' {
            0.11
        } else {
            0.055 + 0.03 * ((self.pos * 7 % 5) as f32 / 4.0)
        };
        self.next_at = now + Duration::from_secs_f32(pause);
        Some(if c == '\n' { "\r".to_string() } else { c.to_string() })
    }
}

/// Saves the window as numbered PNG frames on a background thread, plus a
/// `timestamps.txt` with when each frame was taken (milliseconds).
pub struct Recorder {
    start: Instant,
    seconds: f32,
    step: f64,
    next: f64,
    pending: bool,
    count: u32,
    tx: Option<mpsc::Sender<(u32, u64, egui::ColorImage)>>,
    worker: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn new(dir: PathBuf, seconds: f32, fps: f32) -> Recorder {
        let _ = std::fs::create_dir_all(&dir);
        let (tx, rx) = mpsc::channel::<(u32, u64, egui::ColorImage)>();
        let worker = std::thread::spawn(move || {
            let mut stamps = String::new();
            for (n, ms, img) in rx {
                let [w, h] = img.size;
                let mut rgb = Vec::with_capacity(w * h * 3);
                for p in &img.pixels {
                    rgb.extend_from_slice(&[p.r(), p.g(), p.b()]);
                }
                let path = dir.join(format!("frame_{:05}.png", n));
                let _ = image::save_buffer(&path, &rgb, w as u32, h as u32, image::ColorType::Rgb8);
                stamps.push_str(&format!("{} {}\n", n, ms));
            }
            let _ = std::fs::write(dir.join("timestamps.txt"), stamps);
        });
        Recorder {
            start: Instant::now() + Duration::from_millis(900), // let the window settle
            seconds,
            step: 1.0 / fps.clamp(1.0, 60.0) as f64,
            next: 0.0,
            pending: false,
            count: 0,
            tx: Some(tx),
            worker: Some(worker),
        }
    }

    /// Call once per frame. Returns true when recording has finished.
    pub fn tick(&mut self, ctx: &egui::Context) -> bool {
        ctx.request_repaint();
        let now = Instant::now();
        if now < self.start {
            return false;
        }
        let t = (now - self.start).as_secs_f64();
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = shot {
            self.pending = false;
            if let Some(tx) = &self.tx {
                let _ = tx.send((self.count, (t * 1000.0) as u64, (*img).clone()));
            }
            self.count += 1;
        }
        if t >= self.seconds as f64 {
            if !self.pending {
                self.tx = None;
                if let Some(w) = self.worker.take() {
                    let _ = w.join();
                }
                return true;
            }
            return false;
        }
        if !self.pending && t >= self.next {
            self.pending = true;
            self.next += self.step;
            if self.next < t {
                self.next = t + self.step;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        false
    }
}
