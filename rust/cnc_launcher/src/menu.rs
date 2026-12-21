//! In-game options dialog ported 1:1 from vendor `goptions_td/goptions.{h,cpp}`.
//!
//! `GameOptionsClass` — 7 buttons (LOAD/SAVE/DELETE/GAME/QUIT/RESUME/RESTATE)
//! at vendor hires geometry (factor=2): OptionWidth=448, OptionHeight=200,
//! centered; ButtonWidth=260, OButtonHeight=18, CaptionYPos=10, ButtonY=42,
//! Border1Len=144, Border2Len=32, ButtonResumeY=Height-30. Button nav via
//! UP/DOWN/ENTER/ESC. `Window_Box` green border + `Draw_Caption` (egui painter:
//! rect + border + caption text — no invented art).
//!
//! Button handlers: LOAD/SAVE/DELETE/QUIT/RESTATE = no-op stubs (record click,
//! declared); GAME = no-op (sub-panel is a separate wave); RESUME/ESC = close.

/// Vendor button IDs (1-based, `BUTTON_LOAD=1 .. BUTTON_RESTATE=7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOptionsButton {
    Load = 1,
    Save = 2,
    Delete = 3,
    Game = 4,
    Quit = 5,
    Resume = 6,
    Restate = 7,
}

impl GameOptionsButton {
    pub const ALL: [GameOptionsButton; 7] = [
        GameOptionsButton::Load,
        GameOptionsButton::Save,
        GameOptionsButton::Delete,
        GameOptionsButton::Game,
        GameOptionsButton::Quit,
        GameOptionsButton::Resume,
        GameOptionsButton::Restate,
    ];

    /// Verbatim label (TD `conquer_td.h`): Load Mission / Save Mission /
    /// Delete Mission / Game Controls / Abort Mission / Resume Mission / Restate.
    pub fn label(self) -> &'static str {
        match self {
            GameOptionsButton::Load => "Load Mission",
            GameOptionsButton::Save => "Save Mission",
            GameOptionsButton::Delete => "Delete Mission",
            GameOptionsButton::Game => "Game Controls",
            GameOptionsButton::Quit => "Abort Mission",
            GameOptionsButton::Resume => "Resume Mission",
            GameOptionsButton::Restate => "Restate",
        }
    }

    /// 0-based index (vendor `curbutton` is 1-based).
    pub fn idx(self) -> usize {
        (self as usize) - 1
    }
}

/// Vendor hires geometry (factor=2, `Adjust_Variables_For_Resolution`).
pub const OPTION_WIDTH: f32 = 448.0;
pub const OPTION_HEIGHT: f32 = 200.0;
pub const BUTTON_WIDTH: f32 = 260.0;
pub const O_BUTTON_HEIGHT: f32 = 18.0;
pub const CAPTION_Y_POS: f32 = 10.0;
pub const BUTTON_Y: f32 = 42.0;
pub const BORDER1_LEN: f32 = 144.0;
pub const BORDER2_LEN: f32 = 32.0;
pub const BUTTON_RESUME_Y: f32 = OPTION_HEIGHT - 30.0;

/// Outcome of an activation (ENTER/click).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOptionsAction {
    /// No-op stub: recorded, dialog stays open.
    Noop,
    /// RESUME/ESC: close the dialog.
    Close,
}

/// State machine for the in-game options dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOptionsClass {
    /// 0-based index into `GameOptionsButton::ALL`.
    pub curbutton: usize,
    /// Clicks recorded per button (no-op stubs record here).
    pub clicks: [u32; 7],
    /// Dialog open flag.
    pub open: bool,
}

impl Default for GameOptionsClass {
    fn default() -> Self {
        Self {
            // Vendor `curbutton = 6` (1-based) → 0-based 5 = Resume.
            curbutton: 5,
            clicks: [0; 7],
            open: false,
        }
    }
}

impl GameOptionsClass {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.open = true;
        self.curbutton = 5; // Resume (vendor default).
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// UP: move selection up (wrap). Vendor GAME_NORMAL wraps LOAD↔RESTATE.
    pub fn nav_up(&mut self) {
        self.curbutton = (self.curbutton + 6) % 7;
    }

    /// DOWN: move selection down (wrap).
    pub fn nav_down(&mut self) {
        self.curbutton = (self.curbutton + 1) % 7;
    }

    /// ENTER/click on the current button.
    pub fn activate(&mut self) -> GameOptionsAction {
        let btn = GameOptionsButton::ALL[self.curbutton];
        self.clicks[self.curbutton] += 1;
        match btn {
            GameOptionsButton::Resume => {
                self.close();
                GameOptionsAction::Close
            }
            _ => GameOptionsAction::Noop,
        }
    }

    /// ESC: close the dialog.
    pub fn esc(&mut self) -> GameOptionsAction {
        self.close();
        GameOptionsAction::Close
    }

    /// Click on a specific button (mouse).
    pub fn click(&mut self, btn: GameOptionsButton) -> GameOptionsAction {
        self.curbutton = btn.idx();
        self.activate()
    }

    /// Caption text (TXT_OPTIONS = "Options").
    pub fn caption(&self) -> &'static str {
        "Options"
    }

    /// Button rect for `btn` inside a dialog rect (hires geometry).
    pub fn button_rect(&self, dialog: eframe::egui::Rect, btn: GameOptionsButton) -> eframe::egui::Rect {
        let idx = btn.idx();
        let y = if idx < 5 {
            dialog.min.y + BUTTON_Y + (O_BUTTON_HEIGHT + 2.0) * idx as f32
        } else {
            dialog.min.y + BUTTON_RESUME_Y
        };
        let w = if btn == GameOptionsButton::Resume || btn == GameOptionsButton::Restate {
            180.0
        } else {
            BUTTON_WIDTH
        };
        let x = if btn == GameOptionsButton::Resume {
            dialog.min.x + 10.0
        } else if btn == GameOptionsButton::Restate {
            dialog.max.x - w - 10.0
        } else {
            dialog.min.x + (dialog.width() - w) / 2.0
        };
        eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::new(x, y),
            eframe::egui::Vec2::new(w, O_BUTTON_HEIGHT),
        )
    }

    /// Dialog rect centered on `screen` (hires geometry, factor=2).
    pub fn dialog_rect(screen: eframe::egui::Rect) -> eframe::egui::Rect {
        let x = screen.min.x + (screen.width() - OPTION_WIDTH) / 2.0;
        let y = screen.min.y + (screen.height() - OPTION_HEIGHT) / 2.0;
        eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::new(x, y),
            eframe::egui::Vec2::new(OPTION_WIDTH, OPTION_HEIGHT),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_vendor() {
        let o = GameOptionsClass::default();
        assert_eq!(o.curbutton, 5); // Resume (vendor curbutton=6).
        assert!(!o.open);
        assert_eq!(o.clicks, [0; 7]);
    }

    #[test]
    fn nav_wraps_both_directions() {
        let mut o = GameOptionsClass::default();
        o.nav_up(); // 5 → 4
        assert_eq!(o.curbutton, 4);
        o.nav_up(); // 4 → 3
        assert_eq!(o.curbutton, 3);
        o.nav_up(); // 3 → 2
        o.nav_up(); // 2 → 1
        o.nav_up(); // 1 → 0
        o.nav_up(); // 0 → 6 (wrap)
        assert_eq!(o.curbutton, 6);
        o.nav_down(); // 6 → 0 (wrap)
        assert_eq!(o.curbutton, 0);
    }

    #[test]
    fn activate_resume_closes_and_records() {
        let mut o = GameOptionsClass::default();
        o.open();
        let action = o.activate();
        assert_eq!(action, GameOptionsAction::Close);
        assert!(!o.open);
        assert_eq!(o.clicks[5], 1);
    }

    #[test]
    fn activate_noop_stub_stays_open() {
        let mut o = GameOptionsClass::default();
        o.open();
        o.curbutton = 0; // Load
        let action = o.activate();
        assert_eq!(action, GameOptionsAction::Noop);
        assert!(o.open);
        assert_eq!(o.clicks[0], 1);
    }

    #[test]
    fn esc_closes_dialog() {
        let mut o = GameOptionsClass::default();
        o.open();
        let action = o.esc();
        assert_eq!(action, GameOptionsAction::Close);
        assert!(!o.open);
    }

    #[test]
    fn labels_match_vendor() {
        assert_eq!(GameOptionsButton::Load.label(), "Load Mission");
        assert_eq!(GameOptionsButton::Save.label(), "Save Mission");
        assert_eq!(GameOptionsButton::Delete.label(), "Delete Mission");
        assert_eq!(GameOptionsButton::Game.label(), "Game Controls");
        assert_eq!(GameOptionsButton::Quit.label(), "Abort Mission");
        assert_eq!(GameOptionsButton::Resume.label(), "Resume Mission");
        assert_eq!(GameOptionsButton::Restate.label(), "Restate");
    }

    #[test]
    fn dialog_rect_centers_on_screen() {
        let screen = eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1280.0, 800.0),
        );
        let d = GameOptionsClass::dialog_rect(screen);
        assert!((d.width() - OPTION_WIDTH).abs() < 1e-3);
        assert!((d.height() - OPTION_HEIGHT).abs() < 1e-3);
        assert!((d.min.x - (1280.0 - OPTION_WIDTH) / 2.0).abs() < 1e-3);
        assert!((d.min.y - (800.0 - OPTION_HEIGHT) / 2.0).abs() < 1e-3);
    }

    #[test]
    fn button_rect_resume_at_bottom_left() {
        let screen = eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1280.0, 800.0),
        );
        let d = GameOptionsClass::dialog_rect(screen);
        let o = GameOptionsClass::default();
        let r = o.button_rect(d, GameOptionsButton::Resume);
        assert!((r.min.y - (d.min.y + BUTTON_RESUME_Y)).abs() < 1e-3);
        assert!((r.min.x - (d.min.x + 10.0)).abs() < 1e-3);
    }
}


impl GameOptionsClass {
    /// Paint the dialog: green border box, caption text, 7 buttons.
    /// Returns the button clicked this frame (mouse), if any.
    pub fn paint(
        &mut self,
        ui: &mut eframe::egui::Ui,
        screen: eframe::egui::Rect,
    ) -> Option<GameOptionsButton> {
        let dialog = Self::dialog_rect(screen);
        let painter = ui.painter();
        painter.rect_filled(dialog, 0.0, eframe::egui::Color32::from_rgb(16, 20, 32));
        painter.rect_stroke(
            dialog,
            0.0,
            eframe::egui::Stroke::new(2.0_f32, eframe::egui::Color32::from_rgb(64, 200, 96)),
        );
        let cap_y = dialog.min.y + CAPTION_Y_POS;
        painter.text(
            eframe::egui::Pos2::new(dialog.center().x, cap_y),
            eframe::egui::Align2::CENTER_TOP,
            self.caption(),
            eframe::egui::FontId::proportional(14.0),
            eframe::egui::Color32::from_rgb(238, 240, 245),
        );
        let mut clicked = None;
        for btn in GameOptionsButton::ALL {
            let rect = self.button_rect(dialog, btn);
            let selected = btn.idx() == self.curbutton;
            let fill = if selected {
                eframe::egui::Color32::from_rgba_unmultiplied(232, 197, 110, 48)
            } else {
                eframe::egui::Color32::TRANSPARENT
            };
            painter.rect_filled(rect, 0.0, fill);
            painter.rect_stroke(
                rect,
                0.0,
                eframe::egui::Stroke::new(1.0_f32, eframe::egui::Color32::from_rgb(96, 104, 128)),
            );
            let color = if selected {
                eframe::egui::Color32::from_rgb(232, 197, 110)
            } else {
                eframe::egui::Color32::from_rgb(238, 240, 245)
            };
            painter.text(
                rect.center(),
                eframe::egui::Align2::CENTER_CENTER,
                btn.label(),
                eframe::egui::FontId::proportional(12.0),
                color,
            );
            let resp = ui.interact(
                rect,
                ui.id().with(format!("game_options_btn_{:?}", btn)),
                eframe::egui::Sense::click(),
            );
            if resp.clicked() {
                clicked = Some(btn);
            }
        }
        clicked
    }
}
