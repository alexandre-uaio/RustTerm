//! A terminal tab: a pseudo-console running a program, an escape-sequence
//! parser holding the screen, and an egui widget that draws it and turns
//! keys into bytes.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use egui::{Color32, Event, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

use crate::theme::Scheme;
use crate::i18n::tr;

/// What to start in a terminal (kept so the session can be restarted).
#[derive(Clone, Debug)]
pub struct SpawnSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub title: String,
    /// Typed automatically the first time the program asks for a password.
    pub password: Option<String>,
}

pub struct Terminal {
    pub spec: SpawnSpec,
    parser: Arc<Mutex<vt100::Parser>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Option<Box<dyn MasterPty + Send>>,
    child: Option<Box<dyn Child + Send + Sync>>,
    exited: Arc<AtomicBool>,
    pub error: Option<String>,
    rows: u16,
    cols: u16,
    scroll: usize,
    sel_start: Option<(u16, u16)>,
    sel_end: Option<(u16, u16)>,
    pub started: std::time::Instant,
    last_poll: std::time::Instant,
    scrollback: usize,
    /// Waiting for the first draw so the program starts with the real window size.
    pending_start: bool,
    /// How many times the size was sent again after the start.
    reasserts: usize,
}

/// Seconds after the start when the window size is sent again, in case the
/// program (Windows' ssh.exe does this) puts back the size it saw at launch.
const REASSERT_AFTER: [u64; 4] = [2, 6, 15, 30];

/// What happened in the widget this frame that the app has to act on.
#[derive(Default)]
pub struct TermOutput {
    pub focused: bool,
    pub clicked: bool,
    /// Bytes typed by the person (the app sends them here or to every terminal).
    pub typed: Vec<u8>,
    pub copied: Option<String>,
    pub paste_request: bool,
}

impl Terminal {
    pub fn spawn(spec: SpawnSpec, ctx: &egui::Context, scrollback: usize) -> Terminal {
        let mut term = Terminal::new_idle(spec, scrollback);
        term.start_or_report(ctx);
        term
    }

    /// Like `spawn`, but the program only starts when the terminal is first
    /// drawn, so it sees the real number of rows and columns from the start.
    pub fn spawn_deferred(spec: SpawnSpec, scrollback: usize) -> Terminal {
        let mut term = Terminal::new_idle(spec, scrollback);
        term.pending_start = true;
        term
    }

    fn new_idle(spec: SpawnSpec, scrollback: usize) -> Terminal {
        let (rows, cols) = (24, 80);
        let sink: Box<dyn Write + Send> = Box::new(std::io::sink());
        Terminal {
            spec,
            parser: Arc::new(Mutex::new(vt100::Parser::new(rows, cols, scrollback))),
            writer: Arc::new(Mutex::new(sink)),
            master: None,
            child: None,
            exited: Arc::new(AtomicBool::new(false)),
            error: None,
            rows,
            cols,
            scroll: 0,
            sel_start: None,
            sel_end: None,
            started: std::time::Instant::now(),
            last_poll: std::time::Instant::now(),
            scrollback,
            pending_start: false,
            reasserts: 0,
        }
    }

    fn start_or_report(&mut self, ctx: &egui::Context) {
        if let Err(e) = self.start(ctx) {
            self.error = Some(e.clone());
            self.exited.store(true, Ordering::SeqCst);
            let msg = format!("\r\n  Could not start \"{}\": {}\r\n", self.spec.program, e);
            self.parser.lock().unwrap().process(msg.as_bytes());
        }
    }

    /// Sends the current size to the console again a few times after start.
    fn reassert_size(&mut self) {
        let Some(at) = REASSERT_AFTER.get(self.reasserts) else { return };
        if self.started.elapsed().as_secs() < *at {
            return;
        }
        self.reasserts += 1;
        if let Some(m) = &self.master {
            let _ = m.resize(PtySize { rows: self.rows, cols: self.cols, pixel_width: 0, pixel_height: 0 });
        }
    }

    fn start(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let pty = native_pty_system();
        let pair = pty
            .openpty(PtySize { rows: self.rows, cols: self.cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| e.to_string())?;
        let mut cmd = CommandBuilder::new(&self.spec.program);
        for a in &self.spec.args {
            cmd.arg(a);
        }
        if let Some(dir) = &self.spec.cwd {
            if !dir.trim().is_empty() && std::path::Path::new(dir).is_dir() {
                cmd.cwd(dir);
            }
        } else if let Some(home) = dirs::home_dir() {
            cmd.cwd(home);
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        let child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let w = pair.master.take_writer().map_err(|e| e.to_string())?;
        *self.writer.lock().unwrap() = w;
        self.master = Some(pair.master);
        self.child = Some(child);
        self.exited.store(false, Ordering::SeqCst);
        self.started = std::time::Instant::now();
        self.reasserts = 0;

        let parser = self.parser.clone();
        let writer = self.writer.clone();
        let exited = self.exited.clone();
        let ctx = ctx.clone();
        let mut password = self.spec.password.clone().filter(|p| !p.is_empty());
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 16384];
            let mut recent = String::new();
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => {
                        exited.store(true, Ordering::SeqCst);
                        ctx.request_repaint();
                        break;
                    }
                    Ok(n) => {
                        let data = &buf[..n];
                        {
                            let mut p = parser.lock().unwrap();
                            p.process(data);
                            // Answer "where is the cursor?" questions from the console host.
                            if contains(data, b"\x1b[6n") {
                                let (r, c) = p.screen().cursor_position();
                                let reply = format!("\x1b[{};{}R", r + 1, c + 1);
                                let _ = writer.lock().unwrap().write_all(reply.as_bytes());
                            }
                        }
                        if password.is_some() {
                            recent.push_str(&String::from_utf8_lossy(data).to_lowercase());
                            if recent.len() > 512 {
                                let cut = recent.len() - 256;
                                let cut = (cut..recent.len()).find(|i| recent.is_char_boundary(*i)).unwrap_or(0);
                                recent = recent[cut..].to_string();
                            }
                            if recent.contains("password:") || recent.contains("passphrase") {
                                if let Some(pw) = password.take() {
                                    let mut w = writer.lock().unwrap();
                                    let _ = w.write_all(pw.as_bytes());
                                    let _ = w.write_all(b"\r");
                                    let _ = w.flush();
                                }
                            }
                        }
                        ctx.request_repaint();
                    }
                }
            }
        });
        Ok(())
    }

    pub fn restart(&mut self, ctx: &egui::Context) {
        self.kill();
        self.parser = Arc::new(Mutex::new(vt100::Parser::new(self.rows, self.cols, self.scrollback)));
        self.error = None;
        self.scroll = 0;
        if let Err(e) = self.start(ctx) {
            self.error = Some(e.clone());
            self.exited.store(true, Ordering::SeqCst);
        }
    }

    pub fn kill(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
        }
        self.master = None;
        let sink: Box<dyn Write + Send> = Box::new(std::io::sink());
        *self.writer.lock().unwrap() = sink;
        self.exited.store(true, Ordering::SeqCst);
    }

    pub fn is_exited(&mut self) -> bool {
        if self.exited.load(Ordering::SeqCst) {
            return true;
        }
        if self.last_poll.elapsed().as_millis() > 400 {
            self.last_poll = std::time::Instant::now();
            if let Some(c) = &mut self.child {
                if let Ok(Some(_)) = c.try_wait() {
                    self.exited.store(true, Ordering::SeqCst);
                }
            }
        }
        self.exited.load(Ordering::SeqCst)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.scroll = 0;
        let mut w = self.writer.lock().unwrap();
        let _ = w.write_all(bytes);
        let _ = w.flush();
    }

    pub fn paste(&mut self, text: &str) {
        let bracketed = self.parser.lock().unwrap().screen().bracketed_paste();
        let text = text.replace("\r\n", "\r").replace('\n', "\r");
        if bracketed {
            self.write(format!("\x1b[200~{}\x1b[201~", text).as_bytes());
        } else {
            self.write(text.as_bytes());
        }
    }

    pub fn title(&self) -> String {
        let p = self.parser.lock().unwrap();
        let t = p.screen().title().trim().to_string();
        if t.is_empty() {
            self.spec.title.clone()
        } else {
            t
        }
    }

    pub fn size(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    fn resize(&mut self, cols: u16, rows: u16) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        self.cols = cols;
        self.rows = rows;
        self.parser.lock().unwrap().set_size(rows, cols);
        if let Some(m) = &self.master {
            let _ = m.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 });
        }
        self.sel_start = None;
        self.sel_end = None;
    }

    fn selection_range(&self) -> Option<((u16, u16), (u16, u16))> {
        let (a, b) = (self.sel_start?, self.sel_end?);
        if a == b {
            return None;
        }
        Some(if a <= b { (a, b) } else { (b, a) })
    }

    fn selected_text(&self) -> Option<String> {
        let (a, b) = self.selection_range()?;
        let p = self.parser.lock().unwrap();
        let t = p.screen().contents_between(a.0, a.1, b.0, b.1 + 1);
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    }

    /// Draws the terminal into `rect` and collects the keys typed while it has focus.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        id: egui::Id,
        scheme: &Scheme,
        look: &Look,
        copy_on_select: bool,
        paste_on_right_click: bool,
        want_focus: bool,
    ) -> TermOutput {
        let mut out = TermOutput::default();
        let resp = ui.interact(rect, id, Sense::click_and_drag());
        if want_focus || resp.clicked() || resp.drag_started() {
            resp.request_focus();
        }
        out.clicked = resp.clicked() || resp.drag_started();
        let focused = resp.has_focus();
        out.focused = focused;
        if focused {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true },
                )
            });
        }

        let font = look.font.clone();
        let (cw, row_h) = cell_size(ui.ctx(), &font);
        // Line spacing changes the cell height; the text stays centred in it.
        let ch = (row_h * look.line_spacing.clamp(0.7, 2.0)).round().max(4.0);
        let text_dy = ((ch - row_h) / 2.0).round();
        let pad = 6.0;
        let cols = (((rect.width() - pad * 2.0) / cw).floor() as i32).clamp(10, 1000) as u16;
        let rows = (((rect.height() - pad * 2.0) / ch).floor() as i32).clamp(3, 500) as u16;
        self.resize(cols, rows);
        if self.pending_start {
            self.pending_start = false;
            let ctx = ui.ctx().clone();
            self.start_or_report(&ctx);
        } else {
            self.reassert_size();
        }
        let origin = rect.min + Vec2::splat(pad);

        let cell_at = |pos: Pos2| -> (u16, u16) {
            let c = ((pos.x - origin.x) / cw).floor().clamp(0.0, (cols - 1) as f32) as u16;
            let r = ((pos.y - origin.y) / ch).floor().clamp(0.0, (rows - 1) as f32) as u16;
            (r, c)
        };

        // Mouse selection (copy on select) and right-click paste.
        if resp.drag_started() {
            if let Some(p) = resp.interact_pointer_pos() {
                let c = cell_at(p);
                self.sel_start = Some(c);
                self.sel_end = Some(c);
            }
        } else if resp.dragged() {
            if let Some(p) = resp.interact_pointer_pos() {
                self.sel_end = Some(cell_at(p));
            }
        }
        if resp.drag_released() && copy_on_select {
            out.copied = self.selected_text();
        }
        if resp.clicked() {
            self.sel_start = None;
            self.sel_end = None;
        }
        if resp.secondary_clicked() && paste_on_right_click {
            out.paste_request = true;
        }

        let alt_screen = self.parser.lock().unwrap().screen().alternate_screen();
        if resp.hovered() {
            let dy = ui.input(|i| i.raw_scroll_delta.y);
            if dy.abs() > 0.5 {
                let lines = ((dy.abs() / ch).ceil() as usize).max(1);
                if alt_screen {
                    let seq: &[u8] = if dy > 0.0 { b"\x1bOA" } else { b"\x1bOB" };
                    for _ in 0..lines {
                        out.typed.extend_from_slice(seq);
                    }
                } else if dy > 0.0 {
                    self.scroll += lines;
                } else {
                    self.scroll = self.scroll.saturating_sub(lines);
                }
            }
        }

        // Keyboard.
        if focused {
            let app_cursor = self.parser.lock().unwrap().screen().application_cursor();
            let events = ui.input(|i| i.events.clone());
            for ev in &events {
                match ev {
                    Event::Text(t) => out.typed.extend_from_slice(t.as_bytes()),
                    Event::Copy => {
                        if let Some(t) = self.selected_text() {
                            out.copied = Some(t);
                            self.sel_start = None;
                            self.sel_end = None;
                        } else {
                            out.typed.push(0x03);
                        }
                    }
                    Event::Cut => out.typed.push(0x18),
                    Event::Paste(t) => {
                        let bracketed = self.parser.lock().unwrap().screen().bracketed_paste();
                        let t = t.replace("\r\n", "\r").replace('\n', "\r");
                        if bracketed {
                            out.typed.extend_from_slice(format!("\x1b[200~{}\x1b[201~", t).as_bytes());
                        } else {
                            out.typed.extend_from_slice(t.as_bytes());
                        }
                    }
                    Event::Key { key, pressed: true, modifiers, .. } => {
                        if let Some(b) = key_bytes(*key, *modifiers, app_cursor) {
                            out.typed.extend_from_slice(&b);
                        }
                    }
                    _ => {}
                }
            }
            if !out.typed.is_empty() {
                self.sel_start = None;
                self.sel_end = None;
            }
        }

        // Drawing.
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, scheme.bg);
        let sel = self.selection_range();
        let mut p = self.parser.lock().unwrap();
        p.set_scrollback(self.scroll);
        self.scroll = p.screen().scrollback();
        let screen = p.screen();
        let (srows, scols) = screen.size();
        for r in 0..rows.min(srows) {
            let y = origin.y + r as f32 * ch;
            let mut run = String::new();
            let mut run_col = 0u16;
            let mut run_fg = Color32::TRANSPARENT;
            let mut run_underline = false;
            let flush = |run: &mut String, col: u16, fg: Color32, ul: bool| {
                if run.trim().is_empty() {
                    run.clear();
                    return;
                }
                let pos = Pos2::new(origin.x + col as f32 * cw, y);
                painter.text(pos + Vec2::new(0.0, text_dy), egui::Align2::LEFT_TOP, run.as_str(), font.clone(), fg);
                if ul {
                    let w = run.chars().count() as f32 * cw;
                    painter.line_segment(
                        [Pos2::new(pos.x, y + ch - 1.0), Pos2::new(pos.x + w, y + ch - 1.0)],
                        Stroke::new(1.0_f32, fg),
                    );
                }
                run.clear();
            };
            for c in 0..cols.min(scols) {
                let Some(cell) = screen.cell(r, c) else { continue };
                if cell.is_wide_continuation() {
                    continue;
                }
                let mut fg = scheme.color(cell.fgcolor(), true, cell.bold());
                let mut bg = scheme.color(cell.bgcolor(), false, false);
                if cell.inverse() {
                    std::mem::swap(&mut fg, &mut bg);
                }
                let selected = sel.map_or(false, |(a, b)| (r, c) >= a && (r, c) <= b);
                if selected {
                    bg = scheme.selection;
                } else if look.readable && bg != scheme.bg {
                    fg = crate::theme::readable_on(fg, bg);
                }
                let x = origin.x + c as f32 * cw;
                let w = if cell.is_wide() { cw * 2.0 } else { cw };
                if bg != scheme.bg {
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(w + 0.5, ch)), 0.0, bg);
                }
                let txt = cell.contents();
                let ascii = txt.len() == 1 && txt.as_bytes()[0] < 0x80;
                if fg != run_fg || cell.underline() != run_underline || !ascii {
                    flush(&mut run, run_col, run_fg, run_underline);
                    run_col = c;
                    run_fg = fg;
                    run_underline = cell.underline();
                }
                if txt.is_empty() {
                    run.push(' ');
                } else {
                    run.push_str(&txt);
                }
                if !ascii {
                    flush(&mut run, run_col, run_fg, run_underline);
                    run_col = c + 1;
                }
            }
            flush(&mut run, run_col, run_fg, run_underline);
        }

        // Cursor.
        if self.scroll == 0 && !screen.hide_cursor() {
            let (cr, cc) = screen.cursor_position();
            let cur = Rect::from_min_size(
                Pos2::new(origin.x + cc as f32 * cw, origin.y + cr as f32 * ch),
                Vec2::new(cw, ch),
            );
            if focused {
                painter.rect_filled(cur, 1.0, scheme.cursor);
                let txt = screen.cell(cr, cc).map(|c| c.contents()).unwrap_or_default();
                if !txt.trim().is_empty() {
                    painter.text(cur.min + Vec2::new(0.0, text_dy), egui::Align2::LEFT_TOP, txt, font.clone(), scheme.bg);
                }
            } else {
                painter.rect_stroke(cur.shrink(0.5), 1.0, Stroke::new(1.0_f32, scheme.cursor));
            }
        }
        let scrolled = self.scroll;
        drop(p);

        if scrolled > 0 {
            let label = crate::i18n::f(tr("⬆ {} lines up"), &[&scrolled]);
            let pos = Pos2::new(rect.right() - 12.0, rect.top() + 8.0);
            let galley_rect = painter.text(pos, egui::Align2::RIGHT_TOP, &label, FontId::proportional(12.0), scheme.fg);
            painter.rect_filled(galley_rect.expand(4.0), 4.0, scheme.selection.gamma_multiply(0.6));
            painter.text(pos, egui::Align2::RIGHT_TOP, &label, FontId::proportional(12.0), scheme.fg);
        }
        out
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.kill();
    }
}

/// How terminal text is drawn: typeface and size, line spacing, and whether
/// colours are adjusted for legibility.
#[derive(Clone)]
pub struct Look {
    pub font: FontId,
    pub line_spacing: f32,
    pub readable: bool,
}

impl Look {
    pub fn from_settings(s: &crate::config::Settings) -> Look {
        Look { font: FontId::new(s.font_size, s.term_font.family()), line_spacing: s.line_spacing, readable: s.readable_colors }
    }
}

/// Width and height of one terminal cell. The width is measured from laid-out
/// text, because the text layout snaps each letter to whole pixels and the
/// raw font advance would make the grid (and the cursor) drift from the text.
pub fn cell_size(ctx: &egui::Context, font: &FontId) -> (f32, f32) {
    const N: usize = 200;
    ctx.fonts(|f| {
        let w = f.layout_no_wrap("M".repeat(N), font.clone(), Color32::WHITE).size().x / N as f32;
        (w, f.row_height(font))
    })
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Turns a key press into the bytes a terminal program expects.
pub fn key_bytes(key: Key, m: egui::Modifiers, app_cursor: bool) -> Option<Vec<u8>> {
    let arrow = |c: u8| -> Vec<u8> {
        if m.ctrl {
            format!("\x1b[1;5{}", c as char).into_bytes()
        } else if m.shift {
            format!("\x1b[1;2{}", c as char).into_bytes()
        } else if m.alt {
            format!("\x1b[1;3{}", c as char).into_bytes()
        } else if app_cursor {
            vec![0x1b, b'O', c]
        } else {
            vec![0x1b, b'[', c]
        }
    };
    let s = |x: &str| Some(x.as_bytes().to_vec());
    match key {
        Key::Enter => s("\r"),
        Key::Tab => {
            if m.shift {
                s("\x1b[Z")
            } else {
                s("\t")
            }
        }
        Key::Backspace => {
            if m.ctrl {
                s("\x08")
            } else {
                s("\x7f")
            }
        }
        Key::Escape => s("\x1b"),
        Key::ArrowUp => Some(arrow(b'A')),
        Key::ArrowDown => Some(arrow(b'B')),
        Key::ArrowRight => Some(arrow(b'C')),
        Key::ArrowLeft => Some(arrow(b'D')),
        Key::Home => {
            if app_cursor {
                s("\x1bOH")
            } else {
                s("\x1b[H")
            }
        }
        Key::End => {
            if app_cursor {
                s("\x1bOF")
            } else {
                s("\x1b[F")
            }
        }
        Key::PageUp => s("\x1b[5~"),
        Key::PageDown => s("\x1b[6~"),
        Key::Insert => s("\x1b[2~"),
        Key::Delete => s("\x1b[3~"),
        Key::F1 => s("\x1bOP"),
        Key::F2 => s("\x1bOQ"),
        Key::F3 => s("\x1bOR"),
        Key::F4 => s("\x1bOS"),
        Key::F5 => s("\x1b[15~"),
        Key::F6 => s("\x1b[17~"),
        Key::F7 => s("\x1b[18~"),
        Key::F8 => s("\x1b[19~"),
        Key::F9 => s("\x1b[20~"),
        Key::F10 => s("\x1b[21~"),
        Key::F11 => s("\x1b[23~"),
        Key::F12 => s("\x1b[24~"),
        _ => {
            // Ctrl + letter ➡ control character; Alt + letter ➡ ESC prefix.
            let name = key.name();
            if name.len() == 1 {
                let ch = name.as_bytes()[0];
                if ch.is_ascii_alphabetic() && m.ctrl && !m.alt && !m.shift {
                    return Some(vec![ch.to_ascii_lowercase() - b'a' + 1]);
                }
                if ch.is_ascii_alphabetic() && m.alt && !m.ctrl {
                    let c = if m.shift { ch.to_ascii_uppercase() } else { ch.to_ascii_lowercase() };
                    return Some(vec![0x1b, c]);
                }
            }
            if m.ctrl && !m.alt {
                return match key {
                    Key::OpenBracket => s("\x1b"),
                    Key::Backslash => s("\x1c"),
                    Key::CloseBracket => s("\x1d"),
                    Key::Space => s("\x00"),
                    _ => None,
                };
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait_for(t: &Terminal, needle: &str) -> bool {
        for _ in 0..100 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if t.parser.lock().unwrap().screen().contents().contains(needle) {
                return true;
            }
        }
        false
    }

    #[cfg(windows)]
    #[test]
    fn typed_keys_reach_the_shell() {
        let ctx = egui::Context::default();
        let spec = SpawnSpec { program: "cmd.exe".into(), args: vec![], cwd: None, title: "t".into(), password: None };
        let mut t = Terminal::spawn(spec, &ctx, 100);
        assert!(t.error.is_none(), "{:?}", t.error);
        std::thread::sleep(std::time::Duration::from_millis(800));
        t.write(b"echo typed-ok-%COMPUTERNAME:~0,0%42\r");
        assert!(wait_for(&t, "typed-ok-42"), "screen: {}", t.parser.lock().unwrap().screen().contents());
        t.kill();
    }

    #[test]
    fn key_mapping() {
        let none = egui::Modifiers::NONE;
        assert_eq!(key_bytes(Key::Enter, none, false).unwrap(), b"\r");
        assert_eq!(key_bytes(Key::ArrowUp, none, true).unwrap(), b"\x1bOA");
        assert_eq!(key_bytes(Key::C, egui::Modifiers::CTRL, false).unwrap(), vec![3u8]);
    }

    #[cfg(windows)]
    #[test]
    #[ignore]
    fn backspace_in_powershell() {
        let ctx = egui::Context::default();
        let spec = SpawnSpec { program: "powershell.exe".into(), args: vec!["-NoLogo".into()], cwd: None, title: "t".into(), password: None };
        let mut t = Terminal::spawn(spec, &ctx, 100);
        t.resize(100, 30);
        std::thread::sleep(std::time::Duration::from_millis(6000));
        for b in [&b"echo abcdef"[..], b"", b"", b"XY", b"[D", b"[D", b"[3~", b"Q"] {
            t.write(b);
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        let p = t.parser.lock().unwrap();
        let sc = p.screen();
        let (r, c) = sc.cursor_position();
        let mut dump = String::new();
        for row in sc.rows(0, 100) { dump.push_str(&format!("|{}|
", row)); }
        let line: String = sc.rows(0, 100).nth(r as usize).unwrap_or_default();
        println!("{}", dump);
        println!("cursor=({},{}) line={:?}", r, c, line);
        for col in 0..20u16 { if let Some(cell) = sc.cell(r, col) { print!("[{}:{}{}]", col, cell.contents(), if cell.is_wide() {"W"} else {""}); } }
        println!();
        drop(p);
        t.kill();
    }

    #[test]
    fn glyph_advance_matches_grid() {
        for ppp in [1.0f32, 1.25, 1.5] {
            let ctx = egui::Context::default();
            crate::fonts::install(&ctx);
            let mut raw = egui::RawInput::default();
            raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
            let _ = ctx.run(raw.clone(), |_| {});
            let _ = ctx.run(raw, |ctx| {
                for size in [13.0f32, 14.0, 15.0] {
                    let font = FontId::monospace(size);
                    let cw = cell_size(ctx, &font).0;
                    let s: String = "echo abcdef ".repeat(10);
                    let w = ctx.fonts(|f| f.layout_no_wrap(s.clone(), font.clone(), Color32::WHITE).size().x);
                    println!("ppp={} size={} cw={} real={} drift_over_120={}", ctx.pixels_per_point(), size, cw, w / 120.0, w - cw * 120.0);
                    assert!((w - cw * 120.0).abs() < 1.0, "text drifts away from the cursor grid");
                }
            });
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore]
    fn clear_after_resize_raw() {
        use std::io::{Read, Write};
        let pty = native_pty_system();
        let pair = pty.openpty(PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 }).unwrap();
        let mut cmd = CommandBuilder::new("powershell.exe");
        cmd.args(["-NoLogo", "-NoProfile"]);
        let _child = pair.slave.spawn_command(cmd).unwrap();
        let mut reader = pair.master.try_clone_reader().unwrap();
        let mut w = pair.master.take_writer().unwrap();
        let raw = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
        let r2 = raw.clone();
        std::thread::spawn(move || {
            let mut b = [0u8; 4096];
            while let Ok(n) = reader.read(&mut b) { if n == 0 { break; } r2.lock().unwrap().extend_from_slice(&b[..n]); }
        });
        let mut parser = vt100::Parser::new(24, 80, 100);
        std::thread::sleep(std::time::Duration::from_millis(30));
        parser.set_size(51, 196);
        pair.master.resize(PtySize { rows: 51, cols: 196, pixel_width: 0, pixel_height: 0 }).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(800));
        w.write_all(b"1..120 | % { \"line $_\" }\r").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let mark = raw.lock().unwrap().len();
        w.write_all(b"Write-Host -NoNewline \"$([char]27)[H$([char]27)[2J$([char]27)[3J\"\r").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let before = raw.lock().unwrap().len();
        pair.master.resize(PtySize { rows: 51, cols: 196, pixel_width: 0, pixel_height: 0 }).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(800));
        println!("bytes after same-size resize: {:?}", String::from_utf8_lossy(&raw.lock().unwrap()[before..]));
        let data = raw.lock().unwrap().clone();
        parser.process(&data);
        let after = String::from_utf8_lossy(&data[mark..]).to_string();
        println!("EL count after clear: {}", after.matches("[K").count());
        println!("RAW START: {:?}", String::from_utf8_lossy(&data[..mark.min(600)]));
        for (i, row) in parser.screen().rows(0, 196).enumerate() { if !row.trim().is_empty() { println!("{:2}|{}|", i, row); } }
    }

    /// The program must start with the size the window really has, and a
    /// clear must then wipe every row.
    #[cfg(windows)]
    #[test]
    fn deferred_start_uses_real_size_and_clear_wipes_all_rows() {
        let ctx = egui::Context::default();
        let spec = SpawnSpec {
            program: "powershell.exe".into(),
            args: vec!["-NoLogo".into(), "-NoProfile".into()],
            cwd: None,
            title: "t".into(),
            password: None,
        };
        let mut t = Terminal::spawn_deferred(spec, 1000);
        let scheme = crate::theme::Scheme::get(crate::theme::SchemeName::Midnight);
        let mut frame = |t: &mut Terminal| {
            let _ = ctx.run(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0))),
                ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect = ui.max_rect();
                    t.ui(ui, rect, egui::Id::new("t"), &scheme, &Look { font: FontId::monospace(14.0), line_spacing: 1.0, readable: true }, true, true, false);
                });
            });
        };
        frame(&mut t);
        frame(&mut t);
        let (cols, rows) = t.size();
        assert!(rows > 30, "rows={}", rows);
        assert!(t.master.is_some(), "program did not start on first draw");
        std::thread::sleep(std::time::Duration::from_millis(2500));
        t.write(b"\"SIZE=$($Host.UI.RawUI.WindowSize.Width)x$($Host.UI.RawUI.WindowSize.Height)\"\r");
        let want = format!("SIZE={}x{}", cols, rows);
        assert!(wait_for(&t, &want), "expected {} in: {}", want, t.parser.lock().unwrap().screen().contents());
        t.write(b"1..150 | % { \"filler $_\" }\r");
        assert!(wait_for(&t, "filler 150"));
        t.write(b"Clear-Host\r");
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let text = t.parser.lock().unwrap().screen().contents();
        assert!(!text.contains("filler"), "rows left after clear: {}", text);
        t.kill();
    }
}
