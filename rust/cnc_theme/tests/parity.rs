// read off the shipped function, not guessed
//
// `REDALERT/THEME.CPP` / `THEME.H`, with the constants read off `DEFINES.H`
// and the text ids off `CONQUER.H`. Every expected number below comes from
// those shipped sources, not from a run of this translation:
//
//   THEME_COUNT 31, THEME_LAST 30, THEME_QUIET -3, THEME_PICK_ANOTHER -2,
//   THEME_NONE -1, TIMER_SECOND 60;
//   `_themes[0]` = BIGF226M / 435 / 0 / 307 / normal / 0x3D6 (HOUSEF_ALLIES);
//   `_themes[30]` = VR2 / 533 / 0 / 255 / normal / HOUSEF_SOVIET|SPAIN;
//   the constructor leaves Current -1 and Score/Pending THEME_NONE;
//   `Play_Song` streams at 0xFF with the `.AUD` name;
//   `Queue_Song` fades with `THEME_DELAY` 60;
//   `Track_Length` is the row's Duration, 0 out of range;
//   `Is_Allowed` gates on Available, Normal, the owner bit and the solo
//   scenario; `Next_Song` advances to the next allowed row or stays when
//   repeating.

use cnc_theme::{
    reset_record, set_audio, set_file_available, set_options, set_player, set_scenario,
    set_theme_available, set_theme_normal, set_theme_owner, set_theme_repeat, set_theme_scenario,
    text_string, theme_data, Theme, ThemeRecord, THEME_COUNT, THEME_FIRST, THEME_LAST, THEME_NONE,
    THEME_PICK_ANOTHER, THEME_QUIET, TIMER_SECOND,
};
use std::ffi::{CStr, CString};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() -> Theme {
    reset_record();
    set_options(255, false, false);
    set_audio(true, 1, false, 1);
    set_player(0, false);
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
    cnc_theme::record()
}

#[test]
fn the_table_is_the_shipped_one() {
    assert_eq!(THEME_COUNT, 31);
    assert_eq!(THEME_LAST, 30);
    assert_eq!((THEME_QUIET, THEME_PICK_ANOTHER, THEME_NONE), (-3, -2, -1));
    assert_eq!(TIMER_SECOND, 60);

    let first = theme_data(0);
    assert_eq!(cstr(first.Name), "BIGF226M");
    assert_eq!(
        (first.Fullname, first.Scenario, first.Duration),
        (435, 0, 307)
    );
    assert!(first.Normal && first.Available && !first.Repeat);
    assert_eq!(first.Owner, 491); // HOUSEF_ALLIES

    let last = theme_data(30);
    assert_eq!(cstr(last.Name), "VR2");
    assert_eq!((last.Fullname, last.Scenario, last.Duration), (533, 0, 255));
    assert_eq!(last.Owner, 533); // HOUSEF_SOVIET | HOUSEF_SPAIN
}

#[test]
fn the_constructor_is_the_shipped_initial_list() {
    let _serial = serial();
    let theme = reset();
    assert_eq!(theme.current(), -1);
    assert_eq!(theme.score(), THEME_NONE);
    assert_eq!(theme.pending(), THEME_NONE);
}

#[test]
fn base_and_full_name_follow_the_shipped_branches() {
    let _serial = serial();
    let theme = reset();
    assert_eq!(cstr(theme.base_name(0)), "BIGF226M");
    assert_eq!(cstr(theme.base_name(THEME_NONE)), "No theme");
    assert_eq!(cstr(theme.full_name(0)), text_string(435));
    assert_eq!(cstr(theme.full_name(30)), text_string(533));
    assert!(theme.full_name(THEME_NONE).is_null());
    assert!(theme.full_name(THEME_COUNT).is_null());
    assert_eq!(theme.max_themes(), 31);
}

#[test]
fn track_length_is_the_table_duration() {
    let _serial = serial();
    let theme = reset();
    assert_eq!(theme.track_length(0), 307);
    assert_eq!(theme.track_length(30), 255);
    assert_eq!(theme.track_length(-1), 0);
    assert_eq!(theme.track_length(THEME_COUNT), 0);
}

#[test]
fn play_song_streams_the_aud_name_at_ff() {
    let _serial = serial();
    let mut theme = reset();
    let handle = theme.play_song(0);
    assert_eq!(handle, 1);
    assert_eq!(theme.score(), 0);
    assert_eq!(theme.current(), 1);

    let record = record();
    assert_eq!(record.StreamCalls, 1);
    assert_eq!(record.StreamVolume, 0xFF);
    assert_eq!(
        CStr::from_bytes_until_nul(&record.StreamName)
            .unwrap()
            .to_bytes(),
        b"BIGF226M.AUD"
    );
}

#[test]
fn queue_song_fades_the_current_handle() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_current(7);
    theme.queue_song(3);
    assert_eq!(theme.pending(), 3);

    let record = record();
    assert_eq!(record.FadeCalls, 1);
    assert_eq!(record.FadeHandle, 7);
    assert_eq!(record.FadeTicks, TIMER_SECOND);
}

#[test]
fn stop_and_suspend_clear_the_shipped_fields() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_current(4);
    theme.set_score(2);
    theme.stop();
    assert_eq!(theme.current(), -1);
    assert_eq!(theme.score(), THEME_NONE);
    assert_eq!(theme.pending(), THEME_NONE);
    assert_eq!(record().StopCalls, 1);
    assert_eq!(record().StopHandle, 4);

    let mut theme = reset();
    theme.set_current(5);
    theme.set_score(3);
    theme.suspend();
    assert_eq!(theme.current(), -1);
    assert_eq!(theme.pending(), 3);
    assert_eq!(theme.score(), THEME_NONE);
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
fn is_allowed_gates_on_the_shipped_four_tests() {
    let _serial = serial();
    let theme = reset();
    assert!(theme.is_allowed(0));

    set_theme_available(0, false);
    assert!(!theme.is_allowed(0));
    set_theme_available(0, true);

    set_theme_normal(0, false);
    assert!(!theme.is_allowed(0));
    set_theme_normal(0, true);

    set_player(10, true); // HOUSE_BAD is not in HOUSEF_ALLIES
    assert!(!theme.is_allowed(0));
    set_player(0, true); // HOUSE_SPAIN is
    assert!(theme.is_allowed(0));
    set_player(0, false);

    set_theme_scenario(5, 5);
    set_scenario(0, 3);
    assert!(!theme.is_allowed(5));
    set_scenario(0, 5);
    assert!(theme.is_allowed(5));
    set_theme_scenario(5, 0);
    set_scenario(0, 1);
}

#[test]
fn next_song_advances_skips_and_repeats() {
    let _serial = serial();
    let theme = reset();
    assert_eq!(theme.next_song(0), 1);

    set_theme_available(1, false);
    assert_eq!(theme.next_song(0), 2);
    set_theme_available(1, true);

    set_theme_repeat(0, true);
    assert_eq!(theme.next_song(0), 0);
    set_theme_repeat(0, false);

    set_options(255, true, false);
    assert_eq!(theme.next_song(0), 0);
    set_options(255, false, false);

    set_options(255, false, true);
    let shuffled = theme.next_song(0);
    assert_ne!(shuffled, 0);
    assert!(theme.is_allowed(shuffled));
    set_options(255, false, false);
}

#[test]
fn from_name_matches_case_insensitively_then_by_substring() {
    let _serial = serial();
    let theme = reset();
    let name = CString::new("bigf226m").unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, 0);

    let name = CString::new(text_string(435)).unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, 0);

    let name = CString::new("no such theme").unwrap();
    assert_eq!(unsafe { theme.from_name(name.as_ptr()) }, THEME_NONE);

    assert_eq!(unsafe { theme.from_name(std::ptr::null()) }, THEME_NONE);
}

#[test]
fn scan_sets_each_rows_availability_from_the_file_question() {
    let _serial = serial();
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
    assert_eq!(theme.score(), 1);
}

#[test]
fn set_theme_data_writes_the_three_override_fields() {
    let _serial = serial();
    let mut theme = reset();
    theme.set_theme_data(4, 6, 1234);
    let row = theme_data(4);
    assert!(row.Normal);
    assert_eq!(row.Scenario, 6);
    assert_eq!(row.Owner, 1234);
    set_theme_scenario(4, 0);
    set_theme_owner(4, 0);
}
