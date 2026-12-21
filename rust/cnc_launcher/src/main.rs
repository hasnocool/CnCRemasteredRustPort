//! egui launcher binary. Thin shell over the `cnc_launcher` state
//! machine; rendering lives in `app.rs`.
//!
//! Usage: `cnc_launcher [--screen NAME] [--map PATH] [--game-dir DIR]`
//! `--screen` (or env `CNC_LAUNCHER_SCREEN`) parks the launcher on a
//! named screen for screenshots: `game-select`, `title-ra`,
//! `menu-ra`, `difficulty-ra`, `side-ra`, `expansion-ra`, `load-ra`,
//! `multiplayer-ra`, `intro-ra`, the same with `-td`, and `map`
//! (the app-side map screen lands with the app.rs lane).
//! `--map` names a scenario file (`.INI`/`.MAP`); `--game-dir` names
//! the game install dir (default `$CNC_GAME_DIR`, else the Steam
//! install).

mod app;

use app::{LauncherApp, MapConfig};
use cnc_launcher::{Game, Launcher};
use std::path::PathBuf;

/// Steam C&C Remastered install, used as the default game dir when
/// neither `--game-dir` nor `CNC_GAME_DIR` is given.
const DEFAULT_GAME_DIR: &str =
    "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered";

/// Parsed CLI values for the map screen.
#[derive(Debug, Clone)]
struct MapScreenConfig {
    /// Scenario file from `--map` (validated to exist, `.INI`/`.MAP`).
    map: Option<PathBuf>,
    /// Game install dir from `--game-dir` (default `$CNC_GAME_DIR` or
    /// [`DEFAULT_GAME_DIR`]).
    game_dir: PathBuf,
}

fn die(msg: &str) -> ! {
    eprintln!("cnc_launcher: error: {msg}");
    std::process::exit(2);
}

fn require_value(flag: &str, value: Option<String>) -> String {
    value.unwrap_or_else(|| die(&format!("missing value for {flag}")))
}

/// `--map` target must exist and carry a `.INI`/`.MAP` extension
/// (case-insensitive).
fn validate_map_path(raw: &str) -> PathBuf {
    let path = std::path::Path::new(raw);
    if !path.is_file() {
        die(&format!("--map {raw} does not exist (or is not a file)"));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_uppercase());
    if !matches!(ext.as_deref(), Some("INI") | Some("MAP")) {
        die(&format!("--map {raw} has unsupported extension (need .INI or .MAP)"));
    }
    path.to_path_buf()
}

fn main() -> eframe::Result<()> {
    let mut screen_name: Option<String> = std::env::var("CNC_LAUNCHER_SCREEN").ok();
    let mut map_arg: Option<String> = None;
    let mut game_dir_arg: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screen" => {
                screen_name = Some(require_value("--screen", args.next()));
            }
            "--map" => {
                map_arg = Some(require_value("--map", args.next()));
            }
            "--game-dir" => {
                game_dir_arg = Some(require_value("--game-dir", args.next()));
            }
            "--help" | "-h" => {
                println!("Usage: cnc_launcher [--screen NAME] [--map PATH] [--game-dir DIR]");
                println!();
                println!("  --screen NAME   park on a named screen (default: $CNC_LAUNCHER_SCREEN or game-select)");
                println!("  --map PATH      scenario file (.INI/.MAP) for the map screen");
                println!("  --game-dir DIR  game install dir (default: $CNC_GAME_DIR or the Steam install)");
                println!("  -h, --help      show this help");
                println!();
                println!("Screens: game-select, title-ra/td, menu-ra/td, difficulty-ra/td,");
                println!("          side-ra/td, expansion-ra/td, load-ra/td, multiplayer-ra/td,");
                println!("          intro-ra/td, map");
                return Ok(());
            }
            other => {
                eprintln!("unknown argument: {other} (try --help)");
                std::process::exit(2);
            }
        }
    }

    let map = map_arg.as_deref().map(validate_map_path);
    let game_dir = match game_dir_arg {
        Some(explicit) => {
            if !std::path::Path::new(&explicit).is_dir() {
                die(&format!("--game-dir {explicit} is not a directory"));
            }
            PathBuf::from(explicit)
        }
        None => std::env::var("CNC_GAME_DIR")
            .unwrap_or_else(|_| DEFAULT_GAME_DIR.to_string())
            .into(),
    };
    let map_config = MapScreenConfig { map, game_dir };

    let launcher = match &screen_name {
        Some(name) if name == "map" => {
            // "map" screen implementation lands with the app.rs lane.
            Launcher::new()
        }
        Some(name) => Launcher::for_screen(name).unwrap_or_else(|| {
            eprintln!("unknown screen {name:?}; starting at game select");
            Launcher::new()
        }),
        None => Launcher::new(),
    };
    let title = match &map_config.map {
        Some(map) => match cnc_map::load(map) {
            Ok(map_file) => {
                let game = if map_file.bin_cells.is_some() {
                    Game::TiberianDawn
                } else if map_file.map_pack.is_some() {
                    Game::RedAlert
                } else {
                    Game::TiberianDawn
                };
                game.window_title().to_string()
            }
            Err(_) => launcher
                .current_game()
                .map(|g| g.window_title().to_string())
                .unwrap_or_else(|| "C&C Launcher".to_string()),
        },
        None => launcher
            .current_game()
            .map(|g| g.window_title().to_string())
            .unwrap_or_else(|| "C&C Launcher".to_string()),
    };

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
        Box::new(move |_cc| {
            let app = if let Some(map) = map_config.map {
                match LauncherApp::with_map_config(
                    launcher,
                    MapConfig {
                        map,
                        game_dir: map_config.game_dir,
                    },
                ) {
                    Ok(app) => app,
                    Err(_) => {
                        eprintln!("cnc_launcher: error: map screen failed to render");
                        std::process::exit(2);
                    }
                }
            } else {
                LauncherApp::new(launcher)
            };
            Ok(Box::new(app))
        }),
    )
}
