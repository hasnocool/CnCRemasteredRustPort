//! Options state ported 1:1 from vendor `options_td/options.{h,cpp}`.
//!
//! Fields + defaults per `OptionsClass::OptionsClass`. `Load_Settings`/
//! `Save_Settings` read/write `CONQUER.INI` `[Options]` section (path from
//! the install dir; missing file → defaults, honest). `Set_Brightness`/
//! `Set_Color`/`Set_Contrast`/`Set_Tint` store state only — vendor
//! `Adjust_Palette` is `#if(0)` (disabled), so no palette adjust is done.
//! `Normalize_Delay` is live in vendor and ported. Volume setters store
//! state only (no audio).

use std::path::{Path, PathBuf};

/// Default `GameSpeed` (1/15 s timer, `TIMER_SECOND / TICKS_PER_SECOND`).
pub const DEFAULT_GAME_SPEED: u32 = 4;
/// Default `ScrollRate`.
pub const DEFAULT_SCROLL_RATE: u32 = 4;
/// Default `Brightness`.
pub const DEFAULT_BRIGHTNESS: u8 = 0x80;
/// Default `Volume` (sound effects).
pub const DEFAULT_VOLUME: u8 = 0xE0;
/// Default `ScoreVolume`.
pub const DEFAULT_SCORE_VOLUME: u8 = 0x90;
/// Default `Contrast`/`Color`/`Tint`.
pub const DEFAULT_CONTRAST: u8 = 0x80;
pub const DEFAULT_COLOR: u8 = 0x80;
pub const DEFAULT_TINT: u8 = 0x80;

/// Vendor `OptionsClass` state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionsClass {
    /// Delay between game frames, 1/60 s. Default 4 (1/15 s).
    pub game_speed: u32,
    /// Distance to scroll. Default 4.
    pub scroll_rate: u32,
    /// Brightness. Default 0x80.
    pub brightness: u8,
    /// Volume for sound effects. Default 0xE0.
    pub volume: u8,
    /// Volume for scores. Default 0x90.
    pub score_volume: u8,
    /// Contrast. Default 0x80.
    pub contrast: u8,
    /// Saturation (color). Default 0x80.
    pub color: u8,
    /// Hue (tint). Default 0x80.
    pub tint: u8,
    /// Does map autoscroll? Default true.
    pub auto_scroll: bool,
    /// Score should repeat? Default false.
    pub is_score_repeat: bool,
    /// Score list should shuffle? Default false.
    pub is_score_shuffle: bool,
    /// Announce enemy deaths? Default false (GERMAN/FRENCH build only).
    pub is_death_announce: bool,
    /// Allow free direction scrolling? Default false.
    pub is_free_scroll: bool,
    /// Slow palette? Default true (vendor `SlowPalette` default 1).
    pub slow_palette: bool,
}

impl Default for OptionsClass {
    fn default() -> Self {
        Self {
            game_speed: DEFAULT_GAME_SPEED,
            scroll_rate: DEFAULT_SCROLL_RATE,
            brightness: DEFAULT_BRIGHTNESS,
            volume: DEFAULT_VOLUME,
            score_volume: DEFAULT_SCORE_VOLUME,
            contrast: DEFAULT_CONTRAST,
            color: DEFAULT_COLOR,
            tint: DEFAULT_TINT,
            auto_scroll: true,
            is_score_repeat: false,
            is_score_shuffle: false,
            is_death_announce: false,
            is_free_scroll: false,
            slow_palette: true,
        }
    }
}

impl OptionsClass {
    /// INI path: `CONQUER.INI` in the install dir.
    pub fn ini_path(install_dir: &Path) -> PathBuf {
        install_dir.join("CONQUER.INI")
    }

    /// Read `[Options]` section from the install dir's CONQUER.INI.
    /// Missing file or missing keys → defaults (honest).
    pub fn load_settings(&mut self, install_dir: &Path) {
        let path = Self::ini_path(install_dir);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => return,
        };
        let section = parse_section(&text, "Options");
        self.game_speed = get_int(&section, "GameSpeed", DEFAULT_GAME_SPEED as i64) as u32;
        self.scroll_rate = get_int(&section, "ScrollRate", DEFAULT_SCROLL_RATE as i64) as u32;
        self.brightness = get_int(&section, "Brightness", DEFAULT_BRIGHTNESS as i64) as u8;
        self.volume = get_int(&section, "Volume", 0xA0) as u8;
        self.score_volume = get_int(&section, "ScoreVolume", 0xFF) as u8;
        self.contrast = get_int(&section, "Contrast", DEFAULT_CONTRAST as i64) as u8;
        self.color = get_int(&section, "Color", DEFAULT_COLOR as i64) as u8;
        self.tint = get_int(&section, "Tint", DEFAULT_TINT as i64) as u8;
        self.auto_scroll = get_int(&section, "AutoScroll", 1) != 0;
        self.is_score_repeat = get_int(&section, "IsScoreRepeat", 0) != 0;
        self.is_score_shuffle = get_int(&section, "IsScoreShuffle", 0) != 0;
        self.is_death_announce = get_int(&section, "DeathAnnounce", 0) != 0;
        self.is_free_scroll = get_int(&section, "FreeScrolling", 0) != 0;
        self.slow_palette = get_int(&section, "SlowPalette", 1) != 0;
    }

    /// Write `[Options]` section to the install dir's CONQUER.INI.
    /// Creates the file if absent (vendor writes via WWWritePrivateProfileInt).
    pub fn save_settings(&self, install_dir: &Path) -> std::io::Result<()> {
        let path = Self::ini_path(install_dir);
        let mut text = std::fs::read_to_string(&path).unwrap_or_default();
        let mut section = parse_section(&text, "Options");
        section.insert("GameSpeed".into(), self.game_speed.to_string());
        section.insert("ScrollRate".into(), self.scroll_rate.to_string());
        section.insert("Brightness".into(), self.brightness.to_string());
        section.insert("Volume".into(), self.volume.to_string());
        section.insert("ScoreVolume".into(), self.score_volume.to_string());
        section.insert("Contrast".into(), self.contrast.to_string());
        section.insert("Color".into(), self.color.to_string());
        section.insert("Tint".into(), self.tint.to_string());
        section.insert("AutoScroll".into(), (self.auto_scroll as u8).to_string());
        section.insert("IsScoreRepeat".into(), (self.is_score_repeat as u8).to_string());
        section.insert("IsScoreShuffle".into(), (self.is_score_shuffle as u8).to_string());
        section.insert("DeathAnnounce".into(), (self.is_death_announce as u8).to_string());
        section.insert("FreeScrolling".into(), (self.is_free_scroll as u8).to_string());
        section.insert("SlowPalette".into(), (self.slow_palette as u8).to_string());
        text = upsert_section(&text, "Options", &section);
        std::fs::write(&path, text)
    }

    /// Store brightness (no palette adjust — vendor `Adjust_Palette` is `#if(0)`).
    pub fn set_brightness(&mut self, brightness: u8) {
        self.brightness = brightness;
    }

    /// Store color (saturation). No palette adjust.
    pub fn set_color(&mut self, color: u8) {
        self.color = color;
    }

    /// Store contrast. No palette adjust.
    pub fn set_contrast(&mut self, contrast: u8) {
        self.contrast = contrast;
    }

    /// Store tint (hue). No palette adjust.
    pub fn set_tint(&mut self, tint: u8) {
        self.tint = tint;
    }

    /// Store sound volume (no audio).
    pub fn set_sound_volume(&mut self, volume: u8, _feedback: bool) {
        self.volume = volume;
    }

    /// Store score volume (no audio).
    pub fn set_score_volume(&mut self, volume: u8) {
        self.score_volume = volume;
    }

    /// Store score repeat flag.
    pub fn set_repeat(&mut self, on: bool) {
        self.is_score_repeat = on;
    }

    /// Store score shuffle flag.
    pub fn set_shuffle(&mut self, on: bool) {
        self.is_score_shuffle = on;
    }

    /// Vendor `Normalize_Delay` — live in vendor.
    pub fn normalize_delay(&self, delay: i32) -> i32 {
        const ADJUST: [[i32; 8]; 4] = [
            [2, 2, 1, 1, 1, 1, 1, 1],
            [3, 3, 3, 2, 2, 2, 1, 1],
            [5, 4, 4, 3, 3, 2, 2, 1],
            [7, 6, 5, 4, 4, 4, 3, 2],
        ];
        if delay == 0 {
            return 0;
        }
        if delay < 5 {
            let gs = (self.game_speed as usize).min(7);
            return ADJUST[(delay - 1) as usize][gs];
        }
        (delay * 8) / (self.game_speed as i32 + 1)
    }
}

/// Parse a `[Section]` block from INI text. Returns key→value map.
fn parse_section(text: &str, section: &str) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let name = &line[1..line.len() - 1];
            in_section = name.eq_ignore_ascii_case(section);
            continue;
        }
        if !in_section || line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    out
}

fn get_int(section: &std::collections::HashMap<String, String>, key: &str, default: i64) -> i64 {
    section
        .get(key)
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(default)
}

/// Replace or insert the `[Section]` block in INI text.
fn upsert_section(text: &str, section: &str, kv: &std::collections::HashMap<String, String>) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    let mut in_section = false;
    let mut section_started = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let name = &trimmed[1..trimmed.len() - 1];
            if name.eq_ignore_ascii_case(section) {
                in_section = true;
                section_started = true;
                i += 1;
                // Skip old section body
                while i < lines.len() {
                    let l = lines[i].trim();
                    if l.starts_with('[') && l.ends_with(']') {
                        break;
                    }
                    i += 1;
                }
                // Write new section
                out.push_str(&format!("[{section}]\n"));
                let mut keys: Vec<_> = kv.keys().collect();
                keys.sort();
                for k in keys {
                    out.push_str(&format!("{k}={}\n", kv[k]));
                }
                continue;
            } else {
                in_section = false;
            }
        }
        if !in_section {
            out.push_str(line);
            out.push('\n');
        }
        i += 1;
    }
    if !section_started {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("[{section}]\n"));
        let mut keys: Vec<_> = kv.keys().collect();
        keys.sort();
        for k in keys {
            out.push_str(&format!("{k}={}\n", kv[k]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_vendor() {
        let o = OptionsClass::default();
        assert_eq!(o.game_speed, 4);
        assert_eq!(o.scroll_rate, 4);
        assert_eq!(o.brightness, 0x80);
        assert_eq!(o.volume, 0xE0);
        assert_eq!(o.score_volume, 0x90);
        assert_eq!(o.contrast, 0x80);
        assert_eq!(o.color, 0x80);
        assert_eq!(o.tint, 0x80);
        assert!(o.auto_scroll);
        assert!(!o.is_score_repeat);
        assert!(!o.is_score_shuffle);
        assert!(!o.is_death_announce);
        assert!(!o.is_free_scroll);
        assert!(o.slow_palette);
    }

    #[test]
    fn normalize_delay_uses_vendor_table() {
        let o = OptionsClass::default();
        // delay=0 → 0
        assert_eq!(o.normalize_delay(0), 0);
        // delay=1, GameSpeed=4 → ADJUST[0][4] = 1
        assert_eq!(o.normalize_delay(1), 1);
        // delay=2, GameSpeed=4 → ADJUST[1][4] = 2
        assert_eq!(o.normalize_delay(2), 2);
        // delay=5, GameSpeed=4 → (5*8)/(4+1) = 8
        assert_eq!(o.normalize_delay(5), 8);
    }

    #[test]
    fn load_missing_file_keeps_defaults() {
        let dir = std::env::temp_dir().join(format!("options_test_{}_{}", std::process::id(), "missing"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut o = OptionsClass::default();
        o.load_settings(&dir);
        assert_eq!(o, OptionsClass::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_then_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("options_test_{}_roundtrip", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut o = OptionsClass::default();
        o.game_speed = 6;
        o.volume = 0x50;
        o.is_free_scroll = true;
        o.save_settings(&dir).unwrap();
        let mut o2 = OptionsClass::default();
        o2.load_settings(&dir);
        assert_eq!(o2.game_speed, 6);
        assert_eq!(o2.volume, 0x50);
        assert!(o2.is_free_scroll);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn set_volume_and_flags_store_state() {
        let mut o = OptionsClass::default();
        o.set_sound_volume(0x42, false);
        o.set_score_volume(0x33);
        o.set_repeat(true);
        o.set_shuffle(true);
        o.set_brightness(0x99);
        o.set_color(0x77);
        o.set_contrast(0x55);
        o.set_tint(0x44);
        assert_eq!(o.volume, 0x42);
        assert_eq!(o.score_volume, 0x33);
        assert!(o.is_score_repeat);
        assert!(o.is_score_shuffle);
        assert_eq!(o.brightness, 0x99);
        assert_eq!(o.color, 0x77);
        assert_eq!(o.contrast, 0x55);
        assert_eq!(o.tint, 0x44);
    }
}
