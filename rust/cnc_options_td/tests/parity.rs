//! Parity tests for the Tiberian Dawn `OptionsClass` translation.
//!
//! Every expectation is read off `TIBERIANDAWN/OPTIONS.CPP`:
//!
//! * the constructor defaults (`:78-100`): GameSpeed/ScrollRate 4, Volume
//!   0xE0, ScoreVolume 0x90, Contrast/Color/Tint/Brightness 0x80, AutoScroll
//!   true and the four flags false;
//! * `Get_Brightness`/`Get_Contrast` are `Cardinal_To_Fixed(0x80, value-0x40)`
//!   (`:161-164,224-227`), and the setters are
//!   `0x40 + Fixed_To_Cardinal(0x80, value)` (`:146-158,209-221`);
//! * `Set_Color`/`Set_Tint` write the byte unchanged (`:166-179,229-242`);
//! * `Set_Score_Volume`/`Set_Sound_Volume` clamp to 0..255 (`:124-139,
//!   278-293`) and the feedback effect is `VOC_BLEEPY3`;
//! * `Normalize_Delay`'s table and `(delay*8)/(GameSpeed+1)` (`:748-781`);
//! * `Normalize_Sound` is `Fixed_To_Cardinal(volume, Volume)` (`:791-794`);
//! * `Load_Settings`'s 13 defaults and the 13 pass phrases (`:493-577`);
//! * `Save_Settings`'s 13 keys in order (`:684-696`).

use cnc_options_td::{
    ini_get, ini_write_count, mplayer_max, reset_engine, set_file_available, set_file_text,
    set_in_main_loop, set_ini_int, set_ini_string, set_obfuscate, slow_palette, special_bit,
    Options, DEFAULT_GAME_SPEED, PARM_3POINT, PARM_6PLAYER, PARM_BIB, PARM_COMBAT, PARM_HELIPAD,
    PARM_HUMAN, PARM_IQ, PARM_MCV, PARM_SCORE, PARM_SCROLLING, PARM_SQUISH, PARM_TREETARGET,
    PARM_TRUENAME, VOC_BLEEPY3,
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
    assert_eq!(options.game_speed(), DEFAULT_GAME_SPEED);
    assert_eq!(options.game_speed(), 4);
    assert_eq!(options.scroll_rate(), 4);
    assert_eq!(options.volume(), 0xE0);
    assert_eq!(options.score_volume(), 0x90);
    assert_eq!(options.contrast(), 0x80);
    assert_eq!(options.color(), 0x80);
    assert_eq!(options.tint(), 0x80);
    assert_eq!(options.brightness(), 0x80);
    assert!(options.auto_scroll());
    assert!(!options.is_death_announce());
    assert!(!options.is_score_repeat());
    assert!(!options.is_score_shuffle());
    assert!(!options.is_free_scroll());
}

#[test]
fn the_brightness_pair_uses_the_cardinal_conversions() {
    let _guard = serial();
    let mut options = Options::new();
    // Cardinal_To_Fixed(0x80, 0x80-0x40) = (64 << 8) / 128 = 128.
    assert_eq!(options.get_brightness(), 128);

    // 0x40 + Fixed_To_Cardinal(0x80, 0) = 0x40; the getter folds it back to 0.
    options.set_brightness(0);
    assert_eq!(options.brightness(), 0x40);
    assert_eq!(options.get_brightness(), 0);

    // 0x40 + ((128*255 + 128) >> 8) = 0x40 + 128 = 0xC0; the getter is 256.
    options.set_brightness(255);
    assert_eq!(options.brightness(), 0xC0);
    assert_eq!(options.get_brightness(), 256);
}

#[test]
fn the_contrast_pair_uses_the_cardinal_conversions() {
    let _guard = serial();
    let mut options = Options::new();
    assert_eq!(options.get_contrast(), 128);
    options.set_contrast(0);
    assert_eq!(options.contrast(), 0x40);
    assert_eq!(options.get_contrast(), 0);
    options.set_contrast(255);
    assert_eq!(options.contrast(), 0xC0);
    assert_eq!(options.get_contrast(), 256);
}

#[test]
fn color_and_tint_are_written_unchanged() {
    let _guard = serial();
    let mut options = Options::new();
    options.set_color(0x12);
    assert_eq!(options.color(), 0x12);
    assert_eq!(options.get_color(), 0x12);
    options.set_tint(0x34);
    assert_eq!(options.tint(), 0x34);
    assert_eq!(options.get_tint(), 0x34);
    // The shipped write is a byte store, so a value above 255 truncates.
    options.set_color(300);
    assert_eq!(options.color(), 44);
}

#[test]
fn the_volume_setters_clamp_and_report_to_the_sound_layer() {
    let _guard = serial();
    let mut options = Options::new();

    options.set_score_volume(300);
    assert_eq!(options.score_volume(), 255);
    options.set_score_volume(-1);
    assert_eq!(options.score_volume(), 0);

    options.set_sound_volume(300, false);
    assert_eq!(options.volume(), 255);
    options.set_sound_volume(-1, false);
    assert_eq!(options.volume(), 0);

    // The feedback effect is `Sound_Effect(VOC_BLEEPY3, NULL)`.
    options.set_sound_volume(100, true);
    let record = cnc_options_td::record();
    assert_eq!(record.SoundCalls, 1);
    assert_eq!(record.LastSound, VOC_BLEEPY3);

    // Both setters call `Set_Score_Vol`; the last one wins.
    options.set_score_volume(100);
    let record = cnc_options_td::record();
    assert_eq!(record.ScoreVolCalls, 3);
    assert_eq!(record.LastScoreVol, 100);
}

#[test]
fn one_time_pushes_the_stored_score_volume() {
    let _guard = serial();
    let mut options = Options::new();
    options.one_time();
    let record = cnc_options_td::record();
    assert_eq!(record.ScoreVolCalls, 1);
    assert_eq!(record.LastScoreVol, 0x90);
}

#[test]
fn the_brightness_setter_sets_the_palette_only_inside_the_main_loop() {
    let _guard = serial();
    let mut options = Options::new();
    options.set_brightness(128);
    assert_eq!(cnc_options_td::record().PaletteSets, 0);

    set_in_main_loop(true);
    options.set_brightness(128);
    assert_eq!(cnc_options_td::record().PaletteSets, 1);
    options.set_tint(128);
    assert_eq!(cnc_options_td::record().PaletteSets, 2);
}

#[test]
fn normalize_delay_uses_the_table_and_the_speed_division() {
    let _guard = serial();
    let mut options = Options::new();
    assert_eq!(options.normalize_delay(0), 0);
    // GameSpeed 4 selects column 4 of the table (`OPTIONS.CPP:748-767`).
    assert_eq!(options.normalize_delay(1), 1);
    assert_eq!(options.normalize_delay(2), 2);
    assert_eq!(options.normalize_delay(3), 3);
    assert_eq!(options.normalize_delay(4), 4);
    // 5 and up divide by GameSpeed+1.
    assert_eq!(options.normalize_delay(5), 8);
    assert_eq!(options.normalize_delay(10), 16);

    options.set_game_speed(3);
    assert_eq!(options.normalize_delay(1), 1);
    assert_eq!(options.normalize_delay(10), 20);
}

#[test]
fn normalize_sound_scales_by_the_stored_volume() {
    let _guard = serial();
    let options = Options::new();
    // (volume * 0xE0 + 0x80) >> 8.
    assert_eq!(options.normalize_sound(0), 0);
    assert_eq!(options.normalize_sound(100), 88);
    assert_eq!(options.normalize_sound(255), 223);
}

#[test]
fn load_settings_returns_early_without_a_file() {
    let _guard = serial();
    let mut options = Options::new();
    options.set_game_speed(7);
    set_file_available(false);
    options.load_settings();
    assert_eq!(options.game_speed(), 7);
    assert_eq!(cnc_options_td::record().IniReads, 0);
}

#[test]
fn load_settings_takes_the_shipped_defaults_from_the_ini() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(true);
    options.load_settings();

    assert_eq!(options.game_speed(), 4);
    assert_eq!(options.scroll_rate(), 4);
    assert_eq!(options.brightness(), 0x80);
    assert_eq!(options.volume(), 0xA0);
    assert_eq!(options.score_volume(), 0xFF);
    assert_eq!(options.contrast(), 0x80);
    assert_eq!(options.color(), 0x80);
    assert_eq!(options.tint(), 0x80);
    assert!(options.auto_scroll());
    assert!(!options.is_score_repeat());
    assert!(!options.is_score_shuffle());
    assert!(!options.is_death_announce());
    assert!(!options.is_free_scroll());
    assert_eq!(slow_palette(), 1);
    assert_eq!(cnc_options_td::record().IniReads, 27);
    assert_eq!(cnc_options_td::record().ObfuscateCalls, 13);
    // No pass phrase matched, so no `Special` bit was set.
    assert!(!special_bit(0));
    assert_eq!(mplayer_max(), 0);
}

#[test]
fn load_settings_sets_every_special_bit_the_pass_phrases_name() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(true);

    let phrases = [
        ("TrueNames", "TRUE", PARM_TRUENAME),
        ("Players", "SIX", PARM_6PLAYER),
        ("Rotation", "THREE", PARM_3POINT),
        ("Helipad", "HELI", PARM_HELIPAD),
        ("MCV", "MCV", PARM_MCV),
        ("Bibs", "BIB", PARM_BIB),
        ("TreeTarget", "TREE", PARM_TREETARGET),
        ("Combat", "COMBAT", PARM_COMBAT),
        ("Scores", "SCORE", PARM_SCORE),
        ("CombatIQ", "IQ", PARM_IQ),
        ("Overrun", "SQUISH", PARM_SQUISH),
        ("Sounds", "HUMAN", PARM_HUMAN),
        ("Scrolling", "SCROLL", PARM_SCROLLING),
    ];
    for (entry, phrase, value) in phrases {
        set_ini_string("Options", entry, phrase);
        set_obfuscate(phrase, value);
    }
    options.load_settings();

    assert!(special_bit(0)); // IsNamed
    assert_eq!(mplayer_max(), 6); // Players
    assert!(special_bit(1)); // IsThreePoint
    assert!(special_bit(2)); // IsSeparate
    assert!(special_bit(3)); // IsMCVDeploy
    assert!(special_bit(4)); // IsRoad
    assert!(special_bit(5)); // IsTreeTarget
    assert!(!special_bit(6)); // IsDefenderAdvantage cleared
    assert!(special_bit(7)); // IsVariation
    assert!(special_bit(8)); // IsSmartDefense
    assert!(special_bit(9)); // IsScatter
    assert!(special_bit(10)); // IsGross
    assert!(special_bit(11)); // IsJuvenile
    assert!(special_bit(12)); // IsScrollMod
}

#[test]
fn save_settings_writes_the_shipped_keys_in_order() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(false);
    options.save_settings();

    assert_eq!(ini_write_count(), 13);
    let expected = [
        ("GameSpeed", 4),
        ("ScrollRate", 4),
        ("Brightness", 0x80),
        ("Volume", 0xE0),
        ("ScoreVolume", 0x90),
        ("Contrast", 0x80),
        ("Color", 0x80),
        ("Tint", 0x80),
        ("AutoScroll", 1),
        ("IsScoreRepeat", 0),
        ("IsScoreShuffle", 0),
        ("DeathAnnounce", 0),
        ("FreeScrolling", 0),
    ];
    for (entry, value) in expected {
        assert_eq!(ini_get("Options", entry), value as i64, "{}", entry);
    }
    // The staging buffer is INIT.CPP's text; only its length reaches the file.
    assert_eq!(cnc_options_td::record().FileWrites, 1);
    assert_eq!(cnc_options_td::record().FileWriteLen, 0);
}

#[test]
fn save_settings_reads_the_existing_file_first() {
    let _guard = serial();
    let mut options = Options::new();
    set_file_available(true);
    set_file_text("existing");
    options.save_settings();
    // The read fills the staging buffer, so `strlen(buffer)` is the file
    // length the shipped writer passes to `Write`.
    assert_eq!(cnc_options_td::record().FileReads, 1);
    assert_eq!(
        cnc_options_td::record().FileWriteLen,
        "existing".len() as i32
    );
}

#[test]
fn set_reapplies_the_stored_values() {
    let _guard = serial();
    let mut options = Options::new();
    options.set_game_speed(5);
    options.set();
    let record = cnc_options_td::record();
    // Set_Brightness, Set_Contrast, Set_Color, Set_Tint each call
    // Adjust_Palette; the sound setter is quiet and the score setter reports.
    assert_eq!(record.ScoreVolCalls, 1);
    assert_eq!(record.SoundCalls, 0);
}

#[test]
fn process_is_the_empty_body() {
    let _guard = serial();
    let mut options = Options::new();
    options.process();
}

#[test]
fn fixup_palette_runs_without_touching_the_store() {
    let _guard = serial();
    let options = Options::new();
    options.fixup_palette();
    assert_eq!(options.brightness(), 0x80);
}
