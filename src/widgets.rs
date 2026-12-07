//! Small custom widgets and helpers used by the main window.

use egui::{vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};

use crate::config::{Session, SessionKind};
use crate::sftp;
use crate::theme::{self, ACCENT, ACCENT_SOFT, GREEN, ORANGE};
use crate::i18n::tr;

pub fn window_icon() -> egui::IconData {
    let n = 64usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * n + x) * 4;
            let inside = x > 3 && x < n - 4 && y > 3 && y < n - 4;
            let t = y as f32 / n as f32;
            let (mut r, mut g, mut b) = ((30.0 + 20.0 * t) as u8, (90.0 + 40.0 * t) as u8, (200.0 + 40.0 * t) as u8);
            let dy = (y as i32 - 32).abs();
            let chevron = x >= 14 && x <= 30 && dy <= 12 && ((x as i32 - 14) - (12 - dy)).abs() <= 2;
            let underscore = x >= 32 && x <= 48 && y >= 42 && y <= 46;
            if chevron || underscore {
                r = 255;
                g = 255;
                b = 255;
            }
            rgba[i] = r;
            rgba[i + 1] = g;
            rgba[i + 2] = b;
            rgba[i + 3] = if inside { 255 } else { 0 };
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

pub fn sftp_info(s: &Session, password: &str) -> sftp::ConnectInfo {
    sftp::ConnectInfo {
        host: s.host.trim().to_string(),
        port: s.port,
        user: s.user.trim().to_string(),
        password: password.to_string(),
        key_path: s.key_path.trim().to_string(),
    }
}

pub fn keygen_command() -> String {
    let path = dirs::home_dir()
        .map(|h| h.join(".ssh").join("id_ed25519").display().to_string())
        .unwrap_or_else(|| "id_ed25519".into());
    let win = r"C:\Windows\System32\OpenSSH\ssh-keygen.exe";
    if cfg!(windows) && std::path::Path::new(win).exists() {
        format!("\"{}\" -t ed25519 -f \"{}\"", win, path)
    } else {
        format!("ssh-keygen -t ed25519 -f \"{}\"", path)
    }
}

pub fn open_folder(p: &std::path::Path) {
    let prog = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(prog).arg(p).spawn();
}

pub fn open_entry(c: &mut sftp::Client, e: &sftp::Entry) {
    let p = sftp::join(&c.cwd, &e.name);
    if e.is_dir {
        c.list(&p);
    } else if e.size > 5 * 1024 * 1024 {
        c.status = tr("Files over 5 MB open best after downloading.").into();
    } else {
        c.send(sftp::Cmd::ReadFile(p));
    }
}

pub fn download(c: &mut sftp::Client, e: &sftp::Entry) {
    if let Some(local) = rfd::FileDialog::new().set_file_name(&e.name).save_file() {
        let remote = sftp::join(&c.cwd, &e.name);
        c.send(sftp::Cmd::Download { remote, local });
        c.status = crate::i18n::f(tr("Downloading {}…"), &[&e.name]);
    }
}

pub fn tool_button(ui: &mut Ui, icon: &str, label: &str, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(70.0, 52.0), Sense::click());
    let text = ui.visuals().text_color();
    let bg = if active {
        ACCENT_SOFT
    } else if resp.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    let p = ui.painter();
    p.rect_filled(rect.shrink(1.0), 7.0, bg);
    p.text(
        rect.center_top() + vec2(0.0, 18.0),
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(21.0),
        if active { ACCENT } else { text },
    );
    p.text(rect.center_bottom() - vec2(0.0, 11.0), Align2::CENTER_CENTER, label, FontId::proportional(11.5), text);
    resp
}

pub fn wide_button(ui: &mut Ui, icon: &str, label: &str) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let text = ui.visuals().text_color();
    let p = ui.painter();
    p.text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(15.0), ACCENT);
    p.text(rect.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), text);
    resp
}

pub fn kind_color(k: SessionKind) -> Color32 {
    match k {
        SessionKind::Ssh => ACCENT,
        SessionKind::Local => GREEN,
        SessionKind::Command => ORANGE,
    }
}

pub fn session_row(ui: &mut Ui, s: &Session, dark: bool) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 38.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let p = ui.painter();
    let icon_rect = Rect::from_center_size(rect.left_center() + vec2(16.0, 0.0), vec2(26.0, 26.0));
    p.rect_filled(icon_rect, 6.0, kind_color(s.kind).gamma_multiply(0.25));
    p.text(icon_rect.center(), Align2::CENTER_CENTER, s.kind.icon(), FontId::proportional(14.0), kind_color(s.kind));
    p.text(rect.left_top() + vec2(36.0, 4.0), Align2::LEFT_TOP, s.display_name(), FontId::proportional(14.0), ui.visuals().text_color());
    p.text(rect.left_bottom() + vec2(36.0, -4.0), Align2::LEFT_BOTTOM, s.subtitle(), FontId::proportional(11.0), theme::muted(dark));
    resp.on_hover_text(crate::i18n::f(tr("{} — double-click to connect"), &[&s.subtitle()]))
}

pub fn session_card(ui: &mut Ui, s: &Session, w: f32, dark: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 62.0), Sense::click());
    let fill = if resp.hovered() { ui.visuals().widgets.hovered.weak_bg_fill } else { ui.visuals().faint_bg_color };
    let p = ui.painter();
    p.rect(rect, 8.0, fill, Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color));
    let icon_rect = Rect::from_center_size(rect.left_center() + vec2(28.0, 0.0), vec2(36.0, 36.0));
    p.rect_filled(icon_rect, 8.0, kind_color(s.kind).gamma_multiply(0.25));
    p.text(icon_rect.center(), Align2::CENTER_CENTER, s.kind.icon(), FontId::proportional(18.0), kind_color(s.kind));
    p.text(rect.left_top() + vec2(56.0, 12.0), Align2::LEFT_TOP, s.display_name(), FontId::proportional(15.0), ui.visuals().text_color());
    p.text(
        rect.left_bottom() + vec2(56.0, -12.0),
        Align2::LEFT_BOTTOM,
        format!("{} · {}", s.kind.label(), s.subtitle()),
        FontId::proportional(11.5),
        theme::muted(dark),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn big_action(ui: &mut Ui, icon: &str, title: &str, sub: &str, primary: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(260.0, 78.0), Sense::click());
    let base = if primary { ACCENT } else { ui.visuals().widgets.inactive.weak_bg_fill };
    let fill = if resp.hovered() { base.gamma_multiply(if primary { 0.85 } else { 1.3 }) } else { base };
    let p = ui.painter();
    p.rect_filled(rect, 10.0, fill);
    let tc = if primary { Color32::WHITE } else { ui.visuals().text_color() };
    p.text(rect.left_center() + vec2(26.0, 0.0), Align2::CENTER_CENTER, icon, FontId::proportional(24.0), tc);
    p.text(rect.left_top() + vec2(52.0, 20.0), Align2::LEFT_TOP, title, FontId::proportional(16.0), tc);
    p.text(rect.left_top() + vec2(52.0, 44.0), Align2::LEFT_TOP, sub, FontId::proportional(12.0), tc.gamma_multiply(0.8));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn file_row(ui: &mut Ui, icon: &str, name: &str, size: &str, selected: bool, dark: bool) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 22.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 4.0, ACCENT_SOFT);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let p = ui.painter();
    let icol = if icon == "🗀" { ORANGE } else { theme::muted(dark) };
    p.text(rect.left_center() + vec2(4.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(13.0), icol);
    let max_chars = ((w - 100.0) / 7.0).max(8.0) as usize;
    let shown: String = if name.chars().count() > max_chars {
        name.chars().take(max_chars - 1).collect::<String>() + "…"
    } else {
        name.to_string()
    };
    p.text(rect.left_center() + vec2(24.0, 0.0), Align2::LEFT_CENTER, shown, FontId::proportional(13.0), ui.visuals().text_color());
    p.text(rect.right_center() - vec2(4.0, 0.0), Align2::RIGHT_CENTER, size, FontId::proportional(11.0), theme::muted(dark));
    resp
}
