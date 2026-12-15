//! Colours for the window and for the terminal.

use egui::{Color32, Rounding, Stroke, Visuals};
use serde::{Deserialize, Serialize};

pub const ACCENT: Color32 = Color32::from_rgb(0x3d, 0x8b, 0xfd);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x24, 0x3b, 0x5e);
pub const GREEN: Color32 = Color32::from_rgb(0x3f, 0xb9, 0x50);
pub const ORANGE: Color32 = Color32::from_rgb(0xf0, 0x88, 0x3e);
pub const RED: Color32 = Color32::from_rgb(0xe5, 0x53, 0x4b);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchemeName {
    Midnight,
    Solarized,
    Ocean,
    Paper,
    Classic,
}

impl SchemeName {
    pub const ALL: [SchemeName; 5] = [SchemeName::Midnight, SchemeName::Classic, SchemeName::Solarized, SchemeName::Ocean, SchemeName::Paper];
    pub fn label(&self) -> &'static str {
        match self {
            SchemeName::Midnight => "Midnight",
            SchemeName::Solarized => "Solarized",
            SchemeName::Ocean => "Ocean",
            SchemeName::Paper => "Paper (light)",
            SchemeName::Classic => "Classic (vivid)",
        }
    }
}

pub struct Scheme {
    pub bg: Color32,
    pub fg: Color32,
    pub cursor: Color32,
    pub selection: Color32,
    pub palette: [Color32; 16],
}

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Scheme {
    pub fn get(name: SchemeName) -> Scheme {
        let p = |a: [u32; 16]| {
            let mut out = [Color32::BLACK; 16];
            for (i, v) in a.iter().enumerate() {
                out[i] = hex(*v);
            }
            out
        };
        match name {
            SchemeName::Midnight => Scheme {
                bg: hex(0x0f1218),
                fg: hex(0xd6dbe4),
                cursor: hex(0x7aa7ff),
                selection: hex(0x2b4a7a),
                palette: p([
                    0x1b1f27, 0xe06c75, 0x98c379, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2, 0xc8ccd4, 0x5c6370,
                    0xff7b86, 0xb5e890, 0xffd68a, 0x82c4ff, 0xdc9cf0, 0x7fd8e2, 0xffffff,
                ]),
            },
            SchemeName::Solarized => Scheme {
                bg: hex(0x002b36),
                fg: hex(0x93a1a1),
                cursor: hex(0x93a1a1),
                selection: hex(0x0d4a5a),
                palette: p([
                    0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198, 0xeee8d5, 0x586e75,
                    0xcb4b16, 0x9fb300, 0xd4a20a, 0x5aa9e6, 0x6c71c4, 0x4cc2b8, 0xfdf6e3,
                ]),
            },
            SchemeName::Ocean => Scheme {
                bg: hex(0x0b1d2e),
                fg: hex(0xcfe3f2),
                cursor: hex(0x4fd1c5),
                selection: hex(0x1f4b6e),
                palette: p([
                    0x12283c, 0xf07178, 0xa3d977, 0xf7c66b, 0x5ab0f6, 0xb98cf0, 0x4fd1c5, 0xcfe3f2, 0x4b6479,
                    0xff8f96, 0xc0ee98, 0xffd98e, 0x84c8ff, 0xd0aeff, 0x7ee8de, 0xffffff,
                ]),
            },
            // Strong, saturated colours on near-black, like classic terminals.
            SchemeName::Classic => Scheme {
                bg: hex(0x1c1c1c),
                fg: hex(0xe2e2e2),
                cursor: hex(0xd0d0d0),
                selection: hex(0x3a5a8a),
                palette: p([
                    0x000000, 0xdd3c3c, 0x14a85c, 0xd6c62a, 0x3a78e8, 0xc044c0, 0x1fb6c6, 0xd0d0d0, 0x707070,
                    0xff5c5c, 0x3fe08a, 0xf2ec5c, 0x6fa2ff, 0xff74ff, 0x45e3e3, 0xffffff,
                ]),
            },
            SchemeName::Paper => Scheme {
                bg: hex(0xfbfbf8),
                fg: hex(0x2a2f36),
                cursor: hex(0x2563eb),
                selection: hex(0xbcd4fb),
                palette: p([
                    0x2a2f36, 0xc0352b, 0x2f8a2f, 0x9a6b00, 0x1f5fbf, 0x8d3fb0, 0x0f7f86, 0xb8bcc4, 0x6b7280,
                    0xe0453a, 0x3aa53a, 0xb88200, 0x2f78e0, 0xa955cf, 0x14989f, 0x1a1d22,
                ]),
            },
        }
    }

    /// Colour of a terminal cell.
    pub fn color(&self, c: vt100::Color, foreground: bool, bold: bool) -> Color32 {
        match c {
            vt100::Color::Default => {
                if foreground {
                    if bold {
                        brighten(self.fg)
                    } else {
                        self.fg
                    }
                } else {
                    self.bg
                }
            }
            vt100::Color::Idx(i) => {
                let i = if foreground && bold && i < 8 { i + 8 } else { i };
                idx_color(i, &self.palette)
            }
            vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        }
    }
}

fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// How far apart two colours are in brightness (1 = identical, 21 = black on white).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Text colour to use on a coloured background: the requested one if it is
/// easy to read there, otherwise near-black or white, whichever stands out more.
pub fn readable_on(fg: Color32, bg: Color32) -> Color32 {
    if contrast(fg, bg) >= 3.0 {
        return fg;
    }
    let dark = Color32::from_rgb(0x10, 0x12, 0x16);
    let light = Color32::from_rgb(0xff, 0xff, 0xff);
    if contrast(dark, bg) >= contrast(light, bg) {
        dark
    } else {
        light
    }
}

fn brighten(c: Color32) -> Color32 {
    let f = |v: u8| (v as u16 + (255 - v as u16) / 3) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn idx_color(i: u8, pal: &[Color32; 16]) -> Color32 {
    match i {
        0..=15 => pal[i as usize],
        16..=231 => {
            let i = i - 16;
            let f = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            Color32::from_rgb(f(i / 36), f((i / 6) % 6), f(i % 6))
        }
        _ => {
            let v = 8 + (i - 232) * 10;
            Color32::from_rgb(v, v, v)
        }
    }
}

/// Window look: a calm dark (or light) theme with a blue accent.
pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    if dark {
        v.panel_fill = hex(0x1a1e25);
        v.window_fill = hex(0x1f242c);
        v.extreme_bg_color = hex(0x12151b);
        v.faint_bg_color = hex(0x20252d);
        v.widgets.noninteractive.bg_fill = hex(0x1a1e25);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, hex(0x2a303a));
        v.widgets.inactive.bg_fill = hex(0x272d37);
        v.widgets.inactive.weak_bg_fill = hex(0x232831);
        v.widgets.hovered.bg_fill = hex(0x323a47);
        v.widgets.hovered.weak_bg_fill = hex(0x2d3440);
        v.widgets.active.bg_fill = ACCENT_SOFT;
    } else {
        v.panel_fill = hex(0xf3f4f7);
        v.window_fill = hex(0xffffff);
        v.extreme_bg_color = hex(0xffffff);
        v.faint_bg_color = hex(0xeceef2);
    }
    v.selection.bg_fill = if dark { ACCENT_SOFT } else { hex(0xcfe0ff) };
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_rounding = Rounding::same(8.0);
    v.menu_rounding = Rounding::same(6.0);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = Rounding::same(5.0);
    }
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    ctx.set_style(style);
}

/// Muted text colour for the current theme.
pub fn muted(dark: bool) -> Color32 {
    if dark {
        hex(0x8b94a3)
    } else {
        hex(0x6b7280)
    }
}

/// Background of the toolbar strip.
pub fn toolbar_bg(dark: bool) -> Color32 {
    if dark {
        hex(0x151920)
    } else {
        hex(0xe6e9ef)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_text_on_coloured_backgrounds() {
        // `ls` shows "other-writable" folders as blue text on a green background.
        for name in SchemeName::ALL {
            let sc = Scheme::get(name);
            for (f, b) in [(4u8, 2u8), (12, 2), (4, 10), (7, 3), (0, 0), (2, 2)] {
                let fg = sc.color(vt100::Color::Idx(f), true, false);
                let bg = sc.color(vt100::Color::Idx(b), false, false);
                let out = readable_on(fg, bg);
                assert!(contrast(out, bg) >= 3.0, "{:?}: colour {} on {} has contrast {}", name, f, b, contrast(out, bg));
            }
        }
        // Readable pairs are left alone.
        let white = Color32::WHITE;
        let navy = Color32::from_rgb(0, 0, 0x80);
        assert_eq!(readable_on(white, navy), white);
    }
}
