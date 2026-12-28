#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod audio;
mod craft;
mod net;
mod render;
mod save;
mod sim;
mod track;
mod ui;
mod world;

use eframe::egui;

fn main() -> eframe::Result {
    let mut shot = None;
    let mut show = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => shot = args.next().map(std::path::PathBuf::from),
            // Nur für die Bildprüfung: direkt zu einer Ansicht springen
            "--ansicht" => show = args.next(),
            _ => {}
        }
    }
    let quiet = shot.is_some();
    let mut vp = egui::ViewportBuilder::default()
        .with_title("Jetblade")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([900.0, 560.0]);
    if quiet {
        vp = vp.with_active(false);
        if cfg!(target_os = "windows") {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let mut opt = eframe::NativeOptions { viewport: vp, renderer: eframe::Renderer::Glow, ..Default::default() };
    #[cfg(target_os = "macos")]
    if quiet {
        opt.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    opt.centered = true;
    eframe::run_native("Jetblade", opt, Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot, show)))))
}
