//! `ThemeClass` from `TIBERIANDAWN/THEME.CPP` / `THEME.H` -- the Tiberian Dawn
//! score engine.
//!
//! `THEME.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **185 own live lines**, and its only
//! `*Class` is `ThemeClass`. The 37-row score table, the constructor and the
//! thirteen out-of-line members are the module; everything else is the closure
//! in `cpp/extracted/theme_td/themestub.h`.
//!
//! **The table and the arithmetic are the module.** `Next_Song` recurses from
//! `THEME_NONE`, advances sequentially or shuffles, skipping themes
//! `Is_Allowed` rejects; `Is_Allowed` checks availability, the normal flag,
//! and the variation/scenario/Jurassic gates. `Theme_File_Name` prefers a
//! `.VAR` file when `Special.IsVariation` is set and the file exists, else
//! `.AUD`; `Play_Song` streams at `0xFF`, `Scan` asks whether each file
//! exists, and `From_Name` compares with `stricmp` then `strstr`.
//!
//! The audio, the score-file question and the option/play state are not this
//! unit's arithmetic. They are routed onto the recorders and inputs below, so
//! the differential harness observes every shipped argument without a sound
//! card or a disk.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

pub use cnc_support::{libcshim, postfix};

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, CStr};

/// The 37 shipped table rows.
pub const THEME_COUNT: i32 = 37;
pub const THEME_LAST: i32 = 32;
pub const THEME_FIRST: i32 = 0;
pub const THEME_PICK_ANOTHER: i32 = -2;
pub const THEME_NONE: i32 = -1;

/// `TIMER_SECOND` (`DEFINES.H:2149`).
pub const TIMER_SECOND: i32 = 60;

/// `GAME_NORMAL` (`DEFINES.H`).
pub const GAME_NORMAL: i32 = 0;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/theme_td/themestub.cpp`; the harness compares
/// them field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct ThemeRecord {
    pub FileCalls: i32,
    pub FileAvailable: i32,
    pub FileName: [u8; 64],

    pub StreamCalls: i32,
    pub StreamName: [u8; 64],
    pub StreamVolume: i32,

    pub Callbacks: i32,
    pub StopCalls: i32,
    pub StopHandle: i32,
    pub StatusCalls: i32,
    pub StatusResult: i32,
    pub FadeCalls: i32,
    pub FadeHandle: i32,
    pub FadeTicks: i32,
}

impl Default for ThemeRecord {
    fn default() -> Self {
        Self {
            FileCalls: 0,
            FileAvailable: 1,
            FileName: [0; 64],
            StreamCalls: 0,
            StreamName: [0; 64],
            StreamVolume: 0,
            Callbacks: 0,
            StopCalls: 0,
            StopHandle: 0,
            StatusCalls: 0,
            StatusResult: 1,
            FadeCalls: 0,
            FadeHandle: 0,
            FadeTicks: 0,
        }
    }
}

static mut RECORD: ThemeRecord = ThemeRecord {
    FileCalls: 0,
    FileAvailable: 1,
    FileName: [0; 64],
    StreamCalls: 0,
    StreamName: [0; 64],
    StreamVolume: 0,
    Callbacks: 0,
    StopCalls: 0,
    StopHandle: 0,
    StatusCalls: 0,
    StatusResult: 1,
    FadeCalls: 0,
    FadeHandle: 0,
    FadeTicks: 0,
};

static mut OPTIONS: generated::GameOptionsClass = generated::GameOptionsClass {
    ScoreVolume: 255,
    IsScoreRepeat: 0,
    IsScoreShuffle: 0,
};
static mut SCORES_PRESENT: bool = true;
static mut SAMPLE_TYPE: i32 = 1;
static mut DEBUG_QUIET: bool = false;
static mut SPECIAL: generated::SpecialClass = generated::SpecialClass {
    IsVariation: false,
    IsJurassic: false,
};
static mut SCENARIO: u32 = 1;
static mut GAME_TO_PLAY: i32 = 0;

pub fn reset_record() {
    unsafe {
        RECORD = ThemeRecord::default();
    }
}

pub fn record() -> ThemeRecord {
    unsafe { RECORD }
}

pub fn options() -> *const generated::GameOptionsClass {
    &raw const OPTIONS
}

pub fn scores_present() -> bool {
    unsafe { SCORES_PRESENT }
}

pub fn sample_type() -> i32 {
    unsafe { SAMPLE_TYPE }
}

pub fn debug_quiet() -> bool {
    unsafe { DEBUG_QUIET }
}

pub fn special() -> *const generated::SpecialClass {
    &raw const SPECIAL
}

pub fn scenario() -> u32 {
    unsafe { SCENARIO }
}

pub fn game_to_play() -> i32 {
    unsafe { GAME_TO_PLAY }
}

pub fn set_options(score_volume: i32, repeat: bool, shuffle: bool) {
    unsafe {
        OPTIONS.ScoreVolume = score_volume as u8;
        OPTIONS.IsScoreRepeat = repeat as u32;
        OPTIONS.IsScoreShuffle = shuffle as u32;
    }
}

pub fn set_audio(scores_present: bool, sample_type: i32, debug_quiet: bool, status_result: i32) {
    unsafe {
        SCORES_PRESENT = scores_present;
        SAMPLE_TYPE = sample_type;
        DEBUG_QUIET = debug_quiet;
        RECORD.StatusResult = status_result;
    }
}

pub fn set_special(variation: bool, jurassic: bool) {
    unsafe {
        SPECIAL.IsVariation = variation;
        SPECIAL.IsJurassic = jurassic;
    }
}

pub fn set_scenario(game_type: i32, scenario: i32) {
    unsafe {
        GAME_TO_PLAY = game_type;
        SCENARIO = scenario as u32;
    }
}

pub fn set_file_available(available: bool) {
    unsafe {
        RECORD.FileAvailable = available as i32;
    }
}

fn copy_name(dest: &mut [u8; 64], source: *const c_char) {
    dest.fill(0);
    if source.is_null() {
        return;
    }
    let bytes = unsafe { CStr::from_ptr(source) }.to_bytes();
    let n = bytes.len().min(63);
    dest[..n].copy_from_slice(&bytes[..n]);
}

pub(crate) fn rec_file_available(filename: *const c_char) -> bool {
    unsafe {
        RECORD.FileCalls += 1;
        copy_name(&mut *std::ptr::addr_of_mut!(RECORD.FileName), filename);
        RECORD.FileAvailable != 0
    }
}

pub(crate) fn rec_stream(filename: *const c_char, volume: i32, _real_time_start: bool) -> i32 {
    unsafe {
        RECORD.StreamCalls += 1;
        copy_name(&mut *std::ptr::addr_of_mut!(RECORD.StreamName), filename);
        RECORD.StreamVolume = volume;
        1
    }
}

pub(crate) fn rec_sound_callback() {
    unsafe {
        RECORD.Callbacks += 1;
    }
}

pub(crate) fn rec_stop(handle: i32) {
    unsafe {
        RECORD.StopCalls += 1;
        RECORD.StopHandle = handle;
    }
}

pub(crate) fn sample_status(handle: i32) -> i32 {
    let _ = handle;
    unsafe {
        RECORD.StatusCalls += 1;
        RECORD.StatusResult
    }
}

pub(crate) fn rec_fade(handle: i32, ticks: i32) {
    unsafe {
        RECORD.FadeCalls += 1;
        RECORD.FadeHandle = handle;
        RECORD.FadeTicks = ticks;
    }
}

/// `Text_String`'s deterministic table (the stub's `"text <id>"` form).
pub fn text_string(id: i32) -> String {
    let pointer = unsafe { generated::Text_String_13(id) };
    unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

/// One shipped table row.
pub fn theme_data(index: i32) -> generated::ThemeClass_ThemeControl {
    unsafe { generated::_themes_18_get_mut()[index as usize] }
}

pub fn set_theme_available(index: i32, value: bool) {
    unsafe {
        generated::_themes_18_get_mut()[index as usize].Available = value;
    }
}

pub fn set_theme_normal(index: i32, value: bool) {
    unsafe {
        generated::_themes_18_get_mut()[index as usize].Normal = value;
    }
}

pub fn set_theme_repeat(index: i32, value: bool) {
    unsafe {
        generated::_themes_18_get_mut()[index as usize].Repeat = value;
    }
}

pub fn set_theme_scenario(index: i32, value: i32) {
    unsafe {
        generated::_themes_18_get_mut()[index as usize].Scenario = value;
    }
}

pub fn set_theme_variation(index: i32, value: bool) {
    unsafe {
        generated::_themes_18_get_mut()[index as usize].Variation = value;
    }
}

/// Restore every row's mutable fields to the shipped `_themes` initializer
/// (`THEME.CPP:56-96`): Scenario/Normal/Variation/Repeat per row, Available
/// true. Name/Fullname/Duration have no setters and are left untouched.
/// Test/harness shim: the shipped code never resets the table, but the
/// parity tests mutate rows through the setters above and `Scan`, and a
/// polluted table (e.g. every row unavailable) makes the shipped
/// `Next_Song` do-while spin forever.
pub fn reset_theme_table_to_shipped() {
    // (Scenario, Normal, Variation, Repeat) per row, `THEME.CPP:56-96`.
    const SHIPPED: [(i32, bool, bool, bool); 37] = [
        (0, false, false, false),
        (0, false, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (0, true, false, false),
        (4, true, false, false),
        (5, true, false, false),
        (6, true, false, false),
        (7, true, false, false),
        (0, true, true, false),
        (12, true, false, false),
        (11, false, false, false),
        (10, true, false, false),
        (1, true, false, false),
        (1, true, false, false),
        (9, true, false, false),
        (8, true, false, false),
        (7, true, false, false),
        (0, true, false, false),
        (2, true, false, false),
        (3, true, false, false),
        (4, true, false, false),
        (12, false, true, false),
        (5, false, true, false),
        (0, true, false, false),
        (6, true, true, false),
        (0, true, false, false),
        (13, false, true, false),
        (6, false, false, false),
        (0, false, true, true),
        (0, false, false, true),
        (0, false, false, true),
    ];
    unsafe {
        let themes = generated::_themes_18_get_mut();
        for (row, &(scenario, normal, variation, repeat)) in themes.iter_mut().zip(SHIPPED.iter()) {
            row.Scenario = scenario;
            row.Normal = normal;
            row.Variation = variation;
            row.Repeat = repeat;
            row.Available = true;
        }
    }
}

/// The score engine: the three shipped fields and the shipped members.
pub struct Theme {
    raw: generated::ThemeClass,
}

impl Theme {
    /// `ThemeClass::ThemeClass(void)` (`THEME.CPP:138-143`).
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::ThemeClass::construct(&mut raw) };
        Self { raw }
    }

    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn from_name(&mut self, name: *const c_char) -> i32 {
        unsafe { generated::ThemeClass::From_Name(&mut self.raw, name) as i32 }
    }

    pub fn next_song(&mut self, index: i32) -> i32 {
        unsafe { generated::ThemeClass::Next_Song(&mut self.raw, index as c_char) as i32 }
    }

    pub fn what_is_playing(&mut self) -> i32 {
        unsafe { generated::ThemeClass::What_Is_Playing(&mut self.raw) as i32 }
    }

    pub fn is_allowed(&self, index: i32) -> bool {
        unsafe { generated::ThemeClass::Is_Allowed(&self.raw, index as c_char) }
    }

    pub fn base_name(&self, index: i32) -> *const c_char {
        unsafe { generated::ThemeClass::Base_Name(&self.raw, index as c_char) }
    }

    pub fn full_name(&self, index: i32) -> *const c_char {
        unsafe { generated::ThemeClass::Full_Name(&self.raw, index as c_char) }
    }

    pub fn max_themes(&mut self) -> i32 {
        unsafe { generated::ThemeClass::Max_Themes(&mut self.raw) }
    }

    pub fn play_song(&mut self, index: i32) -> i32 {
        unsafe { generated::ThemeClass::Play_Song(&mut self.raw, index as c_char) }
    }

    pub fn still_playing(&mut self) -> i32 {
        unsafe { generated::ThemeClass::Still_Playing(&mut self.raw) }
    }

    pub fn track_length(&mut self, index: i32) -> i32 {
        unsafe { generated::ThemeClass::Track_Length(&mut self.raw, index as c_char) }
    }

    pub fn scan() {
        unsafe { generated::ThemeClass::Scan() }
    }

    pub fn ai(&mut self) {
        unsafe { generated::ThemeClass::AI(&mut self.raw) }
    }

    pub fn fade_out(&mut self) {
        unsafe { generated::ThemeClass::Fade_Out(&mut self.raw) }
    }

    pub fn queue_song(&mut self, index: i32) {
        unsafe { generated::ThemeClass::Queue_Song(&mut self.raw, index as c_char) }
    }

    pub fn stop(&mut self) {
        unsafe { generated::ThemeClass::Stop(&mut self.raw) }
    }

    pub fn current(&self) -> i32 {
        self.raw.Current
    }

    pub fn set_current(&mut self, value: i32) {
        self.raw.Current = value;
    }

    pub fn score(&self) -> i32 {
        self.raw.Score as i32
    }

    pub fn pending(&self) -> i32 {
        self.raw.Pending as i32
    }

    pub fn set_score(&mut self, value: i32) {
        self.raw.Score = value as c_char;
    }

    pub fn set_pending(&mut self, value: i32) {
        self.raw.Pending = value as c_char;
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_theme_td_create() -> *mut Theme {
    Box::into_raw(Box::new(Theme::new()))
}

/// # Safety
/// `theme` must come from `cnc_theme_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_destroy(theme: *mut Theme) {
    if !theme.is_null() {
        drop(Box::from_raw(theme));
    }
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_ai(theme: *mut Theme) {
    if !theme.is_null() {
        (*theme).ai();
    }
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_next_song(theme: *mut Theme, index: i32) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).next_song(index)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_play_song(theme: *mut Theme, index: i32) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).play_song(index)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_queue_song(theme: *mut Theme, index: i32) {
    if !theme.is_null() {
        (*theme).queue_song(index);
    }
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_stop(theme: *mut Theme) {
    if !theme.is_null() {
        (*theme).stop();
    }
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_still_playing(theme: *mut Theme) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).still_playing()
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_is_allowed(theme: *const Theme, index: i32) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).is_allowed(index) as i32
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_base_name(theme: *const Theme, index: i32) -> *const c_char {
    if theme.is_null() {
        return std::ptr::null();
    }
    (*theme).base_name(index)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_full_name(theme: *const Theme, index: i32) -> *const c_char {
    if theme.is_null() {
        return std::ptr::null();
    }
    (*theme).full_name(index)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_from_name(theme: *mut Theme, name: *const c_char) -> i32 {
    if theme.is_null() {
        return THEME_NONE;
    }
    (*theme).from_name(name)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_track_length(theme: *mut Theme, index: i32) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).track_length(index)
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_max_themes(theme: *mut Theme) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).max_themes()
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_scan() {
    Theme::scan();
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_get_current(theme: *const Theme) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).current()
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_get_score(theme: *const Theme) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).score()
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_get_pending(theme: *const Theme) -> i32 {
    if theme.is_null() {
        return 0;
    }
    (*theme).pending()
}

/// # Safety
/// `theme` must be a live pointer from `cnc_theme_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_theme_td_set_current(theme: *mut Theme, value: i32) {
    if !theme.is_null() {
        (*theme).set_current(value);
    }
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_set_options(score_volume: i32, repeat: i32, shuffle: i32) {
    set_options(score_volume, repeat != 0, shuffle != 0);
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_set_audio(
    scores_present: i32,
    sample_type: i32,
    debug_quiet: i32,
    status_result: i32,
) {
    set_audio(
        scores_present != 0,
        sample_type,
        debug_quiet != 0,
        status_result,
    );
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_set_special(variation: i32, jurassic: i32) {
    set_special(variation != 0, jurassic != 0);
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_set_scenario(game_type: i32, scenario: i32) {
    set_scenario(game_type, scenario);
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_set_file_available(available: i32) {
    set_file_available(available != 0);
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_record() -> *const ThemeRecord {
    &raw const RECORD
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_duration(index: i32) -> i32 {
    theme_data(index).Duration
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_fullname_id(index: i32) -> i32 {
    theme_data(index).Fullname
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_name(index: i32) -> *const c_char {
    theme_data(index).Name
}

#[no_mangle]
pub extern "C" fn cnc_theme_td_available(index: i32) -> i32 {
    theme_data(index).Available as i32
}
