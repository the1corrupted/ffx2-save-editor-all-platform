//! Opening the app's window, and saying what went wrong if that fails.

use crate::palette;
use crate::widgets::{BIG, BOLD, NORMAL, SMALL};
use crate::App;
use eframe::egui::{self, TextStyle};
use std::path::PathBuf;

/// The smallest size of the main window.
pub const SMALLEST: [f32; 2] = [900.0, 600.0];

pub fn run() {
    std::panic::set_hook(Box::new(|info| log_error(&format!("The editor crashed: {info}"))));

    let arg = std::env::args().nth(1);
    let renderer = pick_renderer();
    let windows = window_system();
    #[allow(unused_mut)]
    let mut opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 800.0])
            .with_min_inner_size(SMALLEST)
            .with_title("FFX-2 Save Editor"),
        renderer,
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    if windows == WindowSystem::WaylandSkipped {
        opts.event_loop_builder = Some(Box::new(|builder| {
            winit::platform::x11::EventLoopBuilderExtX11::with_x11(builder);
        }));
    }
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eframe::run_native(
            "FFX-2 Save Editor",
            opts,
            Box::new(move |cc| {
                STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(Box::new(App::new(cc, arg.clone())))
            }),
        )
    }));
    let e = match run {
        Ok(Ok(())) => return,
        Ok(Err(e)) => e.to_string(),
        Err(p) => {
            let what = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            if STARTED.load(std::sync::atomic::Ordering::SeqCst) {
                show_error(&format!("The editor crashed: {what}"));
                std::process::exit(1);
            }
            format!("crashed during start-up: {what}")
        }
    };
    // A window system can only be set up once per process, so try the other choices in a fresh copy.
    if windows == WindowSystem::Wayland && is_set("DISPLAY") {
        log_error(&format!("Could not open the window through Wayland, trying X11: {e}"));
        relaunch(&[("WAYLAND_DISPLAY", ""), ("WAYLAND_SOCKET", "")]);
    }
    let first = format!("Could not open the window with the {} renderer: {e}", renderer_name(renderer));
    log_error(&first);
    if std::env::var_os(FALLBACK_VAR).is_none() {
        let other = if renderer == eframe::Renderer::Wgpu { "glow" } else { "wgpu" };
        relaunch(&[(RENDERER_VAR, other), (FALLBACK_VAR, "1")]);
    }
    show_error(&format!("{first}\n\nYour graphics driver may not support Direct3D 12, Vulkan or OpenGL 2. Updating the graphics driver usually fixes this."));
    std::process::exit(1);
}

/// Run a fresh copy of the app with these environment variables, and exit when it does. Returns only if it can't start.
fn relaunch(vars: &[(&str, &str)]) {
    let copy = std::env::current_exe().and_then(|exe| {
        std::process::Command::new(exe).args(std::env::args_os().skip(1)).envs(vars.iter().copied()).status()
    });
    match copy {
        Ok(st) if st.success() => std::process::exit(0),
        Ok(_) => std::process::exit(1), // the copy already reported its own failure
        Err(e) => log_error(&format!("Could not relaunch with {vars:?}: {e}")),
    }
}

pub fn style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let bold = egui::FontData::from_static(include_bytes!("../fonts/Ubuntu-Bold.ttf"));
    fonts.font_data.insert(BOLD.into(), std::sync::Arc::new(bold));
    // The others stay behind it, for the signs that it doesn't have.
    let others = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let family = std::iter::once(BOLD.to_owned()).chain(others).collect();
    fonts.families.insert(egui::FontFamily::Name(BOLD.into()), family);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = palette::BASE;
    v.window_fill = palette::MANTLE;
    v.window_stroke.color = palette::SURFACE1;
    v.faint_bg_color = palette::MANTLE;
    v.extreme_bg_color = palette::CRUST;
    v.selection.bg_fill = palette::picked();
    v.selection.stroke.color = palette::TEXT;
    v.hyperlink_color = palette::BLUE;
    v.warn_fg_color = palette::YELLOW;
    v.error_fg_color = palette::RED;
    for (w, fill, line, text) in [
        (&mut v.widgets.noninteractive, palette::BASE, palette::SURFACE1, palette::SUBTEXT1),
        (&mut v.widgets.inactive, palette::SURFACE0, palette::SURFACE1, palette::TEXT),
        (&mut v.widgets.hovered, palette::SURFACE1, palette::OVERLAY0, palette::TEXT),
        (&mut v.widgets.active, palette::SURFACE2, palette::OVERLAY0, palette::TEXT),
        (&mut v.widgets.open, palette::SURFACE1, palette::OVERLAY0, palette::TEXT),
    ] {
        (w.bg_fill, w.weak_bg_fill, w.bg_stroke.color, w.fg_stroke.color) = (fill, fill, line, text);
    }
    v.widgets.noninteractive.corner_radius = 6.0.into();
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    v.window_corner_radius = 10.0.into();
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        for (style, font) in &mut s.text_styles {
            font.size = match style {
                TextStyle::Small => SMALL,
                TextStyle::Heading => BIG,
                _ => NORMAL,
            };
        }
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 24.0;
    });
}

/// Environment variable naming the renderer: `wgpu` (Direct3D 12 / Vulkan / Metal) or `glow` (OpenGL).
const RENDERER_VAR: &str = "FFX2SE_RENDERER";
/// Set on the relaunched copy so a second failure is reported instead of retried forever.
const FALLBACK_VAR: &str = "FFX2SE_RENDERER_FALLBACK";

#[derive(Clone, Copy, PartialEq, Debug)]
enum WindowSystem {
    Wayland,
    /// X11, because `WAYLAND_DISPLAY` is set but empty. That is how the user asks for it, or this app after Wayland failed.
    WaylandSkipped,
    /// What there is: Windows, macOS or X11.
    Other,
}

fn is_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

fn window_system() -> WindowSystem {
    if !cfg!(target_os = "linux") {
        return WindowSystem::Other;
    }
    choose(is_set("WAYLAND_DISPLAY") || is_set("WAYLAND_SOCKET"), std::env::var_os("WAYLAND_DISPLAY").is_some())
}

fn choose(wayland: bool, named: bool) -> WindowSystem {
    match (wayland, named) {
        (true, _) => WindowSystem::Wayland,
        (false, true) => WindowSystem::WaylandSkipped,
        (false, false) => WindowSystem::Other,
    }
}

/// Whether a file can be dropped on the window to open it. winit 0.30 doesn't report that on Wayland.
pub fn takes_drops() -> bool {
    window_system() != WindowSystem::Wayland
}

/// Set once the window is up, so a later crash is reported rather than retried with another renderer.
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn renderer_name(r: eframe::Renderer) -> &'static str {
    match r {
        eframe::Renderer::Glow => "glow",
        eframe::Renderer::Wgpu => "wgpu",
    }
}

/// Windows defaults to wgpu (Direct3D 12): OpenGL drivers are often missing there (virtual machines,
/// Remote Desktop, the basic display driver). Elsewhere OpenGL is the well-tested default.
pub fn pick_renderer() -> eframe::Renderer {
    match std::env::var(RENDERER_VAR).as_deref() {
        Ok("glow") => eframe::Renderer::Glow,
        Ok("wgpu") => eframe::Renderer::Wgpu,
        _ if cfg!(windows) => eframe::Renderer::Wgpu,
        _ => eframe::Renderer::Glow,
    }
}

/// Startup problems go here, because release builds on Windows have no console to print to.
fn error_log_path() -> PathBuf {
    std::env::temp_dir().join("ffx2se-gui-error.log")
}

fn log_error(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(error_log_path()) {
        let _ = writeln!(
            f,
            "[{}] {msg}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
        );
    }
    eprintln!("{msg}");
}

fn show_error(msg: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("FFX-2 Save Editor could not start")
        .set_description(format!("{msg}\n\nThis was also written to {}", error_log_path().display()))
        .show();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_comes_first_and_an_empty_display_skips_it() {
        assert_eq!(choose(true, true), WindowSystem::Wayland);
        assert_eq!(choose(true, false), WindowSystem::Wayland);
        assert_eq!(choose(false, true), WindowSystem::WaylandSkipped);
        assert_eq!(choose(false, false), WindowSystem::Other);
    }
}
