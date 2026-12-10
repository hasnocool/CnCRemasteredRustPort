//! `REDALERT/AUDIO.CPP`, translated.
//!
//! The unit is the game's sound front end: two `Sound_Effect` overloads, the
//! EVA speech entry points, the name lookups, and the two lookup tables that
//! name the sample files. Its 363 own live lines reach:
//!
//! * `Sound_Effect(voc, coord, variation, house)` -- forwards the remaster's
//!   `On_Sound_Effect(index, variation, coord, house)`;
//! * `Sound_Effect(voc, volume, variation, pan, house)` -- the shipped
//!   interception only: it forwards `On_Sound_Effect` with a zero coordinate
//!   and returns -1; the file-name arithmetic is inside `#if 0`;
//! * `Voc_From_Name` -- a case-insensitive lookup over `SoundEffectName`;
//! * `Voc_Name`/`Speech_Name` -- the table name, or `"none"`;
//! * `Speak` -- forwards `On_Speech`, and `On_Ping` when a coordinate is given;
//! * `Speak_AI` -- drains `SpeakQueue` through `On_Speech`;
//! * `Stop_Speaking`/`Is_Speaking` -- the `SpeakQueue` and `SpeechBuffer`
//!   state, gated on `Debug_Quiet` and `SampleType`.
//!
//! The closure is `audiostreamstub.h`/`audiostreamstub.cpp`: the sound
//! globals, the intercepts, the Win32 sound entry points the unit itself
//! defines, and a `MixFileClass::Retrieve` recorder. The record struct is
//! shared with the differential harness (`cpp/harness/audio_diff.cpp`), which
//! compiles the same stub.
//!
//! Widths: Win32 `long` is pinned to 32 bits; `COORDINATE` is the shipped
//! 32-bit world coordinate; `VocType` is `short`, `VoxType`/`HousesType` are
//! `char`, and `fixed` is the shipped 32-bit fixed-point word.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_char;
use std::ffi::c_void;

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

pub use generated::CNC_Audio_Record as AudioRecord;
pub use generated::*;

/// `SampleType` and `Debug_Quiet`, the two gates `Is_Speaking` reads.
pub fn configure(sample_type: u32, debug_quiet: bool) {
    unsafe {
        *SampleType_7_get_mut() = sample_type;
        *Debug_Quiet_5_get_mut() = debug_quiet;
    }
}

/// `Sound_Effect(VocType, fixed, int, signed short, HousesType)`.
pub fn sound_effect(voc: i32, volume: i32, variation: i32, pan: i16, house: i32) -> i32 {
    unsafe { Sound_Effect_41(voc as VocType, volume, variation, pan, house as HousesType) }
}

/// `Sound_Effect(VocType, COORDINATE, int, HousesType)`.
pub fn sound_effect_at(voc: i32, coord: u32, variation: i32, house: i32) {
    unsafe { Sound_Effect_39(voc as VocType, coord, variation, house as HousesType) }
}

/// `Voc_From_Name(char const *)`.
pub fn voc_from_name(name: &std::ffi::CStr) -> i32 {
    unsafe { Voc_From_Name_36(name.as_ptr()) as i32 }
}

/// `Voc_Name(VocType)`.
pub fn voc_name(voc: i32) -> *const c_char {
    unsafe { Voc_Name_38(voc as VocType) }
}

/// `Speech_Name(VoxType)`.
pub fn speech_name(voice: i32) -> *const c_char {
    unsafe { Speech_Name_44(voice as VoxType) }
}

/// `Speak(VoxType, HouseClass *, COORDINATE)`.
pub fn speak(voice: i32, house: *mut c_void, coord: u32) {
    unsafe { Speak_45(voice as VoxType, house as *mut HouseClass, coord) }
}

/// `Speak_AI`.
pub fn speak_ai() {
    unsafe { Speak_AI_48() }
}

/// `Stop_Speaking`.
pub fn stop_speaking() {
    unsafe { Stop_Speaking_49() }
}

/// `Is_Speaking`.
pub fn is_speaking() -> bool {
    unsafe { Is_Speaking_50() }
}

/// The speech queue, for the harness's state checks.
pub fn speak_queue() -> i32 {
    unsafe { *SpeakQueue_3_get_mut() as i32 }
}

/// Set the speech queue, as `Speak` would when a voice is pending.
pub fn set_speak_queue(voice: i32) {
    unsafe { *SpeakQueue_3_get_mut() = voice as VoxType }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_record_get() -> *const AudioRecord {
    CNC_Audio_Record_Get_54()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_record_reset() {
    CNC_Audio_Record_Reset_55()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_configure(sample_type: u32, debug_quiet: i32) {
    configure(sample_type, debug_quiet != 0)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_sound_effect(
    voc: i32,
    volume: i32,
    variation: i32,
    pan: i32,
    house: i32,
) -> i32 {
    sound_effect(voc, volume, variation, pan as i16, house)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_sound_effect_at(
    voc: i32,
    coord: u32,
    variation: i32,
    house: i32,
) {
    sound_effect_at(voc, coord, variation, house)
}

/// # Safety
/// `name` is a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_voc_from_name(name: *const c_char) -> i32 {
    Voc_From_Name_36(name) as i32
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_voc_name(voc: i32) -> *const c_char {
    voc_name(voc)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_speech_name(voice: i32) -> *const c_char {
    speech_name(voice)
}

/// # Safety
/// `house` is only forwarded to the recorder, never dereferenced.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_speak(voice: i32, house: *mut c_void, coord: u32) {
    speak(voice, house, coord)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_speak_ai() {
    speak_ai()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_stop_speaking() {
    stop_speaking()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_is_speaking() -> i32 {
    i32::from(is_speaking())
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_speak_queue() -> i32 {
    speak_queue()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_set_speak_queue(voice: i32) {
    set_speak_queue(voice)
}
