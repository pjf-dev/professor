#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use eframe::UserEvent;
use winit::event_loop::{ControlFlow, EventLoop};

#[cfg(any(target_family = "windows", target_os = "linux", target_os = "macos"))]
fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let window_size = egui::Vec2::new(640.0, 400.0);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_min_inner_size(window_size)
            .with_inner_size(window_size)
            .with_max_inner_size(window_size)
            .with_maximize_button(false)
            .with_window_type(egui::X11WindowType::Normal)
            .with_icon(
                // NOTE: Adding an icon is optional
                eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon-256.png")[..])
                    .expect("Failed to load icon"),
            ),
        persist_window: false,
        ..Default::default()
    };

    let mut app = eframe::create_native(
        "PTCG Professor",
        native_options,
        Box::new(|cc| Ok(Box::new(professor_client_gui::TemplateApp::new(cc)))),
        &event_loop,
    );

    event_loop.run_app(&mut app)?;

    Ok(())
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn main() -> eframe::Result {
    // TODO: Support mobile
    compile_error!("wasm32 unsupported at this time")
}

#[cfg(target_arch = "wasm32")]
fn main() {
    // TODO: Support wasm
    compile_error!("wasm32 unsupported at this time")
}
