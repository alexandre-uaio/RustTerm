#![windows_subsystem = "windows"]

mod app;
mod config;
mod fonts;
mod i18n;
mod sftp;
mod terminal;
mod theme;
mod tools;
mod widgets;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot: Option<PathBuf> = None;
    let open_local = args.iter().any(|a| a == "--local");
    let mut open_sessions: Vec<String> = vec![];
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot = Some(PathBuf::from(&args[i + 1]));
            i += 1;
        } else if args[i] == "--session" && i + 1 < args.len() {
            open_sessions.push(args[i + 1].clone());
            i += 1;
        } else if args[i] == "--version" {
            println!("RustTerm {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        i += 1;
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("RustTerm")
        .with_inner_size([1360.0, 840.0])
        .with_min_inner_size([820.0, 520.0])
        .with_icon(app::window_icon());
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };

    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native("RustTerm", options, Box::new(move |cc| Box::new(app::App::new(cc, screenshot, open_local, open_sessions))))
}
