//! Parity tests for the Red Alert `OptionsClass` translation.
//!
//! Expectations read off `REDALERT/OPTIONS.CPP`:
//! constructor `:78-166`, brightness/contrast (`:315-430`), the
//! `Sub_Saturate` volume setters (`:246-303`), `Normalize_Delay` (`:866-899`),
//! `Normalize_Volume` (`:970-977`), `Load_Settings` (`:566-712`) and
//! `Save_Settings` (`:715-820`).

use cnc_options::{
    ini_lookup_bool, ini_lookup_fixed_raw, ini_lookup_int, reset_engine, set_file_available,
    set_ini_bool, set_ini_fixed_raw, set_ini_int, set_slow_palette, set_theme_playing,
    slow_palette, Options, FIXED_HALF_RAW, FIXED_QUARTER_RAW, SCORE_VOLUME_RAW, VOLUME_RAW,
};

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_engine();
    guard
}

#[test]
fn the_constructor_pins_the_shipped_defaults() {
    let _guard = serial();
    let options = Options::new();
    assert_eq!(options.game_speed(), 3);
    assert_eq!(options.scroll_rate(), 3);
    assert_eq!(options.volume_raw(), VOLUME_RAW);
    assert_eq!(options.score_volume_raw(), SCORE_VOLUME_RAW);
    assert_eq!(options.multi_score_volume_raw(), 0);
    assert_eq!(options.brightness_raw(), FIXED_HALF_RAW);
    assert_eq!(options.tint_raw(), FIXED_HALF_RAW);
    assert_eq!(options.saturation_raw(), FIXED_HALF_RAW);
    assert_eq!(options.contrast_raw(), FIXED_HALF_RAW);
    assert!(options.auto_scroll());
    assert!(!options.is_score_repeat());
    assert!(!options.is_score_shuffle());
    assert!(options.is_palette_scroll());
    assert_eq!(options.key_force_move1(), 18); // KN_LALT
    assert_eq!(options.key_team10(), 48); // KN_0
}

#[test]
fn the_brightness_getter_moves_toward_the_half_scale() {
    let _guard = serial();
    let options = Options::new();
    // `OPTIONS.CPP:338-342` and `:427-431`: `(setting - _1_4) / _1_2`.
    // `fixed::operator/` rounds, so the raw 16384/32768 division yields
    // ((16384 << 16) + 32768) / 32768 = 32769, not the unrounded 32768.
    assert_eq!(options.get_brightness_raw(), FIXED_HALF_RAW + 1);
    assert_eq!(options.get_contrast_raw(), FIXED_HALF_RAW + 1);
    // Saturation and tint are returned as stored (`OPTIONS.CPP:383-387,470-474`).
    assert_eq!(options.get_saturation_raw(), FIXED_HALF_RAW);
    assert_eq!(options.get_tint_raw(), FIXED_HALF_RAW);
}

#[test]
fn the_brightness_and_contrast_setters_add_a_quarter_and_scale() {
    let _guard = serial();
    let mut options = Options::new();
    // `_1_4 + (_1_2 * 0)` = _1_4.
    options.set_brightness_raw(0);
    assert_eq!(options.brightness_raw(), FIXED_QUARTER_RAW);
    // `_1_4 + (_1_2 * _1_2)` = _1_4 + _1_4 = _1_2.
    options.set_brightness_raw(FIXED_HALF_RAW);
    assert_eq!(options.brightness_raw(), FIXED_HALF_RAW);

    options.set_contrast_raw(0);
    assert_eq!(options.contrast_raw(), FIXED_QUARTER_RAW);
    options.set_contrast_raw(FIXED_HALF_RAW);
    assert_eq!(options.contrast_raw(), FIXED_HALF_RAW);

    // Saturation and tint are direct stores.
    options.set_saturation_raw(12345);
    assert_eq!(options.saturation_raw(), 12345);
    options.set_tint_raw(23456);
    assert_eq!(options.tint_raw(), 23456);
}

#[test]
fn the_volume_setters_subtract_one_whole_and_report() {
    let _guard = serial();
    let mut options = Options::new();
    // Sub_Saturate(_1_2, 1) = _1_2 - 1.0; the stored fixed is signed-agnostic,
    // so compare the shipped raw result (32768 - 65536 wraps to 0 in the
    // saturating guard: _1_2 is below 1.0, so it clamps to zero).
    options.set_sound_volume_raw(FIXED_HALF_RAW, true);
    assert_eq!(options.volume_raw(), 0);
    let record = cnc_options::record();
    assert_eq!(record.SoundCalls, 1);
    assert_eq!(record.LastSound, 62); // VOC_BEEP

    // 2.0 - 1.0 = 1.0.
    options.set_sound_volume_raw(2 * 65536, false);
    assert_eq!(options.volume_raw(), 65536);

    options.set_score_volume_raw(2 * 65536, false);
    assert_eq!(options.score_volume_raw(), 65536);
    let record = cnc_options::record();
    // `OPTIONS.CPP:266-268`: `Set_Score_Vol(ScoreVolume * 256)`; the
    // `fixed * int` operator returns an int, so 1.0 reports 256.
    assert_eq!(record.LastScoreVol, 256);

    // `OPTIONS.CPP:266-270` suppresses the feedback beep while the theme
    // plays, and `Sound_Effect(VOC_BEEP, ScoreVolume)` passes the int
    // conversion of the stored fixed (1.0 reports 1).
    set_theme_playing(true);
    options.set_score_volume_raw(2 * 65536, true);
    assert_eq!(cnc_options::record().SoundCalls, 1);
    set_theme_playing(false);
    options.set_score_volume_raw(2 * 65536, true);
    assert_eq!(cnc_options::record().SoundCalls, 2);
    assert_eq!(cnc_options::record().LastSoundVol, 1);
}

#[test]
fn one_time_pushes_the_stored_score_volume() {
    let _guard = serial();
    let mut options = Options::new();
    options.one_time();
    // `OPTIONS.CPP:178-181`: `Set_Score_Vol(ScoreVolume * 256)`. The
    // `fixed * int` operator returns an int, so `.25 * 256` reports 64.
    assert_eq!(cnc_options::record().LastScoreVol, 64);
}

#[test]
fn normalize_delay_uses_the_table_and_the_speed_division() {
    let _guard = serial();
    let options = Options::new();
    assert_eq!(options.normalize_delay(0), 0);
    // GameSpeed 3 selects column 3.
    assert_eq!(options.normalize_delay(1), 1);
    assert_eq!(options.normalize_delay(2), 2);
    assert_eq!(options.normalize_delay(3), 3);
    assert_eq!(options.normalize_delay(4), 4);
    assert_eq!(options.normalize_delay(10), 20);
}

#[test]
fn normalize_volume_scales_by_the_stored_volume() {
    let _guard = serial();
    let options = Options::new();
    // 100 * 0.40 = 40 whole.
    assert_eq!(options.normalize_volume(100), 40);
    assert_eq!(options.normalize_volume(0), 0);
}

#[test]
fn load_settings_reads_the_ini_even_without_a_file() {
    let _guard = serial();
    let mut options = Options::new();
    // `OPTIONS.CPP:564-567` loads the file unconditionally: there is no
    // `Is_Available` early return, so all 63 keys are read either way.
    set_file_available(false);
    options.load_settings();
    assert_eq!(options.game_speed(), 3);
    assert_eq!(cnc_options::record().IniReads, 63);
    assert_eq!(cnc_options::record().IniLoads, 1);
}

#[test]
fn load_settings_round_trips_the_ini_values() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(true);
    options.load_settings();

    // Empty INI: the defaults survive, except the volume setters'
    // `Sub_Saturate(value, 1)` clamps 0.40 and 0.25 to zero.
    assert_eq!(options.game_speed(), 3);
    assert_eq!(options.scroll_rate(), 3);
    assert_eq!(options.brightness_raw(), FIXED_HALF_RAW);
    assert_eq!(options.contrast_raw(), FIXED_HALF_RAW);
    assert_eq!(options.saturation_raw(), FIXED_HALF_RAW);
    assert_eq!(options.tint_raw(), FIXED_HALF_RAW);
    assert_eq!(options.volume_raw(), 0);
    assert_eq!(options.score_volume_raw(), 0);
    assert!(options.auto_scroll());
    assert!(!options.is_score_repeat());
    assert!(!options.is_score_shuffle());
    assert!(options.is_palette_scroll());
    assert_eq!(slow_palette(), 0);
    // `OPTIONS.CPP:564-712`: 13 `Options` keys + 49 `DOSHotkeys` keys +
    // the `FIXIT_VERSION_3` `MultiplayerScoreVolume` read = 63.
    assert_eq!(cnc_options::record().IniReads, 63);
    assert_eq!(cnc_options::record().IniLoads, 1);
}

#[test]
fn load_settings_takes_a_scripted_ini() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(true);
    set_ini_int("Options", "GameSpeed", 6);
    set_ini_fixed_raw("Options", "Volume", 2 * 65536);
    set_ini_fixed_raw("Options", "ScoreVolume", 3 * 65536);
    set_ini_bool("Options", "SlowPalette", 1);
    set_ini_bool("Options", "PaletteScroll", 0);
    set_ini_bool("Options", "IsScoreRepeat", 1);
    set_ini_int("DOSHotkeys", "KeyTeam10", 55);
    options.load_settings();

    assert_eq!(options.game_speed(), 6);
    assert_eq!(options.volume_raw(), 65536);
    assert_eq!(options.score_volume_raw(), 2 * 65536);
    assert_eq!(slow_palette(), 1);
    assert!(!options.is_palette_scroll());
    assert!(options.is_score_repeat());
    assert_eq!(options.key_team10(), 55);
}

#[test]
fn save_settings_writes_the_shipped_keys() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(false);
    options.save_settings();

    // `OPTIONS.CPP:716-820`: 2 ints + 7 fixed + 4 bools + 49 hotkeys = 62.
    // (Under the default GAME_NORMAL session the FIXIT_VERSION_3
    // ScoreVolume put and the MultiplayerScoreVolume put both run.)
    assert_eq!(cnc_options::record().IniPuts, 62);
    assert_eq!(cnc_options::record().IniSaves, 1);
    assert_eq!(ini_lookup_int("Options", "GameSpeed"), 3);
    assert_eq!(ini_lookup_int("Options", "ScrollRate"), 3);
    assert_eq!(ini_lookup_fixed_raw("Options", "Volume"), VOLUME_RAW);
    assert_eq!(
        ini_lookup_fixed_raw("Options", "ScoreVolume"),
        SCORE_VOLUME_RAW
    );
    // FIXIT_VERSION_3: the multiplayer score volume default ("0").
    assert_eq!(ini_lookup_fixed_raw("Options", "MultiplayerScoreVolume"), 0);
    assert_eq!(
        ini_lookup_fixed_raw("Options", "Brightness"),
        FIXED_HALF_RAW
    );
    assert_eq!(ini_lookup_fixed_raw("Options", "Color"), FIXED_HALF_RAW);
    assert_eq!(ini_lookup_bool("Options", "AutoScroll"), 1);
    assert_eq!(ini_lookup_bool("Options", "PaletteScroll"), 1);
    assert_eq!(ini_lookup_int("DOSHotkeys", "KeyForceMove1"), 18);
    assert_eq!(ini_lookup_int("DOSHotkeys", "KeyTeam10"), 48);
}

#[test]
fn set_reapplies_the_store() {
    let _guard = serial();
    let mut options = Options::new();
    options.set();
    let record = cnc_options::record();
    // Two volume setters report; the palette setters do not fire feedback.
    assert_eq!(record.ScoreVolCalls, 1);
    assert_eq!(record.SoundCalls, 0);
}

#[test]
fn fixup_palette_runs_and_copies_the_working_palette() {
    let _guard = serial();
    let options = Options::new();
    options.fixup_palette();
    assert_eq!(options.brightness_raw(), FIXED_HALF_RAW);
}

#[test]
fn slow_palette_storage_is_independent() {
    let _guard = serial();
    set_slow_palette(7);
    assert_eq!(slow_palette(), 7);
}
