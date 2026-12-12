//! `OptionsClass` from `TIBERIANDAWN/OPTIONS.CPP` / `OPTIONS.H` -- the
//! Tiberian Dawn twin of the options store.
//!
//! `OPTIONS.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **239 own live lines**, and the
//! `*Class` names it reaches are `CCFileClass` (the INI staging file) and
//! `OptionsClass` (the module). The engine closure is recorded, not run:
//! `optionsstub.h` carries the two COORDA.ASM conversions verbatim
//! (`Cardinal_To_Fixed`, `Fixed_To_Cardinal`), the `Bound` clamp, the
//! `TIMER_SECOND`/`TICKS_PER_SECOND` pair and the `SpecialClass` bits
//! `Load_Settings` sets; `optionsstub.cpp` is the C++ half of the
//! differential harness.
//!
//! **The defaults and the INI keys are the whole risk.** GameSpeed and
//! ScrollRate are `60 / 15` = 4, Volume 0xE0, ScoreVolume 0x90, the four
//! colour settings 0x80 (`OPTIONS.CPP:78-100`); the load defaults are
//! GameSpeed 4, ScrollRate 4, Volume 0xA0, ScoreVolume 0xFF (`:518-532`); the
//! pass phrases are hashed by `Obfuscate` (`INIT.CPP:2896`, recorded here,
//! since it is not this unit's arithmetic).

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
use std::sync::Mutex;

/// `DEFINES.H:2146,2149`.
pub const TICKS_PER_SECOND: u32 = 15;
pub const TIMER_SECOND: u32 = 60;

/// The shipped constructor defaults (`OPTIONS.CPP:78-100`).
pub const DEFAULT_GAME_SPEED: u32 = TIMER_SECOND / TICKS_PER_SECOND;
pub const DEFAULT_VOLUME: u8 = 0xE0;
pub const DEFAULT_SCORE_VOLUME: u8 = 0x90;
pub const DEFAULT_COLOR: u8 = 0x80;

/// `DEFINES.H:138-149`.
pub const PARM_TRUENAME: i64 = 0xB1A34435;
pub const PARM_6PLAYER: i64 = 0x9CAFC93B;
pub const PARM_3POINT: i64 = 0x03552894;
pub const PARM_SCORE: i64 = 0x7FDE2C33;
pub const PARM_COMBAT: i64 = 0xDC57C4B2;
pub const PARM_TREETARGET: i64 = 0x00AB6BEF;
pub const PARM_BIB: i64 = 0xF7867BF0;
pub const PARM_MCV: i64 = 0x104DF10F;
pub const PARM_HELIPAD: i64 = 0x53EBECBC;
pub const PARM_IQ: i64 = 0x9E3881B8;
pub const PARM_SQUISH: i64 = 0x4EA2FBDF;
pub const PARM_HUMAN: i64 = 0xACB58F61;
pub const PARM_SCROLLING: i64 = 0xC084AE82;

/// `SOUND.H`: the volume feedback effect.
pub const VOC_BLEEPY3: i32 = 5;

// ---------------------------------------------------------------------------
// The engine state the unit reads and writes.
// ---------------------------------------------------------------------------

static mut SHAPE_BUFFER: [u8; 4096] = [0; 4096];
static SHAPE_BUFFER_SIZE: i32 = 4096;
static mut ORIGINAL_PALETTE: [u8; 768] = [0; 768];
static mut GAME_PALETTE: [u8; 768] = [0; 768];

pub fn shape_buffer_ptr() -> *mut c_char {
    unsafe { (*std::ptr::addr_of_mut!(SHAPE_BUFFER)).as_mut_ptr() as *mut c_char }
}

pub fn shape_buffer_size() -> i32 {
    SHAPE_BUFFER_SIZE
}

pub fn original_palette_ptr() -> *mut c_void {
    unsafe { (*std::ptr::addr_of_mut!(ORIGINAL_PALETTE)).as_mut_ptr() as *mut c_void }
}

pub fn game_palette_ptr() -> *mut c_void {
    unsafe { (*std::ptr::addr_of_mut!(GAME_PALETTE)).as_mut_ptr() as *mut c_void }
}

#[derive(Default)]
struct State {
    file_available: bool,
    file_name: String,
    file_text: Vec<u8>,
    file_reads: i32,
    file_writes: i32,
    file_write_len: i32,
    ini_ints: BTreeMap<(String, String), i64>,
    ini_strings: BTreeMap<(String, String), String>,
    ini_reads: i32,
    ini_writes: i32,
    obfuscate: BTreeMap<String, i64>,
    obfuscate_calls: i32,
    last_obfuscate: i64,
    score_vol_calls: i32,
    last_score_vol: i32,
    sound_calls: i32,
    last_sound: i32,
    palette_sets: i32,
    in_main_loop: i32,
}

static STATE: Mutex<State> = Mutex::new(State {
    file_available: false,
    file_name: String::new(),
    file_text: Vec::new(),
    file_reads: 0,
    file_writes: 0,
    file_write_len: 0,
    ini_ints: BTreeMap::new(),
    ini_strings: BTreeMap::new(),
    ini_reads: 0,
    ini_writes: 0,
    obfuscate: BTreeMap::new(),
    obfuscate_calls: 0,
    last_obfuscate: 0,
    score_vol_calls: 0,
    last_score_vol: 0,
    sound_calls: 0,
    last_sound: 0,
    palette_sets: 0,
    in_main_loop: 0,
});

fn cstr(value: *const c_char) -> String {
    if value.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned()
}

/// The state shared with the harness.
#[repr(C)]
#[derive(Clone, Copy, Default)]
#[allow(non_snake_case)]
pub struct OptionsRecord {
    pub ScoreVolCalls: i32,
    pub LastScoreVol: i32,
    pub SoundCalls: i32,
    pub LastSound: i32,
    pub PaletteSets: i32,
    pub FileReads: i32,
    pub FileWrites: i32,
    pub FileWriteLen: i32,
    pub IniReads: i32,
    pub IniWrites: i32,
    pub ObfuscateCalls: i32,
    pub LastObfuscate: i64,
}

pub fn record() -> OptionsRecord {
    let state = STATE.lock().unwrap();
    OptionsRecord {
        ScoreVolCalls: state.score_vol_calls,
        LastScoreVol: state.last_score_vol,
        SoundCalls: state.sound_calls,
        LastSound: state.last_sound,
        PaletteSets: state.palette_sets,
        FileReads: state.file_reads,
        FileWrites: state.file_writes,
        FileWriteLen: state.file_write_len,
        IniReads: state.ini_reads,
        IniWrites: state.ini_writes,
        ObfuscateCalls: state.obfuscate_calls,
        LastObfuscate: state.last_obfuscate,
    }
}

/// Reset the engine closure (not the options object).
pub fn reset_engine() {
    *STATE.lock().unwrap() = State::default();
    unsafe {
        *special_mut() = std::mem::zeroed();
        *mplayer_max_mut() = 0;
        *slow_palette_mut() = 0;
    }
}

// The three engine globals `Load_Settings` writes (`SPECIAL.H`, `DEFINES.H`).
static mut SPECIAL: generated::SpecialClass = generated::SpecialClass {
    IsNamed: 0,
    IsThreePoint: 0,
    IsSeparate: 0,
    IsMCVDeploy: 0,
    IsRoad: 0,
    IsTreeTarget: 0,
    IsDefenderAdvantage: 0,
    IsVariation: 0,
    IsSmartDefense: 0,
    IsScatter: 0,
    IsGross: 0,
    IsJuvenile: 0,
    IsScrollMod: 0,
};
static mut MPLAYER_MAX: i32 = 0;
static mut SLOW_PALETTE: i32 = 0;

/// # Safety
/// The returned reference aliases the shipped `Special` global.
pub fn special_mut() -> &'static mut generated::SpecialClass {
    unsafe { &mut *std::ptr::addr_of_mut!(SPECIAL) }
}

/// # Safety
/// The returned reference aliases the shipped `MPlayerMax` global.
pub fn mplayer_max_mut() -> &'static mut i32 {
    unsafe { &mut *std::ptr::addr_of_mut!(MPLAYER_MAX) }
}

/// # Safety
/// The returned reference aliases the shipped `SlowPalette` global.
pub fn slow_palette_mut() -> &'static mut i32 {
    unsafe { &mut *std::ptr::addr_of_mut!(SLOW_PALETTE) }
}

pub fn special_bit(bit: i32) -> bool {
    let special = &*special_mut();
    match bit {
        0 => special.IsNamed != 0,
        1 => special.IsThreePoint != 0,
        2 => special.IsSeparate != 0,
        3 => special.IsMCVDeploy != 0,
        4 => special.IsRoad != 0,
        5 => special.IsTreeTarget != 0,
        6 => special.IsDefenderAdvantage != 0,
        7 => special.IsVariation != 0,
        8 => special.IsSmartDefense != 0,
        9 => special.IsScatter != 0,
        10 => special.IsGross != 0,
        11 => special.IsJuvenile != 0,
        12 => special.IsScrollMod != 0,
        _ => false,
    }
}

pub fn mplayer_max() -> i32 {
    unsafe { MPLAYER_MAX }
}

pub fn slow_palette() -> i32 {
    unsafe { SLOW_PALETTE }
}

// ---------------------------------------------------------------------------
// The recorders the translation calls.
// ---------------------------------------------------------------------------

pub fn set_score_vol(volume: i32) {
    let mut state = STATE.lock().unwrap();
    state.score_vol_calls += 1;
    state.last_score_vol = volume;
}

pub fn sound_effect(voc: i32, _data: *mut c_void) {
    let mut state = STATE.lock().unwrap();
    state.sound_calls += 1;
    state.last_sound = voc;
}

pub fn set_palette(_palette: *mut c_void) {
    STATE.lock().unwrap().palette_sets += 1;
}

pub fn in_main_loop() -> i32 {
    STATE.lock().unwrap().in_main_loop
}

pub fn set_in_main_loop(on: bool) {
    STATE.lock().unwrap().in_main_loop = on as i32;
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_set_name<T>(_file: *mut T, name: *const c_char) {
    STATE.lock().unwrap().file_name = cstr(name);
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_is_available<T>(_file: *mut T) -> i32 {
    STATE.lock().unwrap().file_available as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_read<T>(_file: *mut T, buffer: *mut c_void, size: i32) -> i32 {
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
pub unsafe fn file_write<T>(_file: *mut T, buffer: *mut c_void, size: i32) -> i32 {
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
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn file_close<T>(_file: *mut T) {}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_get_int(
    section: *const c_char,
    entry: *const c_char,
    def: i32,
    _buffer: *const c_char,
) -> i32 {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_reads += 1;
    state.ini_ints.get(&key).copied().unwrap_or(def as i64) as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_get_string(
    section: *const c_char,
    entry: *const c_char,
    def: *const c_char,
    output: *mut c_char,
    size: i32,
    _buffer: *const c_char,
) -> i32 {
    let key = (cstr(section), cstr(entry));
    let value = {
        let mut state = STATE.lock().unwrap();
        state.ini_reads += 1;
        match state.ini_strings.get(&key) {
            Some(found) => found.clone(),
            None => cstr(def),
        }
    };
    let bytes = value.as_bytes();
    let count = bytes.len().min(size.max(1) as usize - 1);
    if !output.is_null() {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), output as *mut u8, count);
        *output.add(count) = 0;
    }
    count as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn ini_write_int(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
    _buffer: *mut c_char,
) {
    let key = (cstr(section), cstr(entry));
    let mut state = STATE.lock().unwrap();
    state.ini_writes += 1;
    state.ini_ints.insert(key, value as i64);
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn obfuscate(value: *const c_char) -> i64 {
    let text = cstr(value);
    let mut state = STATE.lock().unwrap();
    state.obfuscate_calls += 1;
    let result = state.obfuscate.get(&text).copied().unwrap_or(0);
    state.last_obfuscate = result;
    result
}

// ---------------------------------------------------------------------------
// Typed API over the translation.
// ---------------------------------------------------------------------------

/// The options store over the flattened translation.
pub struct Options {
    raw: generated::OptionsClass,
}

impl Options {
    /// `OPTIONS.CPP:78-100`.
    pub fn new() -> Self {
        let mut raw: generated::OptionsClass = unsafe { std::mem::zeroed() };
        unsafe { generated::OptionsClass::default_constructor(&mut raw) };
        Self { raw }
    }

    pub fn process(&mut self) {
        unsafe { generated::OptionsClass::Process(&mut self.raw) }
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

    pub fn set_score_volume(&mut self, volume: i32) {
        unsafe { generated::OptionsClass::Set_Score_Volume(&mut self.raw, volume) }
    }

    pub fn set_sound_volume(&mut self, volume: i32, feedback: bool) {
        unsafe { generated::OptionsClass::Set_Sound_Volume(&mut self.raw, volume, feedback as i32) }
    }

    pub fn set_brightness(&mut self, brightness: i32) {
        unsafe { generated::OptionsClass::Set_Brightness(&mut self.raw, brightness) }
    }

    pub fn get_brightness(&self) -> i32 {
        unsafe { generated::OptionsClass::Get_Brightness(&self.raw as *const _) }
    }

    pub fn set_color(&mut self, color: i32) {
        unsafe { generated::OptionsClass::Set_Color(&mut self.raw, color) }
    }

    pub fn get_color(&self) -> i32 {
        unsafe { generated::OptionsClass::Get_Color(&self.raw as *const _) }
    }

    pub fn set_contrast(&mut self, contrast: i32) {
        unsafe { generated::OptionsClass::Set_Contrast(&mut self.raw, contrast) }
    }

    pub fn get_contrast(&self) -> i32 {
        unsafe { generated::OptionsClass::Get_Contrast(&self.raw as *const _) }
    }

    pub fn set_tint(&mut self, tint: i32) {
        unsafe { generated::OptionsClass::Set_Tint(&mut self.raw, tint) }
    }

    pub fn get_tint(&self) -> i32 {
        unsafe { generated::OptionsClass::Get_Tint(&self.raw as *const _) }
    }

    pub fn normalize_delay(&self, delay: i32) -> i32 {
        unsafe { generated::OptionsClass::Normalize_Delay(&self.raw as *const _, delay) }
    }

    pub fn normalize_sound(&self, volume: i32) -> i32 {
        unsafe { generated::OptionsClass::Normalize_Sound(&self.raw as *const _, volume) }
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
        unsafe { generated::OptionsClass::Fixup_Palette(&self.raw as *const _) }
    }

    pub fn game_speed(&self) -> u32 {
        self.raw.GameSpeed
    }

    pub fn set_game_speed(&mut self, value: u32) {
        self.raw.GameSpeed = value;
    }

    pub fn scroll_rate(&self) -> i32 {
        self.raw.ScrollRate
    }

    pub fn set_scroll_rate(&mut self, value: i32) {
        self.raw.ScrollRate = value;
    }

    pub fn brightness(&self) -> u8 {
        self.raw.Brightness
    }

    pub fn volume(&self) -> u8 {
        self.raw.Volume
    }

    pub fn score_volume(&self) -> u8 {
        self.raw.ScoreVolume
    }

    pub fn contrast(&self) -> u8 {
        self.raw.Contrast
    }

    pub fn color(&self) -> u8 {
        self.raw.Color
    }

    pub fn tint(&self) -> u8 {
        self.raw.Tint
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

    pub fn is_death_announce(&self) -> bool {
        self.raw.get_IsDeathAnnounce() != 0
    }

    pub fn is_free_scroll(&self) -> bool {
        self.raw.get_IsFreeScroll() != 0
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// The harness script: engine inputs on both sides.
// ---------------------------------------------------------------------------

pub fn set_file_available(on: bool) {
    STATE.lock().unwrap().file_available = on;
}

pub fn set_file_text(text: &str) {
    STATE.lock().unwrap().file_text = text.as_bytes().to_vec();
}

pub fn set_ini_int(section: &str, entry: &str, value: i64) {
    STATE
        .lock()
        .unwrap()
        .ini_ints
        .insert((section.to_string(), entry.to_string()), value);
}

pub fn set_ini_string(section: &str, entry: &str, value: &str) {
    STATE
        .lock()
        .unwrap()
        .ini_strings
        .insert((section.to_string(), entry.to_string()), value.to_string());
}

pub fn set_obfuscate(text: &str, value: i64) {
    STATE
        .lock()
        .unwrap()
        .obfuscate
        .insert(text.to_string(), value);
}

pub fn ini_get(section: &str, entry: &str) -> i64 {
    STATE
        .lock()
        .unwrap()
        .ini_ints
        .get(&(section.to_string(), entry.to_string()))
        .copied()
        .unwrap_or(-1)
}

pub fn ini_write_count() -> i32 {
    STATE.lock().unwrap().ini_writes
}

pub fn file_name() -> String {
    STATE.lock().unwrap().file_name.clone()
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

/// `sizeof(OptionsClass)` on the Rust side.
///
/// `OPTIONS.H:88-92`'s five flags share one packed `Bits: u32` word, so the
/// Rust struct must match the shipped MSVC `sizeof(OptionsClass)` exactly.
/// The harness pins the shipped size; a translator regression that gave each
/// flag its own `u32` would inflate the struct by 16 bytes and shift every
/// field after the flags off its shipped offset.
#[no_mangle]
pub extern "C" fn cnc_options_td_struct_size() -> usize {
    std::mem::size_of::<generated::OptionsClass>()
}

/// Byte offset of a named `OptionsClass` field on the Rust side.
///
/// `Bits` is the packed word that holds the five flags. MSVC places that
/// word at offset 16 -- the first 4-byte boundary after the six `unsigned
/// char` settings that end at offset 13 -- so `Bits` is the last member
/// and `sizeof(OptionsClass)` is 20. clang's default (non-MSVC) bitfield
/// layout would pack the word at offset 14 and give 16; that is not the
/// shipped layout, and the harness compiles its C++ reference with
/// `-mms-bitfields` so both sides use the MSVC rule.
#[no_mangle]
pub extern "C" fn cnc_options_td_field_offset(field: i32) -> usize {
    use generated::OptionsClass;
    match field {
        0 => std::mem::offset_of!(OptionsClass, GameSpeed),
        1 => std::mem::offset_of!(OptionsClass, ScrollRate),
        2 => std::mem::offset_of!(OptionsClass, Brightness),
        3 => std::mem::offset_of!(OptionsClass, Volume),
        4 => std::mem::offset_of!(OptionsClass, ScoreVolume),
        5 => std::mem::offset_of!(OptionsClass, Contrast),
        6 => std::mem::offset_of!(OptionsClass, Color),
        7 => std::mem::offset_of!(OptionsClass, Tint),
        8 => std::mem::offset_of!(OptionsClass, Bits),
        _ => usize::MAX,
    }
}

#[no_mangle]
pub extern "C" fn cnc_options_td_create() -> *mut Options {
    Box::into_raw(Box::new(Options::new()))
}

/// # Safety
/// `options` must come from `cnc_options_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_destroy(options: *mut Options) {
    if !options.is_null() {
        drop(Box::from_raw(options));
    }
}

#[no_mangle]
pub extern "C" fn cnc_options_td_record() -> OptionsRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_options_td_reset_engine() {
    reset_engine();
}

#[no_mangle]
pub extern "C" fn cnc_options_td_set_file_available(on: i32) {
    set_file_available(on != 0)
}

/// # Safety
/// `text` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_file_text(text: *const c_char) {
    set_file_text(&cstr(text))
}

/// # Safety
/// `section`, `entry` must be NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_ini_int(
    section: *const c_char,
    entry: *const c_char,
    value: i64,
) {
    set_ini_int(&cstr(section), &cstr(entry), value)
}

/// # Safety
/// `section`, `entry`, `value` must be NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_ini_string(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) {
    set_ini_string(&cstr(section), &cstr(entry), &cstr(value))
}

/// # Safety
/// `text` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_obfuscate(text: *const c_char, value: i64) {
    set_obfuscate(&cstr(text), value)
}

/// # Safety
/// `section`, `entry` must be NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_ini_get(
    section: *const c_char,
    entry: *const c_char,
) -> i64 {
    ini_get(&cstr(section), &cstr(entry))
}

#[no_mangle]
pub extern "C" fn cnc_options_td_ini_write_count() -> i32 {
    ini_write_count()
}

#[no_mangle]
pub extern "C" fn cnc_options_td_set_in_main_loop(on: i32) {
    set_in_main_loop(on != 0)
}

macro_rules! options_getter {
    ($name:ident, $method:ident, $ty:ty) => {
        /// # Safety
        /// `options` must be a live pointer from `cnc_options_td_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(options: *mut Options) -> $ty {
            (*options).$method()
        }
    };
}

options_getter!(cnc_options_td_game_speed, game_speed, u32);
options_getter!(cnc_options_td_scroll_rate, scroll_rate, i32);
options_getter!(cnc_options_td_brightness, brightness, u8);
options_getter!(cnc_options_td_volume, volume, u8);
options_getter!(cnc_options_td_score_volume, score_volume, u8);
options_getter!(cnc_options_td_contrast, contrast, u8);
options_getter!(cnc_options_td_color, color, u8);
options_getter!(cnc_options_td_tint, tint, u8);
options_getter!(cnc_options_td_get_brightness, get_brightness, i32);
options_getter!(cnc_options_td_get_contrast, get_contrast, i32);
options_getter!(cnc_options_td_get_color, get_color, i32);
options_getter!(cnc_options_td_get_tint, get_tint, i32);

macro_rules! options_bool_getter {
    ($name:ident, $method:ident) => {
        /// # Safety
        /// `options` must be a live pointer from `cnc_options_td_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(options: *mut Options) -> i32 {
            (*options).$method() as i32
        }
    };
}

options_bool_getter!(cnc_options_td_auto_scroll, auto_scroll);
options_bool_getter!(cnc_options_td_is_score_repeat, is_score_repeat);
options_bool_getter!(cnc_options_td_is_score_shuffle, is_score_shuffle);
options_bool_getter!(cnc_options_td_is_death_announce, is_death_announce);
options_bool_getter!(cnc_options_td_is_free_scroll, is_free_scroll);

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_game_speed(options: *mut Options, value: u32) {
    (*options).set_game_speed(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_scroll_rate(options: *mut Options, value: i32) {
    (*options).set_scroll_rate(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_load(options: *mut Options) {
    (*options).load_settings()
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_save(options: *mut Options) {
    (*options).save_settings()
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set(options: *mut Options) {
    (*options).set()
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_one_time(options: *mut Options) {
    (*options).one_time()
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_fixup_palette(options: *mut Options) {
    (*options).fixup_palette()
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_normalize_delay(options: *mut Options, delay: i32) -> i32 {
    (*options).normalize_delay(delay)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_normalize_sound(options: *mut Options, volume: i32) -> i32 {
    (*options).normalize_sound(volume)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_brightness(options: *mut Options, value: i32) {
    (*options).set_brightness(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_contrast(options: *mut Options, value: i32) {
    (*options).set_contrast(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_color(options: *mut Options, value: i32) {
    (*options).set_color(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_tint(options: *mut Options, value: i32) {
    (*options).set_tint(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_sound_volume(
    options: *mut Options,
    value: i32,
    feedback: i32,
) {
    (*options).set_sound_volume(value, feedback != 0)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_score_volume(options: *mut Options, value: i32) {
    (*options).set_score_volume(value)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_repeat(options: *mut Options, on: i32) {
    (*options).set_repeat(on)
}

/// # Safety
/// `options` must be a live pointer from `cnc_options_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_options_td_set_shuffle(options: *mut Options, on: i32) {
    (*options).set_shuffle(on)
}

#[no_mangle]
pub extern "C" fn cnc_options_td_special_bit(bit: i32) -> i32 {
    special_bit(bit) as i32
}

#[no_mangle]
pub extern "C" fn cnc_options_td_mplayer_max() -> i32 {
    mplayer_max()
}

#[no_mangle]
pub extern "C" fn cnc_options_td_slow_palette() -> i32 {
    slow_palette()
}
