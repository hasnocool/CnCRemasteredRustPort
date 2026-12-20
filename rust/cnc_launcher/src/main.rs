//! egui launcher binary. Thin shell over the `cnc_launcher` state
//! machine; rendering lives in `app.rs`.
//!
//! Usage: `cnc_launcher [--screen NAME]`
//! `--screen` (or env `CNC_LAUNCHER_SCREEN`) parks the launcher on a
//! named screen for screenshots: `game-select`, `title-ra`,
//! `menu-ra`, `difficulty-ra`, `side-ra`, `expansion-ra`, `load-ra`,
//! `multiplayer-ra`, `intro-ra`, and the same with `-td`.

mod app;

use app::LauncherApp;
use cnc_launcher::Launcher;

fn main() -> eframe::Result<()> {
    let mut screen_name: Option<String> = std::env::var("CNC_LAUNCHER_SCREEN").ok();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screen" => {
                screen_name = args.next();
            }
            "--help" | "-h" => {
                println!("cnc_launcher [--screen NAME]");
                println!("Screens: game-select, title-ra/td, menu-ra/td, difficulty-ra/td,");
                println!("side-ra/td, expansion-ra/td, load-ra/td, multiplayer-ra/td, intro-ra/td");
                return Ok(());
            }
            other => {
                eprintln!("unknown argument: {other} (try --help)");
                std::process::exit(2);
            }
        }
    }

    let launcher = match &screen_name {
        Some(name) => Launcher::for_screen(name).unwrap_or_else(|| {
            eprintln!("unknown screen {name:?}; starting at game select");
            Launcher::new()
        }),
        None => Launcher::new(),
    };
    let title = launcher
        .current_game()
        .map(|g| g.window_title().to_string())
        .unwrap_or_else(|| "C&C Launcher".to_string());

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([640.0, 480.0])
            .with_title(title),
        ..Default::default()
    };
    eframe::run_native(
        "cnc_launcher",
        options,
        Box::new(move |_cc| Ok(Box::new(LauncherApp::new(launcher)))),
    )
}
