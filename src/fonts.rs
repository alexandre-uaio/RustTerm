//! Adds fonts already installed on the computer as fallbacks, so symbols,
//! box drawing and prompt icons (Powerline / Nerd Font glyphs) show up.

use egui::{FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![];
    if cfg!(windows) {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        dirs.push(PathBuf::from(windir).join("Fonts"));
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join(r"Microsoft\Windows\Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        dirs.push("/Library/Fonts".into());
        dirs.push("/System/Library/Fonts".into());
        if let Some(h) = dirs::home_dir() {
            dirs.push(h.join("Library/Fonts"));
        }
    } else {
        dirs.push("/usr/share/fonts".into());
        if let Some(h) = dirs::home_dir() {
            dirs.push(h.join(".local/share/fonts"));
        }
    }
    dirs
}

fn list_fonts() -> Vec<PathBuf> {
    let mut out = vec![];
    for d in font_dirs() {
        let mut stack = vec![d];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    if out.len() < 5000 {
                        stack.push(p);
                    }
                } else if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
                    if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

fn add(defs: &mut FontDefinitions, name: &str, path: &PathBuf, families: &[FontFamily]) -> bool {
    let Ok(bytes) = std::fs::read(path) else { return false };
    defs.font_data.insert(name.to_string(), FontData::from_owned(bytes));
    for fam in families {
        defs.families.entry(fam.clone()).or_default().push(name.to_string());
    }
    true
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let fonts = list_fonts();
    let file_name = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();

    // 1. A Nerd Font (prompt icons) for the terminal, regular weight preferred.
    let nerd = fonts
        .iter()
        .filter(|p| {
            let n = file_name(p);
            (n.contains("nerd") || n.contains("nf-") || n.contains("nfm") || n.contains("caskaydia") || n.contains("cascadiacodepl") || n.contains("cascadiamonopl"))
                && !n.contains("italic")
                && !n.contains("bold")
                && !n.contains("light")
        })
        .min_by_key(|p| {
            let n = file_name(p);
            (if n.contains("regular") { 0 } else { 1 }, if n.contains("mono") { 0 } else { 1 }, n.len())
        })
        .cloned();
    if let Some(p) = nerd {
        add(&mut defs, "nerd", &p, &[FontFamily::Monospace]);
    }

    // 2. General symbol fonts for both the window and the terminal.
    let wanted = ["seguisym.ttf", "segoeuisymbol.ttf", "consola.ttf", "dejavusansmono.ttf", "notosanssymbols2-regular.ttf", "applesymbols.ttf"];
    for w in wanted {
        if let Some(p) = fonts.iter().find(|p| file_name(p) == w) {
            let fams: &[FontFamily] = if w.contains("consola") || w.contains("mono") {
                &[FontFamily::Monospace]
            } else {
                &[FontFamily::Monospace, FontFamily::Proportional]
            };
            add(&mut defs, w, p, fams);
        }
    }
    ctx.set_fonts(defs);
}
