// read off the shipped function, not guessed
//
// `TIBERIANDAWN/THEME.CPP` / `THEME.H`, with the constants read off
// `DEFINES.H` and the text ids off `CONQUER.H`. Every expected number below
// comes from those shipped sources, not from a run of this translation:
//
//   THEME_COUNT 37, THEME_LAST = THEME_BFEARED 32, THEME_NONE -1,
//   THEME_PICK_ANOTHER -2, TIMER_SECOND 60;
//   `_themes[0]` = AIRSTRIK / 627 / 0 / 200 / not normal / no variation /
//   no repeat / available;
//   `_themes[36]` = VALKYRIE / 645 / 0 / 306 / not normal / no variation /
//   repeat / available;
//   `_themes[14]` = AOI / 191 / 0 / 168 / normal / variation / no repeat;
//   the constructor leaves Current -1 and Score/Pending THEME_NONE;
//   `Theme_File_Name` prefers `.VAR` when the row varies, `Special.IsVariation`
//   is set and the file exists, else `.AUD`;
//   `Play_Song` streams at 0xFF, `Queue_Song` fades with 60;
//   `Next_Song` advances to the next allowed row, recursing from THEME_NONE;
//   `Is_Allowed` gates on Available, Normal, the variation/Jurassic/scenario
//   checks.

use cnc_theme_td::{
    reset_record, reset_theme_table_to_shipped, set_audio, set_file_available, set_options,
    set_scenario, set_special, set_theme_available, set_theme_normal, set_theme_repeat,
    set_theme_scenario, set_theme_variation, text_string, theme_data, Theme, ThemeRecord,
    THEME_COUNT, THEME_FIRST, THEME_LAST, THEME_NONE, THEME_PICK_ANOTHER, TIMER_SECOND,
};
use std::ffi::{CStr, CString};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Restores the shipped theme table on drop, including panic unwind, so a
/// failed mutating test cannot pollute the next test (an all-unavailable
/// table makes the shipped `Next_Song` do-while spin forever).
struct TableRestore;

impl Drop for TableRestore {
    fn drop(&mut self) {
        reset_theme_table_to_shipped();
    }
}

fn reset() -> Theme {
    reset_record();
    reset_theme_table_to_shipped();
    set_options(255, false, false);
    set_audio(true, 1, false, 1);
    set_special(false, false);
    set_scenario(0, 1);
    set_file_available(true);
    Theme::new()
}

fn cstr(pointer: *const std::ffi::c_char) -> String {
    if pointer.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn record() -> ThemeRecord {
    cnc_theme_td::record()
}

#[test]
fn the_table_is_the_shipped_one() {
    let _serial = serial();
    assert_eq!(THEME_COUNT, 37);
    assert_eq!(THEME_LAST, 32);
    assert_eq!((THEME_NONE, THEME_PICK_ANOTHER), (-1, -2));
    assert_eq!(TIMER_SECOND, 60);

    let first = theme_data(0);
    assert_eq!(cstr(first.Name), "AIRSTRIK");
    assert_eq!(
        (first.Fullname, first.Scenario, first.Duration),
        (627, 0, 200)
    );
    assert!(!first.Normal && !first.Variation && !first.Repeat && first.Available);

    let last = theme_data(36);
    assert_eq!(cstr(last.Name), "VALKYRIE");
    assert_eq!((last.Fullname, last.Scenario, last.Duration), (645, 0, 306));
    assert!(!last.Normal && !last.Variation && last.Repeat && last.Available);

    let aoi = theme_data(14);
    assert_eq!(cstr(aoi.Name), "AOI");
    assert_eq!((aoi.Fullname, aoi.Duration), (191, 168));
    assert!(aoi.Normal && aoi.Variation && !aoi.Repeat);
}

#[test]
fn the_constructor_is_the_shipped_body() {
    let _serial = serial();
    let theme = reset();
    assert_eq!(theme.current(), -1);
    assert_eq!(theme.score(), THEME_NONE);
    assert_eq!(theme.pending(), THEME_NONE);
}

#[test]
fn base_and_full_name_follow_the_shipped_branches() {
    let _serial = serial();
    let mut theme = reset();
    assert_eq!(cstr(theme.base_name(0)), "AIRSTRIK");
    assert_eq!(cstr(theme.base_name(THEME_NONE)), "No theme");
    assert_eq!(cstr(theme.full_name(0)), text_string(627));
    assert_eq!(cstr(theme.full_name(36)), text_string(645));
    assert!(theme.full_name(THEME_NONE).is_null());
    assert_eq!(theme.max_themes(), 37);
}

#[test]
fn track_length_is_the_table_duration() {
    let _serial = serial();
    let mut theme = reset();
    assert_eq!(theme.track_length(0), 200);
    assert_eq!(theme.track_length(36), 306);
    assert_eq!(theme.track_length(THEME_COUNT), 0);
}

#[test]
fn play_song_streams_aud_or_var() {
    let _serial = serial();
    let mut theme = reset();
    assert_eq!(theme.play_song(0), 1);
    assert_eq!(theme.score(), 0);
    assert_eq!(theme.current(), 1);
    let rec = record();
    assert_eq!(rec.StreamVolume, 0xFF);
    assert_eq!(
        CStr::from_bytes_until_nul(&rec.StreamName)
            .unwrap()
            .to_bytes(),
        b"AIRSTRIK.AUD"
    );

    // `_themes[14].Variation` is true; with `Special.IsVariation` and the file
    // present the name is the `.VAR` one.
    let mut theme = reset();
    set_special(true, false);
    set_file_available(true);
    theme.play_song(14);
    let rec = record();
    assert_eq!(
        CStr::from_bytes_until_nul(&rec.StreamName)
            .unwrap()
            .to_bytes(),
        b"AOI.VAR"
    );

    // Without the file the shipped fallback is `.AUD`.
    let mut theme = reset();
    set_special(true, false);
    set_file_available(false);
    theme.play_song(14);
    let rec = record();
    assert_eq!(
        CStr::from_bytes_until_nul(&rec.StreamName)
            .unwrap()
            .to_bytes(),
        b"AOI.AUD"
    );
    set_file_available(true);
    set_special(false, false);
}

#[test]
fn queue_song_fades_with_the_shipped_delay() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_current(7);
    theme.queue_song(3);
    assert_eq!(theme.pending(), 3);
    let rec = record();
    assert_eq!(rec.FadeCalls, 1);
    assert_eq!((rec.FadeHandle, rec.FadeTicks), (7, 60));
}

#[test]
fn stop_clears_the_shipped_fields() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_current(4);
    theme.set_score(2);
    theme.stop();
    assert_eq!(theme.current(), -1);
    assert_eq!(theme.score(), THEME_NONE);
    assert_eq!(theme.pending(), THEME_NONE);
    assert_eq!(record().StopHandle, 4);
}

#[test]
fn still_playing_reads_the_sample_status() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_current(4);
    set_audio(true, 1, false, 1);
    assert_eq!(theme.still_playing(), 1);
    set_audio(true, 1, false, 0);
    assert_eq!(theme.still_playing(), 0);
    theme.set_current(-1);
    assert_eq!(theme.still_playing(), 0);
}

#[test]
fn is_allowed_gates_on_available_normal_variation_and_scenario() {
    let _serial = serial();
    let _restore = TableRestore;
    let theme = reset();
    assert!(!theme.is_allowed(0)); // not normal, no variation

    set_theme_available(0, false);
    assert!(!theme.is_allowed(0));
    set_theme_available(0, true);

    // The variation path.
    set_theme_variation(0, true);
    set_special(true, false);
    assert!(theme.is_allowed(0)); // scenario 0 <= Scenario 1
    set_theme_scenario(0, 5);
    assert!(!theme.is_allowed(0)); // 5 > Scenario 1
    set_scenario(0, 6);
    assert!(theme.is_allowed(0));
    set_scenario(1, 1); // not GAME_NORMAL, the scenario gate is skipped
    assert!(theme.is_allowed(0));
    set_scenario(0, 1);

    // THEME_J1 needs Special.IsJurassic once the normal flag is off.
    set_theme_normal(10, false);
    set_theme_variation(10, true);
    set_theme_scenario(10, 0);
    set_special(true, false);
    assert!(!theme.is_allowed(10));
    set_special(true, true);
    assert!(theme.is_allowed(10));

    set_special(false, false);
    set_theme_normal(10, true);
    set_theme_variation(0, false);
    set_theme_variation(10, false);
    set_theme_scenario(0, 0);
    set_theme_scenario(10, 4);
}

#[test]
fn next_song_advances_through_the_allowed_rows() {
    let _serial = serial();
    let _restore = TableRestore;
    let mut theme = reset();
    // Row 1 is not normal; row 2 (CHRG) is the first allowed successor.
    assert_eq!(theme.next_song(0), 2);

    set_theme_available(2, false);
    assert_eq!(theme.next_song(0), 3);
    set_theme_available(2, true);

    set_theme_repeat(0, true);
    assert_eq!(theme.next_song(0), 0);
    set_theme_repeat(0, false);

    set_options(255, true, false);
    assert_eq!(theme.next_song(0), 0);
    set_options(255, false, false);
}

#[test]
fn from_name_matches_case_insensitively_then_by_substring() {
    let _serial = serial();
    let mut theme = reset();
    let name = CString::new("airstrik").unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, 0);

    let name = CString::new(text_string(627)).unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, 0);

    let name = CString::new("no such theme").unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, THEME_NONE);
    assert_eq!(unsafe { theme.from_name(std::ptr::null()) }, THEME_NONE);
}

#[test]
fn scan_sets_each_rows_availability_from_the_file_question() {
    let _serial = serial();
    let _restore = TableRestore;
    let _ = reset();
    set_file_available(false);
    Theme::scan();
    for index in THEME_FIRST..THEME_COUNT {
        assert!(!theme_data(index).Available, "row {index}");
    }
    assert_eq!(record().FileCalls, THEME_COUNT);

    set_file_available(true);
    Theme::scan();
    for index in THEME_FIRST..THEME_COUNT {
        assert!(theme_data(index).Available, "row {index}");
    }
    let _ = reset();
}

#[test]
fn ai_picks_and_plays_the_pending_song() {
    let _serial = serial();
    let mut theme = reset();
    set_audio(true, 1, false, 0);
    theme.set_pending(THEME_PICK_ANOTHER);
    theme.set_score(0);
    theme.set_current(-1);
    theme.ai();

    assert_eq!(theme.pending(), THEME_PICK_ANOTHER);
    assert_eq!(record().Callbacks, 1);
    assert_eq!(record().StreamCalls, 1);
    assert_eq!(theme.score(), 2);
}
