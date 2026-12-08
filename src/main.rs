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

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version") {
        println!("RustTerm {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let launch = app::Launch::parse(&args);
    let capturing = launch.capturing();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("RustTerm")
        .with_inner_size(launch.size.unwrap_or([1360.0, 840.0]))
        .with_min_inner_size([480.0, 400.0])
        .with_icon(app::window_icon());
    if capturing {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };

    #[cfg(target_os = "macos")]
    if capturing {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native("RustTerm", options, Box::new(move |cc| Box::new(app::App::new(cc, launch))))
}
