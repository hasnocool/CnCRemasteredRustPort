//! Launcher screen state machine mirroring the original in-game
//! title/main-menu flow:
//!
//! `CNC_Init -> DLL_Startup -> Main_Game -> Init_Game -> title page ->
//! Select_Game -> Main_Menu` (window titles: RA "Red Alert",
//! TD "Command & Conquer").
//!
//! Pure state + transitions, no rendering. The egui front-end lives in
//! `src/app.rs` (bin-only module wired up by `src/main.rs`).
//!
//! Menu buttons in the original are text-only (`TextButtonClass`).
//! RA order follows `MENUS.CPP` (`FIXIT_VERSION_3`): Counterstrike
//! Missions, Aftermath Missions, Start New Game, Load Mission,
//! Multiplayer Game, Intro, Exit Game -- plus Internet Game (WIN32)
//! after Start New Game as in the non-FIXIT_3 layout. TD mirrors RA
//! (`NEWMENU`) with "Intro & Sneak Peek" and New/Bonus Missions.
//! Labels are verbatim: RA expansion strings from `WOLSTRNG.CPP`,
//! TD strings from `TIBERIANDAWN/CONQUER.H`.
//!
//! Actions that would launch the actual game host go through the
//! [`GameHost`] seam (`set_host`); without a host, or for actions the
//! host does not implement, they record an honest status message
//! instead of faking success. A user-supplied C&C Remastered install
//! for scenario maps is not wired in yet.

pub mod infantry;
pub mod objects;
pub mod units;
pub mod render;
pub mod sidebar;
pub mod scenario;
pub mod templates;

/// Which game the launcher is hosting menus for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    RedAlert,
    TiberianDawn,
}

impl Game {
    /// Original window title (`Red Alert` / `Command & Conquer`).
    pub fn window_title(self) -> &'static str {
        match self {
            Game::RedAlert => "Red Alert",
            Game::TiberianDawn => "Command & Conquer",
        }
    }

    /// Title-page heading shown on the game-select screen.
    pub fn display_name(self) -> &'static str {
        match self {
            Game::RedAlert => "Red Alert",
            Game::TiberianDawn => "Command & Conquer",
        }
    }

    /// Short tag used in screenshot/screen names (`ra` / `td`).
    pub fn tag(self) -> &'static str {
        match self {
            Game::RedAlert => "ra",
            Game::TiberianDawn => "td",
        }
    }
}

/// Live version string from the linked DLL-interface crate, formatted
/// like the original `V%s` (`Version_Name()`): `V0x102`
/// (`CNC_DLL_API_VERSION`).
pub fn version_string(game: Game) -> String {
    let version = match game {
        Game::RedAlert => unsafe { cnc_dllinterface::cnc_dllinterface_version(0) },
        Game::TiberianDawn => unsafe { cnc_dllinterface_td::cnc_dllinterface_td_version(0) },
    };
    format!("V{version:#x}")
}

/// Screens of the title/main-menu flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    GameSelect,
    /// Title page with "stand by" text; auto-advances to MainMenu.
    Title(Game),
    MainMenu(Game),
    Difficulty(Game),
    SidePick(Game),
    Expansion(Game),
    Load(Game),
    Multiplayer(Game),
    Intro(Game),
}

impl Screen {
    pub fn game(self) -> Option<Game> {
        match self {
            Screen::GameSelect => None,
            Screen::Title(g)
            | Screen::MainMenu(g)
            | Screen::Difficulty(g)
            | Screen::SidePick(g)
            | Screen::Expansion(g)
            | Screen::Load(g)
            | Screen::Multiplayer(g)
            | Screen::Intro(g) => Some(g),
        }
    }
}

/// Expansion packs offered from the main menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpansionKind {
    Counterstrike,
    Aftermath,
    NewMissions,
    BonusMissions,
}

impl ExpansionKind {
    pub fn label(self) -> &'static str {
        match self {
            ExpansionKind::Counterstrike => "Counterstrike Missions",
            ExpansionKind::Aftermath => "Aftermath Missions",
            ExpansionKind::NewMissions => "New Missions",
            ExpansionKind::BonusMissions => "Bonus Missions",
        }
    }
}

/// Multiplayer transports offered by `Select_MPlayer_Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpKind {
    Internet,
    Modem,
    NullModem,
    Ipx,
    Skirmish,
}

impl MpKind {
    pub fn label(self) -> &'static str {
        match self {
            MpKind::Internet => "Internet Game",
            MpKind::Modem => "Modem Game",
            MpKind::NullModem => "Null Modem Game",
            MpKind::Ipx => "IPX Game",
            MpKind::Skirmish => "Skirmish",
        }
    }

    pub const ALL: [MpKind; 5] = [
        MpKind::Internet,
        MpKind::Modem,
        MpKind::NullModem,
        MpKind::Ipx,
        MpKind::Skirmish,
    ];
}

/// Side choices: RA Allies/Soviet (`INIT.CPP`), TD GDI/NOD (`INTRO.CPP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideId {
    Allies,
    Soviet,
    Gdi,
    Nod,
}

impl SideId {
    pub fn label(self) -> &'static str {
        match self {
            SideId::Allies => "Allies",
            SideId::Soviet => "Soviet",
            SideId::Gdi => "GDI",
            SideId::Nod => "Nod",
        }
    }
}

/// Side options for a game, in original pick order.
pub fn side_options(game: Game) -> [SideId; 2] {
    match game {
        Game::RedAlert => [SideId::Allies, SideId::Soviet],
        Game::TiberianDawn => [SideId::Gdi, SideId::Nod],
    }
}

/// Difficulty slider range. `Fetch_Difficulty` returns 0 (easiest) to
/// 4 (hardest) in fine mode (`Rule.IsFineDifficulty`, slider max 5),
/// 0..=2 coarse. Labels: Easy at the left end, Normal in the middle,
/// Hard at the right end.
pub const DIFFICULTY_MIN: u8 = 0;
pub const DIFFICULTY_MAX: u8 = 4;
pub const DIFFICULTY_DEFAULT: u8 = 2;

pub fn difficulty_label(level: u8) -> &'static str {
    match level.clamp(DIFFICULTY_MIN, DIFFICULTY_MAX) {
        0 => "Easy",
        1 => "Easy+",
        2 => "Normal",
        3 => "Hard+",
        _ => "Hard",
    }
}

/// One main-menu entry: verbatim label + action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuItem {
    pub label: &'static str,
    pub action: MenuAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Expansion(ExpansionKind),
    StartNewGame,
    InternetGame,
    LoadMission,
    MultiplayerGame,
    Intro,
    ExitGame,
}

/// Main-menu entries for a game, in original button order.
///
/// RA (`MENUS.CPP`): Counterstrike Missions, Aftermath Missions,
/// Start New Game, Internet Game (WIN32), Load Mission,
/// Multiplayer Game, Intro, Exit Game.
/// TD (`NEWMENU`, mirrors RA): New Missions, Bonus Missions,
/// Start New Game, Internet Game, Load Mission, Multiplayer Game,
/// Intro & Sneak Peek, Exit Game.
pub fn menu_items(game: Game) -> Vec<MenuItem> {
    let item = |label, action| MenuItem { label, action };
    match game {
        Game::RedAlert => vec![
            item(
                ExpansionKind::Counterstrike.label(),
                MenuAction::Expansion(ExpansionKind::Counterstrike),
            ),
            item(
                ExpansionKind::Aftermath.label(),
                MenuAction::Expansion(ExpansionKind::Aftermath),
            ),
            item("Start New Game", MenuAction::StartNewGame),
            item("Internet Game", MenuAction::InternetGame),
            item("Load Mission", MenuAction::LoadMission),
            item("Multiplayer Game", MenuAction::MultiplayerGame),
            item("Intro", MenuAction::Intro),
            item("Exit Game", MenuAction::ExitGame),
        ],
        Game::TiberianDawn => vec![
            item(
                ExpansionKind::NewMissions.label(),
                MenuAction::Expansion(ExpansionKind::NewMissions),
            ),
            item(
                ExpansionKind::BonusMissions.label(),
                MenuAction::Expansion(ExpansionKind::BonusMissions),
            ),
            item("Start New Game", MenuAction::StartNewGame),
            item("Internet Game", MenuAction::InternetGame),
            item("Load Mission", MenuAction::LoadMission),
            item("Multiplayer Game", MenuAction::MultiplayerGame),
            item("Intro & Sneak Peek", MenuAction::Intro),
            item("Exit Game", MenuAction::ExitGame),
        ],
    }
}

/// Frames the title page stays up before advancing to the main menu
/// (the original waits for loading; here it is a short beat).
pub const TITLE_TICKS: u32 = 100;

/// Honest status shown when an action would launch the game host,
/// which is not wired into this launcher yet.
pub const HOST_NOT_WIRED: &str =
    "Game host not wired yet - launcher only mirrors the original menu flow.";

/// A scenario map discovered under a game install's `CNCDATA` tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    /// Display name (the scenario file stem, e.g. `SCG72EA`).
    pub name: String,
    /// Filesystem path of the scenario `.INI`.
    pub path: std::path::PathBuf,
}

/// Game host seam: the launcher asks a host to do the real work behind
/// menu actions. Every method returns a human-readable outcome string
/// for the status line; the default implementations keep the honest
/// `HOST_NOT_WIRED` behavior, so a partial host only overrides what it
/// can actually do.
pub trait GameHost: Send + Sync + std::fmt::Debug {
    /// Scenarios offered by Load Mission, in display order.
    fn scenarios(&self, _game: Game) -> Vec<Scenario> {
        Vec::new()
    }

    /// Start a new game (campaign/skirmish runtime).
    fn start_new_game(&self, _game: Game, _difficulty: u8, _side: SideId) -> String {
        HOST_NOT_WIRED.to_string()
    }

    /// Load a scenario map; the outcome describes what was loaded.
    fn load_scenario(&self, _scenario: &Scenario) -> String {
        HOST_NOT_WIRED.to_string()
    }
}

/// Launcher state machine.
#[derive(Debug, Clone)]
pub struct Launcher {
    pub screen: Screen,
    /// Fine difficulty slider position, 0..=4.
    pub difficulty_level: u8,
    pub side: Option<SideId>,
    pub expansion: Option<ExpansionKind>,
    pub mp_kind: Option<MpKind>,
    /// Last action outcome, shown in the UI status line.
    pub status: String,
    pub should_quit: bool,
    /// Game host behind menu actions; `None` keeps the honest
    /// not-wired status messages.
    pub host: Option<std::sync::Arc<dyn GameHost>>,
    /// Scenarios discovered for the current Load Mission visit.
    pub load_scenarios: Vec<Scenario>,
    /// Selected index into `load_scenarios`.
    pub scenario: Option<usize>,
    title_ticks: u32,
    /// When true the title page does not auto-advance (screenshots).
    freeze_title: bool,
}

impl Default for Launcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Launcher {
    pub fn new() -> Self {
        Launcher {
            screen: Screen::GameSelect,
            difficulty_level: DIFFICULTY_DEFAULT,
            side: None,
            expansion: None,
            mp_kind: None,
            status: String::new(),
            should_quit: false,
            host: None,
            load_scenarios: Vec::new(),
            scenario: None,
            title_ticks: 0,
            freeze_title: false,
        }
    }

    /// Attach a game host. Menu actions that the host implements will
    /// call into it; the rest keep the honest not-wired status.
    pub fn set_host(&mut self, host: std::sync::Arc<dyn GameHost>) {
        self.host = Some(host);
    }

    /// Build a launcher parked on a named screen (screenshot mode).
    /// Names: `game-select`, `title-ra`, `menu-ra`, `difficulty-ra`,
    /// `side-ra`, `expansion-ra`, `load-ra`, `multiplayer-ra`,
    /// `intro-ra`, and the same with `-td`.
    pub fn for_screen(name: &str) -> Option<Self> {
        let mut l = Launcher::new();
        let game = |suffix: &str| match suffix {
            "ra" => Some(Game::RedAlert),
            "td" => Some(Game::TiberianDawn),
            _ => None,
        };
        let (head, tail) = name.rsplit_once('-')?;
        if name == "game-select" {
            return Some(l);
        }
        let g = game(tail)?;
        l.freeze_title = true;
        l.screen = match head {
            "title" => Screen::Title(g),
            "menu" => Screen::MainMenu(g),
            "difficulty" => Screen::Difficulty(g),
            "side" => {
                l.side = Some(side_options(g)[0]);
                Screen::SidePick(g)
            }
            "expansion" => {
                l.expansion = Some(match g {
                    Game::RedAlert => ExpansionKind::Counterstrike,
                    Game::TiberianDawn => ExpansionKind::NewMissions,
                });
                Screen::Expansion(g)
            }
            "load" => {
                l.enter_load(g);
                Screen::Load(g)
            }
            "multiplayer" => {
                l.mp_kind = Some(MpKind::Skirmish);
                Screen::Multiplayer(g)
            }
            "intro" => Screen::Intro(g),
            _ => return None,
        };
        Some(l)
    }

    pub fn current_game(&self) -> Option<Game> {
        self.screen.game()
    }

    /// GameSelect -> Title(game). No-op elsewhere.
    pub fn select_game(&mut self, game: Game) {
        if self.screen == Screen::GameSelect {
            self.screen = Screen::Title(game);
            self.title_ticks = 0;
            self.status.clear();
        }
    }

    /// Advance the title page timer; Title -> MainMenu after
    /// `TITLE_TICKS` frames unless frozen.
    pub fn tick(&mut self) {
        if let Screen::Title(game) = self.screen {
            if !self.freeze_title {
                self.title_ticks += 1;
                if self.title_ticks >= TITLE_TICKS {
                    self.screen = Screen::MainMenu(game);
                }
            }
        }
    }

    /// Press a main-menu button. No-op outside MainMenu.
    pub fn press_menu(&mut self, action: MenuAction) {
        let Screen::MainMenu(game) = self.screen else {
            return;
        };
        match action {
            MenuAction::Expansion(kind) => {
                self.expansion = Some(kind);
                self.screen = Screen::Expansion(game);
            }
            MenuAction::StartNewGame => {
                self.screen = Screen::Difficulty(game);
            }
            MenuAction::InternetGame => {
                self.mp_kind = Some(MpKind::Internet);
                self.screen = Screen::Multiplayer(game);
            }
            MenuAction::LoadMission => {
                self.enter_load(game);
            }
            MenuAction::MultiplayerGame => {
                self.mp_kind = None;
                self.screen = Screen::Multiplayer(game);
            }
            MenuAction::Intro => {
                self.screen = Screen::Intro(game);
            }
            MenuAction::ExitGame => {
                self.should_quit = true;
            }
        }
    }

    pub fn set_difficulty(&mut self, level: u8) {
        self.difficulty_level = level.clamp(DIFFICULTY_MIN, DIFFICULTY_MAX);
    }

    /// Difficulty OK -> side pick.
    pub fn confirm_difficulty(&mut self) {
        if let Screen::Difficulty(game) = self.screen {
            self.screen = Screen::SidePick(game);
        }
    }

    pub fn choose_side(&mut self, side: SideId) {
        self.side = Some(side);
    }

    /// Enter the Load Mission screen, discovering scenarios through the
    /// attached host (empty list when no host or no install is found).
    fn enter_load(&mut self, game: Game) {
        self.load_scenarios = self
            .host
            .as_ref()
            .map(|h| h.scenarios(game))
            .unwrap_or_default();
        self.scenario = None;
        self.screen = Screen::Load(game);
    }

    /// Select a scenario in the Load Mission list. No-op out of range.
    pub fn choose_scenario(&mut self, index: usize) {
        if index < self.load_scenarios.len() {
            self.scenario = Some(index);
        }
    }

    /// Side pick OK: asks the host to start a new game when one is
    /// attached; without a host (or for actions the host does not
    /// implement) the honest not-wired status is recorded. Returns to
    /// the main menu either way.
    pub fn confirm_side(&mut self) {
        if let Screen::SidePick(game) = self.screen {
            let side = self.side.map(|s| s.label()).unwrap_or("-");
            let mut status = format!(
                "New game: {} - {} - difficulty {} ({})",
                game.display_name(),
                side,
                self.difficulty_level,
                difficulty_label(self.difficulty_level)
            );
            if let (Some(host), Some(side)) = (&self.host, self.side) {
                status.push_str(&format!(". {}", host.start_new_game(game, self.difficulty_level, side)));
            } else {
                status.push_str(&format!(". {HOST_NOT_WIRED}"));
            }
            self.status = status;
            self.screen = Screen::MainMenu(game);
        }
    }

    pub fn choose_expansion(&mut self, kind: ExpansionKind) {
        self.expansion = Some(kind);
    }

    /// Expansion OK: would start the expansion mission list.
    pub fn confirm_expansion(&mut self) {
        if let Screen::Expansion(game) = self.screen {
            let label = self.expansion.map(|e| e.label()).unwrap_or("New Missions");
            self.status = format!("{label}: {HOST_NOT_WIRED}");
            self.screen = Screen::MainMenu(game);
        }
    }

    /// Load OK: asks the host to load the selected scenario. With no
    /// host, no scenarios, or no selection the status stays honest.
    pub fn confirm_load(&mut self) {
        if let Screen::Load(game) = self.screen {
            self.status = match (&self.host, self.scenario) {
                (Some(host), Some(index)) => {
                    let scenario = &self.load_scenarios[index];
                    format!("Load Mission: {}", host.load_scenario(scenario))
                }
                (Some(_), None) if !self.load_scenarios.is_empty() => {
                    "Load Mission: select a scenario first.".to_string()
                }
                _ => format!("Load Mission: no scenario maps found. {HOST_NOT_WIRED}"),
            };
            self.screen = Screen::MainMenu(game);
        }
    }

    pub fn choose_mp(&mut self, kind: MpKind) {
        self.mp_kind = Some(kind);
    }

    /// Multiplayer OK: would enter the chosen transport lobby.
    pub fn confirm_multiplayer(&mut self) {
        if let Screen::Multiplayer(game) = self.screen {
            let label = self
                .mp_kind
                .map(|k| k.label())
                .unwrap_or("Multiplayer Game");
            self.status = format!("{label}: {HOST_NOT_WIRED}");
            self.screen = Screen::MainMenu(game);
        }
    }

    /// Intro screen action: would play the teaser reel.
    pub fn confirm_intro(&mut self) {
        if let Screen::Intro(game) = self.screen {
            self.status = format!("Intro: {HOST_NOT_WIRED}");
            self.screen = Screen::MainMenu(game);
        }
    }

    /// Esc / Back. Walks one step toward the game-select screen.
    pub fn back(&mut self) {
        self.screen = match self.screen {
            Screen::GameSelect => Screen::GameSelect,
            Screen::Title(_) => Screen::GameSelect,
            Screen::MainMenu(_) => Screen::GameSelect,
            Screen::Difficulty(g) => Screen::MainMenu(g),
            Screen::SidePick(g) => Screen::Difficulty(g),
            Screen::Expansion(g) | Screen::Load(g) | Screen::Multiplayer(g) | Screen::Intro(g) => {
                Screen::MainMenu(g)
            }
        };
    }

    pub fn exit(&mut self) {
        self.should_quit = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_menu(game: Game) -> Launcher {
        let mut l = Launcher::new();
        l.select_game(game);
        for _ in 0..TITLE_TICKS {
            l.tick();
        }
        assert_eq!(l.screen, Screen::MainMenu(game));
        l
    }

    #[test]
    fn starts_on_game_select() {
        let l = Launcher::new();
        assert_eq!(l.screen, Screen::GameSelect);
        assert_eq!(l.current_game(), None);
        assert!(!l.should_quit);
    }

    #[test]
    fn select_game_goes_to_title_then_menu() {
        let mut l = Launcher::new();
        l.select_game(Game::RedAlert);
        assert_eq!(l.screen, Screen::Title(Game::RedAlert));
        for _ in 0..TITLE_TICKS - 1 {
            l.tick();
        }
        assert_eq!(l.screen, Screen::Title(Game::RedAlert));
        l.tick();
        assert_eq!(l.screen, Screen::MainMenu(Game::RedAlert));
    }

    #[test]
    fn frozen_title_does_not_advance() {
        let mut l = Launcher::for_screen("title-td").unwrap();
        assert_eq!(l.screen, Screen::Title(Game::TiberianDawn));
        for _ in 0..TITLE_TICKS * 2 {
            l.tick();
        }
        assert_eq!(l.screen, Screen::Title(Game::TiberianDawn));
    }

    #[test]
    fn select_game_only_from_game_select() {
        let mut l = at_menu(Game::RedAlert);
        l.select_game(Game::TiberianDawn);
        assert_eq!(l.screen, Screen::MainMenu(Game::RedAlert));
    }

    #[test]
    fn ra_menu_labels_and_order() {
        let labels: Vec<&str> = menu_items(Game::RedAlert).iter().map(|i| i.label).collect();
        assert_eq!(
            labels,
            [
                "Counterstrike Missions",
                "Aftermath Missions",
                "Start New Game",
                "Internet Game",
                "Load Mission",
                "Multiplayer Game",
                "Intro",
                "Exit Game",
            ]
        );
    }

    #[test]
    fn td_menu_labels_and_order() {
        let labels: Vec<&str> = menu_items(Game::TiberianDawn)
            .iter()
            .map(|i| i.label)
            .collect();
        assert_eq!(
            labels,
            [
                "New Missions",
                "Bonus Missions",
                "Start New Game",
                "Internet Game",
                "Load Mission",
                "Multiplayer Game",
                "Intro & Sneak Peek",
                "Exit Game",
            ]
        );
    }

    #[test]
    fn version_strings_from_linked_crates() {
        assert_eq!(version_string(Game::RedAlert), "V0x102");
        assert_eq!(version_string(Game::TiberianDawn), "V0x102");
    }

    #[test]
    fn window_titles_match_original() {
        assert_eq!(Game::RedAlert.window_title(), "Red Alert");
        assert_eq!(Game::TiberianDawn.window_title(), "Command & Conquer");
    }

    #[test]
    fn start_new_game_flow_reaches_side_pick_and_reports_honestly() {
        let mut l = at_menu(Game::RedAlert);
        l.press_menu(MenuAction::StartNewGame);
        assert_eq!(l.screen, Screen::Difficulty(Game::RedAlert));
        l.set_difficulty(4);
        l.confirm_difficulty();
        assert_eq!(l.screen, Screen::SidePick(Game::RedAlert));
        l.choose_side(SideId::Soviet);
        l.confirm_side();
        assert_eq!(l.screen, Screen::MainMenu(Game::RedAlert));
        assert!(l.status.contains("Soviet"), "status: {}", l.status);
        assert!(l.status.contains("Hard"), "status: {}", l.status);
        assert!(l.status.contains(HOST_NOT_WIRED), "status: {}", l.status);
    }

    #[test]
    fn td_side_options_are_gdi_nod() {
        assert_eq!(side_options(Game::TiberianDawn), [SideId::Gdi, SideId::Nod]);
        assert_eq!(
            side_options(Game::RedAlert),
            [SideId::Allies, SideId::Soviet]
        );
    }

    #[test]
    fn difficulty_clamps_and_labels() {
        let mut l = Launcher::new();
        l.set_difficulty(99);
        assert_eq!(l.difficulty_level, DIFFICULTY_MAX);
        assert_eq!(difficulty_label(0), "Easy");
        assert_eq!(difficulty_label(2), "Normal");
        assert_eq!(difficulty_label(4), "Hard");
        assert_eq!(difficulty_label(99), "Hard");
    }

    #[test]
    fn menu_actions_route_to_screens() {
        let mut l = at_menu(Game::TiberianDawn);
        l.press_menu(MenuAction::Expansion(ExpansionKind::BonusMissions));
        assert_eq!(l.screen, Screen::Expansion(Game::TiberianDawn));
        assert_eq!(l.expansion, Some(ExpansionKind::BonusMissions));
        l.back();
        l.press_menu(MenuAction::LoadMission);
        assert_eq!(l.screen, Screen::Load(Game::TiberianDawn));
        l.confirm_load();
        assert_eq!(l.screen, Screen::MainMenu(Game::TiberianDawn));
        assert!(l.status.contains(HOST_NOT_WIRED));
        l.press_menu(MenuAction::InternetGame);
        assert_eq!(l.screen, Screen::Multiplayer(Game::TiberianDawn));
        assert_eq!(l.mp_kind, Some(MpKind::Internet));
        l.back();
        l.press_menu(MenuAction::Intro);
        assert_eq!(l.screen, Screen::Intro(Game::TiberianDawn));
        l.confirm_intro();
        assert_eq!(l.screen, Screen::MainMenu(Game::TiberianDawn));
    }

    #[test]
    fn exit_sets_quit() {
        let mut l = at_menu(Game::RedAlert);
        l.press_menu(MenuAction::ExitGame);
        assert!(l.should_quit);
    }

    #[test]
    fn back_walks_to_game_select() {
        let mut l = at_menu(Game::RedAlert);
        l.press_menu(MenuAction::StartNewGame);
        l.confirm_difficulty();
        assert_eq!(l.screen, Screen::SidePick(Game::RedAlert));
        l.back();
        assert_eq!(l.screen, Screen::Difficulty(Game::RedAlert));
        l.back();
        assert_eq!(l.screen, Screen::MainMenu(Game::RedAlert));
        l.back();
        assert_eq!(l.screen, Screen::GameSelect);
        l.back();
        assert_eq!(l.screen, Screen::GameSelect);
    }

    #[test]
    fn press_menu_outside_menu_is_noop() {
        let mut l = Launcher::new();
        l.press_menu(MenuAction::StartNewGame);
        assert_eq!(l.screen, Screen::GameSelect);
        assert!(!l.should_quit);
    }

    #[test]
    fn for_screen_names() {
        assert_eq!(
            Launcher::for_screen("game-select").unwrap().screen,
            Screen::GameSelect
        );
        assert_eq!(
            Launcher::for_screen("menu-ra").unwrap().screen,
            Screen::MainMenu(Game::RedAlert)
        );
        assert_eq!(
            Launcher::for_screen("side-td").unwrap().screen,
            Screen::SidePick(Game::TiberianDawn)
        );
        assert!(Launcher::for_screen("bogus").is_none());
        assert!(Launcher::for_screen("menu-xx").is_none());
    }
}
