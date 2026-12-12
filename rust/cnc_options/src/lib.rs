//! `OptionsClass` from `REDALERT/OPTIONS.CPP` / `OPTIONS.H` -- the Red Alert
//! twin of the options store.
//!
//! Measured: the unit is **385 own live lines**; the `*Class` names it
//! reaches are `CCFileClass`, `HSVClass`, `INIClass`, `OptionsClass` and
//! `PaletteClass`. The extraction carries the shipped `fixed`, `RGBClass`,
//! `HSVClass` and `PaletteClass` bodies verbatim in `optionsstub.h`, so the
//! palette rebuild is the unit's own arithmetic; `optionsstub.cpp` is the C++
//! half of the differential harness.
//!
//! **The fixed defaults and the hotkey table are the whole risk.** In this
//! non-`WIN32` build `Volume` is `fixed(".40")` = 26214 raw, `ScoreVolume`
//! `fixed(".25")` = 16384, the four colour settings are `fixed::_1_2`
//! (32768), GameSpeed/ScrollRate are 3 and the hotkeys are the `KEY.H` values
//! (`OPTIONS.CPP:78-166`). `Adjust_Palette` is the shipped loop: every entry
//! but `CC_MOUSE_COLOR` = 16 is converted RGB→HSV, scaled by brightness,
//! contrast, saturation and tint, then HSV→RGB (`:504-542`).

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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

use std::collections::BTreeMap;
use std::ffi::{c_char, c_void, CStr};
use std::sync::{LazyLock, Mutex};

pub type Fixed = generated::fixed;

/// `DEFINES.H:3220`'s enumerator with `VOC_NONE = -1`.
pub const VOC_BEEP: i32 = 62;

/// `DEFINES.H:3596` and `DEFINES.H:503`.
pub const CC_MOUSE_COLOR: u32 = 16;
pub const CONFIG_FILE_NAME: &str = "REDALERT.INI";

/// `fixed(".40")` and `fixed(".25")` raw bits (`FIXED.CPP:109-160`).
pub const VOLUME_RAW: u32 = 26214;
pub const SCORE_VOLUME_RAW: u32 = 16384;
/// `fixed::_1_2` and `fixed::_1_4` raw bits (`(1 << 16) / 2`, `/ 4`).
pub const FIXED_HALF_RAW: u32 = 32768;
pub const FIXED_QUARTER_RAW: u32 = 16384;

fn fixed_stat(raw: u32) -> Fixed {
    let mut value: Fixed = unsafe { std::mem::zeroed() };
    unsafe {
        std::ptr::copy_nonoverlapping(&raw as *const u32, &mut value as *mut Fixed as *mut u32, 1);
    }
    value
}

/// The stored `fixed::_1_2`.
pub fn fixed_1_2() -> &'static Fixed {
    static CELL: LazyLock<Fixed> = LazyLock::new(|| fixed_stat(FIXED_HALF_RAW));
    &CELL
}

/// The stored `fixed::_1_4`.
pub fn fixed_1_4() -> &'static Fixed {
    static CELL: LazyLock<Fixed> = LazyLock::new(|| fixed_stat(FIXED_QUARTER_RAW));
    &CELL
}

pub fn fixed_from_raw(raw: u32) -> Fixed {
    fixed_stat(raw)
}

pub fn fixed_to_raw(value: &Fixed) -> u32 {
    let mut raw = 0_u32;
    unsafe {
        std::ptr::copy_nonoverlapping(value as *const Fixed as *const u32, &mut raw as *mut u32, 1);
    }
    raw
}

pub fn fixed_from_whole(value: i32) -> Fixed {
    let mut fixed: Fixed = unsafe { std::mem::zeroed() };
    unsafe { generated::fixed::construct_1(&mut fixed, value) };
    fixed
}

pub fn fixed_to_whole(value: &Fixed) -> i32 {
    unsafe { generated::fixed::to_u32(value) as i32 }
}

// ---------------------------------------------------------------------------
// Engine/recorder state.
// ---------------------------------------------------------------------------

#[derive(Default)]
struct State {
    file_available: bool,
    file_text: Vec<u8>,
    file_reads: i32,
    file_writes: i32,
    file_write_len: i32,
    ini_loads: i32,
    ini_saves: i32,
    ini_reads: i32,
    ini_puts: i32,
    ini_ints: BTreeMap<(String, String), i32>,
    ini_fixed: BTreeMap<(String, String), u32>,
    ini_bools: BTreeMap<(String, String), i32>,
    score_vol_calls: i32,
    last_score_vol: i32,
    sound_calls: i32,
    last_sound: i32,
    last_sound_vol: i32,
    palette_sets: i32,
    theme_calls: i32,
    theme_playing: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    file_available: false,
    file_text: Vec::new(),
    file_reads: 0,
    file_writes: 0,
    file_write_len: 0,
    ini_loads: 0,
    ini_saves: 0,
    ini_reads: 0,
    ini_puts: 0,
    ini_ints: BTreeMap::new(),
    ini_fixed: BTreeMap::new(),
    ini_bools: BTreeMap::new(),
    score_vol_calls: 0,
    last_score_vol: 0,
    sound_calls: 0,
    last_sound: 0,
    last_sound_vol: 0,
    palette_sets: 0,
    theme_calls: 0,
    theme_playing: false,
});

static mut SLOW_PALETTE: i32 = 0;

fn cstr(value: *const c_char) -> String {
    if value.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned()
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
#[allow(non_snake_case)]
pub struct OptionsRecord {
    pub ScoreVolCalls: i32,
    pub LastScoreVol: i32,
    pub SoundCalls: i32,
    pub LastSound: i32,
    pub LastSoundVol: i32,
    pub PaletteSets: i32,
    pub FileReads: i32,
    pub FileWrites: i32,
    pub FileWriteLen: i32,
    pub IniLoads: i32,
    pub IniSaves: i32,
    pub IniReads: i32,
    pub IniPuts: i32,
    pub ThemeCalls: i32,
}

pub fn record() -> OptionsRecord {
    let state = STATE.lock().unwrap();
    OptionsRecord {
        ScoreVolCalls: state.score_vol_calls,
        LastScoreVol: state.last_score_vol,
        SoundCalls: state.sound_calls,
        LastSound: state.last_sound,
        LastSoundVol: state.last_sound_vol,
        PaletteSets: state.palette_sets,
        FileReads: state.file_reads,
        FileWrites: state.file_writes,
        FileWriteLen: state.file_write_len,
        IniLoads: state.ini_loads,
        IniSaves: state.ini_saves,
        IniReads: state.ini_reads,
        IniPuts: state.ini_puts,
        ThemeCalls: state.theme_calls,
    }
}

pub fn reset_engine() {
    *STATE.lock().unwrap() = State::default();
    unsafe {
        SLOW_PALETTE = 0;
    }
    set_session_type(generated::GameType_GAME_NORMAL);
}

/// `Session.Type` (`SESSION.H:519`): the word `Save_Settings`'s
/// FIXIT_VERSION_3 guard reads to decide whether `ScoreVolume` is saved
/// (GAME_NORMAL only). The generated static is zero-initialised, which is
/// GAME_NORMAL (0), matching the stub's constructor.
pub fn set_session_type(game_type: generated::GameType) {
    unsafe {
        (*generated::Session_49_get_mut()).Type = game_type;
    }
}

pub fn set_score_vol(volume: i32) {
    let mut state = STATE.lock().unwrap();
    state.score_vol_calls += 1;
    state.last_score_vol = volume;
}

pub fn sound_effect(voc: i32) {
    let mut state = STATE.lock().unwrap();
    state.sound_calls += 1;
    state.last_sound = voc;
}

pub fn sound_effect_volume(voc: i32, volume: i32) {
    let mut state = STATE.lock().unwrap();
    state.sound_calls += 1;
    state.last_sound = voc;
    state.last_sound_vol = volume;
}

pub fn rec_set_palette() {
    STATE.lock().unwrap().palette_sets += 1;
}

pub fn theme_still_playing() -> i32 {
    let mut state = STATE.lock().unwrap();
    state.theme_calls += 1;
    state.theme_playing as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_set_name(_name: *const c_char) {}
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn file_is_available() -> i32 {
    STATE.lock().unwrap().file_available as i32
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_read(buffer: *mut c_void, size: i32) -> i32 {
    let mut state = STATE.lock().unwrap();
    state.file_reads += 1;
    let text = state.file_text.clone();
    let count = text.len().min(size.max(0) as usize);
    if !buffer.is_null() {
        let out = buffer as *mut u8;
        std::ptr::copy_nonoverlapping(text.as_ptr(), out, count);
        if count < size.max(0) as usize {
            *out.add(count) = 0;
        }
    }
    count as i32
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_write(buffer: *mut c_void, size: i32) -> i32 {
    let mut state = STATE.lock().unwrap();
    state.file_writes += 1;
    state.file_write_len = size;
    if !buffer.is_null() && size > 0 {
        let bytes = std::slice::from_raw_parts(buffer as *const u8, size as usize);
        state.file_text = bytes.to_vec();
    }
    size
}
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn file_close() {}

pub fn ini_load() -> i32 {
    let mut state = STATE.lock().unwrap();
    state.ini_loads += 1;
    1
}
pub fn ini_save() -> i32 {
    let mut state = STATE.lock().unwrap();
    state.ini_saves += 1;
    1
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_get_int(section: *const c_char, entry: *const c_char, def: i32) -> i32 {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_reads += 1;
    state.ini_ints.get(&key).copied().unwrap_or(def)
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_get_fixed_bits(section: *const c_char, entry: *const c_char, def: u32) -> u32 {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_reads += 1;
    state.ini_fixed.get(&key).copied().unwrap_or(def)
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_get_bool(section: *const c_char, entry: *const c_char, def: i32) -> i32 {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_reads += 1;
    state.ini_bools.get(&key).copied().unwrap_or(def)
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_put_int(section: *const c_char, entry: *const c_char, value: i32) {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_puts += 1;
    state.ini_ints.insert(key, value);
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_put_fixed(section: *const c_char, entry: *const c_char, value: u32) {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_puts += 1;
    state.ini_fixed.insert(key, value);
}
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_put_bool(section: *const c_char, entry: *const c_char, value: i32) {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_puts += 1;
    state.ini_bools.insert(key, value);
}

/// # Safety
/// The returned reference aliases the shipped `SlowPalette` global.
pub fn slow_palette_mut() -> &'static mut i32 {
    unsafe { &mut *std::ptr::addr_of_mut!(SLOW_PALETTE) }
}
pub fn slow_palette() -> i32 {
    unsafe { SLOW_PALETTE }
}
pub fn set_slow_palette(value: i32) {
    unsafe {
        SLOW_PALETTE = value;
    }
}

// ---------------------------------------------------------------------------
// Typed API.
// ---------------------------------------------------------------------------

pub struct Options {
    raw: generated::OptionsClass,
}

impl Options {
    /// `OPTIONS.CPP:78-166`.
    pub fn new() -> Self {
        let mut raw: generated::OptionsClass = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::default_constructor(&mut raw) };
        Self { raw }
    }

    pub fn game_speed(&self) -> u32 {
        self.raw.GameSpeed
    }
    pub fn scroll_rate(&self) -> i32 {
        self.raw.ScrollRate
    }
    pub fn volume_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.Volume)
    }
    pub fn score_volume_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.ScoreVolume)
    }
    pub fn multi_score_volume_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.MultiScoreVolume)
    }
    pub fn brightness_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.Brightness)
    }
    pub fn saturation_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.Saturation)
    }
    pub fn contrast_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.Contrast)
    }
    pub fn tint_raw(&self) -> u32 {
        fixed_to_raw(&self.raw.Tint)
    }
    pub fn auto_scroll(&self) -> bool {
        self.raw.get_AutoScroll() != 0
    }
    pub fn is_score_repeat(&self) -> bool {
        self.raw.get_IsScoreRepeat() != 0
    }
    pub fn is_score_shuffle(&self) -> bool {
        self.raw.get_IsScoreShuffle() != 0
    }
    pub fn is_palette_scroll(&self) -> bool {
        self.raw.get_IsPaletteScroll() != 0
    }
    pub fn key_force_move1(&self) -> u32 {
        self.raw.KeyForceMove1
    }
    pub fn key_team10(&self) -> u32 {
        self.raw.KeyTeam10
    }

    pub fn set_brightness_raw(&mut self, raw: u32) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Brightness(&mut self.raw, &mut value) }
    }
    pub fn set_contrast_raw(&mut self, raw: u32) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Contrast(&mut self.raw, &mut value) }
    }
    pub fn set_saturation_raw(&mut self, raw: u32) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Saturation(&mut self.raw, &mut value) }
    }
    pub fn set_tint_raw(&mut self, raw: u32) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Tint(&mut self.raw, &mut value) }
    }
    pub fn set_sound_volume_raw(&mut self, raw: u32, feedback: bool) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Sound_Volume(&mut self.raw, &mut value, feedback) }
    }
    pub fn set_score_volume_raw(&mut self, raw: u32, feedback: bool) {
        let mut value = fixed_stat(raw);
        unsafe { generated::OptionsClass::Set_Score_Volume(&mut self.raw, &mut value, feedback) }
    }

    pub fn get_brightness_raw(&self) -> u32 {
        let mut value: Fixed = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::Get_Brightness(&self.raw, &mut value) };
        fixed_to_raw(&value)
    }
    pub fn get_saturation_raw(&self) -> u32 {
        let mut value: Fixed = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::Get_Saturation(&self.raw, &mut value) };
        fixed_to_raw(&value)
    }
    pub fn get_contrast_raw(&self) -> u32 {
        let mut value: Fixed = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::Get_Contrast(&self.raw, &mut value) };
        fixed_to_raw(&value)
    }
    pub fn get_tint_raw(&self) -> u32 {
        let mut value: Fixed = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::Get_Tint(&self.raw, &mut value) };
        fixed_to_raw(&value)
    }

    pub fn one_time(&mut self) {
        unsafe { generated::OptionsClass::One_Time(&mut self.raw) }
    }
    pub fn set_shuffle(&mut self, on: i32) {
        unsafe { generated::OptionsClass::Set_Shuffle(&mut self.raw, on) }
    }
    pub fn set_repeat(&mut self, on: i32) {
        unsafe { generated::OptionsClass::Set_Repeat(&mut self.raw, on) }
    }
    pub fn load_settings(&mut self) {
        unsafe { generated::OptionsClass::Load_Settings(&mut self.raw) }
    }
    pub fn save_settings(&mut self) {
        unsafe { generated::OptionsClass::Save_Settings(&mut self.raw) }
    }
    pub fn set(&mut self) {
        unsafe { generated::OptionsClass::Set(&mut self.raw) }
    }
    pub fn fixup_palette(&self) {
        unsafe { generated::OptionsClass::Fixup_Palette(&self.raw) }
    }
    pub fn normalize_delay(&self, delay: i32) -> i32 {
        unsafe { generated::OptionsClass::Normalize_Delay(&self.raw, delay) }
    }
    pub fn normalize_volume(&self, volume: i32) -> i32 {
        unsafe { generated::OptionsClass::Normalize_Volume(&self.raw, volume) }
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// The harness script.
// ---------------------------------------------------------------------------

pub fn set_file_available(on: bool) {
    STATE.lock().unwrap().file_available = on;
}
pub fn set_file_text(text: &str) {
    STATE.lock().unwrap().file_text = text.as_bytes().to_vec();
}
pub fn set_theme_playing(on: bool) {
    STATE.lock().unwrap().theme_playing = on;
}
pub fn set_ini_int(section: &str, entry: &str, value: i32) {
    STATE
        .lock()
        .unwrap()
        .ini_ints
        .insert((section.into(), entry.into()), value);
}
pub fn set_ini_fixed_raw(section: &str, entry: &str, value: u32) {
    STATE
        .lock()
        .unwrap()
        .ini_fixed
        .insert((section.into(), entry.into()), value);
}
pub fn set_ini_bool(section: &str, entry: &str, value: i32) {
    STATE
        .lock()
        .unwrap()
        .ini_bools
        .insert((section.into(), entry.into()), value);
}
pub fn ini_lookup_int(section: &str, entry: &str) -> i32 {
    *STATE
        .lock()
        .unwrap()
        .ini_ints
        .get(&(section.into(), entry.into()))
        .unwrap_or(&-1)
}
pub fn ini_lookup_fixed_raw(section: &str, entry: &str) -> u32 {
    *STATE
        .lock()
        .unwrap()
        .ini_fixed
        .get(&(section.into(), entry.into()))
        .unwrap_or(&0xFFFF_FFFF)
}
pub fn ini_lookup_bool(section: &str, entry: &str) -> i32 {
    *STATE
        .lock()
        .unwrap()
        .ini_bools
        .get(&(section.into(), entry.into()))
        .unwrap_or(&-1)
}

// ---------------------------------------------------------------------------
// C ABI for the harness.
// ---------------------------------------------------------------------------

/// `sizeof(OptionsClass)` on the Rust side.
///
/// `OPTIONS.H:91-94`'s four flags share one packed `Bits: u32` word, so the
/// Rust struct must match the C++ `sizeof(OptionsClass)` exactly. The
/// harness compares the two; a translator regression that gave each flag
/// its own `u32` would inflate the struct by 12 bytes and shift every
/// `Key*` hotkey field off its shipped offset.
#[no_mangle]
pub extern "C" fn cnc_options_struct_size() -> usize {
    std::mem::size_of::<generated::OptionsClass>()
}

/// Byte offset of a named `OptionsClass` field on the Rust side.
///
/// The harness uses this to pin the field offsets that the packed bitfield
/// word affects: `KeyForceMove1` is the first member after the flags, so its
/// offset proves the four flags did not inflate the struct.
#[no_mangle]
pub extern "C" fn cnc_options_field_offset(field: i32) -> usize {
    use generated::OptionsClass;
    match field {
        0 => std::mem::offset_of!(OptionsClass, GameSpeed),
        1 => std::mem::offset_of!(OptionsClass, ScrollRate),
        2 => std::mem::offset_of!(OptionsClass, Volume),
        3 => std::mem::offset_of!(OptionsClass, ScoreVolume),
        4 => std::mem::offset_of!(OptionsClass, MultiScoreVolume),
        5 => std::mem::offset_of!(OptionsClass, Brightness),
        6 => std::mem::offset_of!(OptionsClass, Tint),
        7 => std::mem::offset_of!(OptionsClass, Saturation),
        8 => std::mem::offset_of!(OptionsClass, Contrast),
        9 => std::mem::offset_of!(OptionsClass, Bits),
        10 => std::mem::offset_of!(OptionsClass, KeyForceMove1),
        11 => std::mem::offset_of!(OptionsClass, KeyPrevious),
        12 => std::mem::offset_of!(OptionsClass, KeyBookmark1),
        _ => usize::MAX,
    }
}

#[no_mangle]
pub extern "C" fn cnc_options_create() -> *mut Options {
    Box::into_raw(Box::new(Options::new()))
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_destroy(options: *mut Options) {
    if !options.is_null() {
        drop(Box::from_raw(options));
    }
}
#[no_mangle]
pub extern "C" fn cnc_options_record() -> OptionsRecord {
    record()
}
#[no_mangle]
pub extern "C" fn cnc_options_reset_engine() {
    reset_engine()
}
#[no_mangle]
pub extern "C" fn cnc_options_set_session_type(game_type: i32) {
    set_session_type(game_type as generated::GameType)
}
#[no_mangle]
pub extern "C" fn cnc_options_set_file_available(on: i32) {
    set_file_available(on != 0)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_set_file_text(text: *const c_char) {
    set_file_text(&cstr(text))
}
#[no_mangle]
pub extern "C" fn cnc_options_set_theme_playing(on: i32) {
    set_theme_playing(on != 0)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_set_ini_int(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
) {
    set_ini_int(&cstr(section), &cstr(entry), value)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_set_ini_fixed(
    section: *const c_char,
    entry: *const c_char,
    value: u32,
) {
    set_ini_fixed_raw(&cstr(section), &cstr(entry), value)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_set_ini_bool(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
) {
    set_ini_bool(&cstr(section), &cstr(entry), value)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_ini_get_int(
    section: *const c_char,
    entry: *const c_char,
) -> i32 {
    ini_lookup_int(&cstr(section), &cstr(entry))
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_ini_get_fixed(
    section: *const c_char,
    entry: *const c_char,
) -> u32 {
    ini_lookup_fixed_raw(&cstr(section), &cstr(entry))
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_options_ini_get_bool(
    section: *const c_char,
    entry: *const c_char,
) -> i32 {
    ini_lookup_bool(&cstr(section), &cstr(entry))
}
#[no_mangle]
pub extern "C" fn cnc_options_slow_palette() -> i32 {
    slow_palette()
}

macro_rules! getter {
    ($name:ident, $method:ident, $ty:ty) => {
        /// # Safety
        /// `options` must be a live pointer from `cnc_options_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(options: *mut Options) -> $ty {
            (*options).$method()
        }
    };
}
getter!(cnc_options_game_speed, game_speed, u32);
getter!(cnc_options_scroll_rate, scroll_rate, i32);
getter!(cnc_options_volume, volume_raw, u32);
getter!(cnc_options_score_volume, score_volume_raw, u32);
getter!(cnc_options_multi_score_volume, multi_score_volume_raw, u32);
getter!(cnc_options_brightness, brightness_raw, u32);
getter!(cnc_options_saturation, saturation_raw, u32);
getter!(cnc_options_contrast, contrast_raw, u32);
getter!(cnc_options_tint, tint_raw, u32);
getter!(cnc_options_get_brightness, get_brightness_raw, u32);
getter!(cnc_options_get_saturation, get_saturation_raw, u32);
getter!(cnc_options_get_contrast, get_contrast_raw, u32);
getter!(cnc_options_get_tint, get_tint_raw, u32);
getter!(cnc_options_key_force_move1, key_force_move1, u32);
getter!(cnc_options_key_team10, key_team10, u32);

macro_rules! bool_getter {
    ($name:ident, $method:ident) => {
        /// # Safety
        /// `options` must be a live pointer from `cnc_options_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(options: *mut Options) -> i32 {
            (*options).$method() as i32
        }
    };
}
bool_getter!(cnc_options_auto_scroll, auto_scroll);
bool_getter!(cnc_options_is_score_repeat, is_score_repeat);
bool_getter!(cnc_options_is_score_shuffle, is_score_shuffle);
bool_getter!(cnc_options_is_palette_scroll, is_palette_scroll);

macro_rules! setter_raw {
    ($name:ident, $method:ident) => {
        /// # Safety
        /// `options` must be a live pointer from `cnc_options_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(options: *mut Options, raw: u32) {
            (*options).$method(raw)
        }
    };
}
setter_raw!(cnc_options_set_brightness, set_brightness_raw);
setter_raw!(cnc_options_set_contrast, set_contrast_raw);
setter_raw!(cnc_options_set_saturation, set_saturation_raw);
setter_raw!(cnc_options_set_tint, set_tint_raw);

/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_set_sound_volume(
    options: *mut Options,
    raw: u32,
    feedback: i32,
) {
    (*options).set_sound_volume_raw(raw, feedback != 0)
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_set_score_volume(
    options: *mut Options,
    raw: u32,
    feedback: i32,
) {
    (*options).set_score_volume_raw(raw, feedback != 0)
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_load(options: *mut Options) {
    (*options).load_settings()
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_save(options: *mut Options) {
    (*options).save_settings()
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_set(options: *mut Options) {
    (*options).set()
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_one_time(options: *mut Options) {
    (*options).one_time()
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_fixup_palette(options: *mut Options) {
    (*options).fixup_palette()
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_normalize_delay(options: *mut Options, delay: i32) -> i32 {
    (*options).normalize_delay(delay)
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_normalize_volume(options: *mut Options, volume: i32) -> i32 {
    (*options).normalize_volume(volume)
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_set_repeat(options: *mut Options, on: i32) {
    (*options).set_repeat(on)
}
/// # Safety
/// `options` must be a live pointer from `cnc_options_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_set_shuffle(options: *mut Options, on: i32) {
    (*options).set_shuffle(on)
}

impl PartialEq for generated::fixed {
    fn eq(&self, other: &Self) -> bool {
        fixed_to_raw(self) == fixed_to_raw(other)
    }
}

impl PartialOrd for generated::fixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        fixed_to_raw(self).partial_cmp(&fixed_to_raw(other))
    }
}

#[allow(clippy::non_canonical_clone_impl)]
impl Clone for generated::fixed {
    fn clone(&self) -> Self {
        fixed_stat(fixed_to_raw(self))
    }
}

impl Copy for generated::fixed {}
