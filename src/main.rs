#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod app;
mod data;
mod flow;
mod model;
mod sample;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot: Option<PathBuf> = None;
    let mut page = app::Page::Start;
    let mut size = [1380.0f32, 880.0];
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                screenshot = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--size" if i + 1 < args.len() => {
                if let Some((w, h)) = args[i + 1].split_once('x') {
                    size = [w.parse().unwrap_or(1380.0), h.parse().unwrap_or(880.0)];
                }
                i += 1;
            }
            "--page" if i + 1 < args.len() => {
                page = app::Page::from_arg(&args[i + 1]);
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Recruiter Pro")
        .with_icon(app_icon())
        .with_inner_size(size)
        .with_min_inner_size([1000.0, 640.0]);
    let mut options = eframe::NativeOptions::default();
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|builder| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
        options.run_and_return = false;
    }
    options.viewport = viewport;

    eframe::run_native(
        "Recruiter Pro",
        options,
        Box::new(move |cc| Ok(Box::new(app::RecruiterApp::new(cc, screenshot, page)))),
    )
}

fn app_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png")).expect("Icon").to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData { rgba: img.into_raw(), width, height }
}
