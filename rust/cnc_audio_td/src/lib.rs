//! `TIBERIANDAWN/AUDIO.CPP`, translated.
//!
//! The unit is the game's sound front end: two `Sound_Effect` overloads, the
//! EVA speech entry points, and the two lookup tables that name the sample
//! files. Its 266 own live lines reach:
//!
//! * `Sound_Effect(voc, coord, variation)` -- forwards the remaster's
//!   `On_Sound_Effect(index, variation, coord)`;
//! * `Sound_Effect(voc, volume, variation, pan)` -- the file-name arithmetic:
//!   `SoundEffectName[voc].Where` picks `.AUD`, `.JUV`, or one of `.V00`-`.V03`
//!   from `variation` (odd/even and sign), `_makepath` concatenates the base
//!   name, `MixFileClass::Retrieve` finds it, and `Play_Sample` gets
//!   `Fixed_To_Cardinal(priority, volume)` and the volume;
//! * `Speak` -- forwards `On_Speech`, and `On_Ping` when a coordinate is given;
//! * `Stop_Speaking`/`Is_Speaking` -- the `SpeakQueue` and `SpeechBuffer`
//!   state.
//!
//! The closure is `audiostreamstub.h`/`audiostreamstub.cpp`: the sound globals,
//! the intercepts, the Win32 sound entry points the unit itself defines, and a
//! `MixFileClass::Retrieve` recorder. The record struct is shared with the
//! differential harness (`cpp/harness/audio_td_diff.cpp`), which compiles the
//! same stub.
//!
//! Widths: Win32 `long` is pinned to 32 bits; `COORDINATE` is the shipped
//! 32-bit world coordinate; `ContextType`, `VocType`/`VoxType` (`char`) and
//! `VolType` (`unsigned char`) are the shipped widths.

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

pub use generated::*;

/// The audio layer's observable record, shared with the C++ harness.
#[repr(C)]
pub struct AudioRecord {
    pub OnSoundCalls: i32,
    pub SoundIndex: i32,
    pub Variation: i32,
    pub Coord: u32,
    pub OnSpeechCalls: i32,
    pub SpeechIndex: i32,
    pub SpeechHouse: *mut c_void,
    pub OnPingCalls: i32,
    pub PingCoord: u32,
    pub RetrieveCalls: i32,
    pub RetrieveName: [c_char; 128],
}

/// `Options.Volume`, `SoundOn`, `Special.IsJuvenile`, `SampleType`.
pub fn configure(volume: u8, sound_on: i32, juvenile: i32, sample_type: u32) {
    unsafe {
        Options_2_get_mut().Volume = volume;
        *SoundOn_3_get_mut() = sound_on;
        Special_1_get_mut().IsJuvenile = juvenile as u32;
        *SampleType_7_get_mut() = sample_type;
    }
}

/// `Sound_Effect(VocType, VolType, int, signed short)`.
pub fn sound_effect(voc: i32, volume: i32, variation: i32, pan: i16) -> i32 {
    unsafe { Sound_Effect_38(voc as VocType, volume as VolType, variation, pan) }
}

/// `Sound_Effect(VocType, COORDINATE, int)`.
pub fn sound_effect_at(voc: i32, coord: u32, variation: i32) {
    unsafe { Sound_Effect_36(voc as VocType, coord, variation) }
}

/// `Speak(VoxType, HouseClass *, COORDINATE)`.
pub fn speak(voice: i32, house: *mut c_void, coord: u32) {
    unsafe { Speak_42(voice as VoxType, house as *mut HouseClass, coord) }
}

/// `Speak_AI` -- empty in the shipped source.
pub fn speak_ai() {
    unsafe { Speak_AI_45() }
}

/// `Stop_Speaking`.
pub fn stop_speaking() {
    unsafe { Stop_Speaking_46() }
}

/// `Is_Speaking`.
pub fn is_speaking() -> bool {
    unsafe { Is_Speaking_47() }
}

/// The speech queue, for the harness's state checks.
pub fn speak_queue() -> i32 {
    unsafe { *SpeakQueue_4_get_mut() as i32 }
}

/// Set the speech queue, as `Speak` would when a voice is pending.
pub fn set_speak_queue(voice: i32) {
    unsafe { *SpeakQueue_4_get_mut() = voice as VoxType }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_record_get() -> *const AudioRecord {
    CNC_Audio_Record_Get_51() as *const AudioRecord
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_record_reset() {
    CNC_Audio_Record_Reset_52()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_configure(
    volume: u32,
    sound_on: i32,
    juvenile: i32,
    sample_type: u32,
) {
    configure(volume as u8, sound_on, juvenile, sample_type)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_sound_effect(
    voc: i32,
    volume: i32,
    variation: i32,
    pan: i32,
) -> i32 {
    sound_effect(voc, volume, variation, pan as i16)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_sound_effect_at(voc: i32, coord: u32, variation: i32) {
    sound_effect_at(voc, coord, variation)
}

/// # Safety
/// `house` is only forwarded to the recorder, never dereferenced.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_speak(voice: i32, house: *mut c_void, coord: u32) {
    speak(voice, house, coord)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_speak_ai() {
    speak_ai()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_stop_speaking() {
    stop_speaking()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_is_speaking() -> i32 {
    i32::from(is_speaking())
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_speak_queue() -> i32 {
    speak_queue()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_audio_td_set_speak_queue(voice: i32) {
    set_speak_queue(voice)
}
