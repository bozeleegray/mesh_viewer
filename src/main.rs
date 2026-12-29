//! STL / 3MF viewer with transparency support and a model library browser.
//!
//! Usage:  mesh_viewer [folder | file.stl | file.3mf]
//! A folder opens as the library; a file is loaded directly. With no argument
//! the most recently used library folder is reopened.

// Windows: no terminal window next to the program.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod anim;
mod app;
mod catalog;
mod catalog_ui;
mod engine;
mod figtags;
mod figure_view;
mod figures;
mod import;
mod library;
mod loader;
mod map_view;
mod model;
mod previews;
mod stl;
mod theme;
mod threemf;
mod thumbs;
mod ui;
mod view;

use app::App;
use std::path::PathBuf;
use three_d::*;

/// A maximized window as `three_d::Window::new` makes it, plus the program icon.
fn open_window() -> anyhow::Result<Window> {
    use winit::{dpi::LogicalSize, event_loop::EventLoop, window::WindowBuilder};
    let events = EventLoop::new();
    let icon = window_icon();
    let builder = WindowBuilder::new()
        .with_title("Mesh Viewer")
        .with_min_inner_size(LogicalSize::new(800, 500))
        .with_maximized(true)
        .with_window_icon(icon.clone());
    #[cfg(windows)]
    let builder = winit::platform::windows::WindowBuilderExtWindows::with_taskbar_icon(builder, icon);
    let window = builder.build(&events)?;
    window.focus_window();
    Ok(Window::from_winit_window(window, events, SurfaceSettings::default(), true)?)
}

/// Title bar and taskbar icon (Windows, X11). macOS takes it from the app bundle, tools/make_macos_app.sh.
fn window_icon() -> Option<winit::window::Icon> {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png")).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    winit::window::Icon::from_rgba(img.into_raw(), w, h).ok()
}

#[cfg(test)]
#[test]
fn window_icon_loads() {
    assert!(window_icon().is_some());
}

fn main() {
    // The export runs this program for figures modeled in Rust, and so do the D&D Python programs (engine.rs).
    if std::env::args_os().nth(1).is_some_and(|a| a == "--dnd-model") {
        // The main thread of Windows has too small a stack for some models.
        let run = || dnd_models::run(std::env::args().skip(2));
        let done = std::thread::Builder::new().stack_size(figures::STACK).spawn(run).ok().and_then(|t| t.join().ok());
        std::process::exit(done.unwrap_or(1));
    }
    let arg = std::env::args_os().nth(1).map(PathBuf::from);

    let window = open_window().unwrap_or_else(|e| {
        let text = format!("Could not open the window: {e}\n\nMesh Viewer needs a graphics driver with OpenGL 3.3.");
        eprintln!("{text}");
        // Without a terminal, this message is the only sign of what went wrong.
        #[cfg(any(windows, target_os = "macos"))]
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Mesh Viewer").set_description(text).show();
        std::process::exit(1)
    });
    let context = window.gl();
    let mut gui = GUI::new(&context);
    let mut app = App::new(context.clone(), window.viewport());
    theme::install(gui.context(), &app.config.theme);

    match &arg {
        Some(p) if p.is_dir() => app.open_library(p),
        Some(p) => {
            if let Some(parent) = p.parent().filter(|d| d.is_dir()) {
                // Show the file's folder too, so its neighbours are one click away.
                if app.library.is_none() && !parent.as_os_str().is_empty() {
                    app.open_library(parent);
                }
            }
            match p.canonicalize() {
                Ok(c) => {
                    app.select_single(&c);
                    app.scroll_to_cursor = true;
                    app.loader.request(&c);
                }
                Err(e) => app.error(format!("{}: {e}", p.display())),
            }
        }
        None => {
            if let Some(last) = app.config.recent_libraries.first().cloned() {
                if last.is_dir() {
                    app.open_library(&last);
                }
            }
        }
    }

    let mut ambient = AmbientLight::new(&context, 0.35, Srgba::WHITE);
    let mut headlight = DirectionalLight::new(&context, 2.2, Srgba::WHITE, &vec3(-1.0, 1.0, -1.0));
    let mut quiet_frames = 0u32;

    window.render_loop(move |mut frame_input| {
        app.dpr = frame_input.device_pixel_ratio;
        app.window_h = frame_input.viewport.height;

        if let Some((path, result)) = app.loader.poll() {
            app.on_loaded(path, result);
        }
        let status_showing = app.tick_status();
        let catalog_busy = app.tick_catalog() | app.tick_import();

        // Esc that only ends typing or closes a list must not also leave the catalog.
        let egui_takes_esc = gui.context().wants_keyboard_input() || gui.context().memory(|m| m.any_popup_open());
        gui.update(
            &mut frame_input.events,
            frame_input.accumulated_time,
            frame_input.viewport,
            frame_input.device_pixel_ratio,
            |ctx| ui::draw(ctx, &mut app),
        );
        let egui_wants_keyboard = gui.context().wants_keyboard_input();

        app.handle_input(&frame_input.events, egui_wants_keyboard, egui_takes_esc);
        app.process_actions();
        app.sync_gpu();

        let viewport = app.viewport3d;
        app.orbit.apply(&mut app.camera, viewport);
        headlight.direction = app.camera.view_direction();
        headlight.intensity = app.settings.light;
        ambient.intensity = app.settings.ambient;

        let [r, g, b] = app.settings.background;
        let screen = frame_input.screen();
        screen.clear(ClearState::color_and_depth(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0, 1.0));
        view::render_scene(
            &context,
            &screen,
            &app.camera,
            app.model.as_ref(),
            app.overlays.as_ref(),
            &app.settings,
            &[&ambient as &dyn Light, &headlight as &dyn Light],
        );
        screen.write(|| gui.render()).unwrap();

        // Redraw only on input, but keep going for a few frames after it (egui
        // settles layout over a couple of frames), while a model loads, and
        // while a status message is waiting to expire.
        if frame_input.events.is_empty() {
            quiet_frames = quiet_frames.saturating_add(1);
        } else {
            quiet_frames = 0;
        }
        let busy = app.loader.pending.is_some() || status_showing || app.thumbs.busy() || catalog_busy || app.splash.active();
        FrameOutput {
            wait_next_event: quiet_frames > 10 && !busy,
            ..Default::default()
        }
    });
}
