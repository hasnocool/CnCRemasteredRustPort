//! `REDALERT/AUDIO.CPP`, checked against the shipped source.
//!
//! Every expectation is read off the shipped function: the world overload at
//! `AUDIO.CPP:407-415`, the general overload at `:480-495`, `Voc_From_Name`
//! at `:303-322`, `Voc_Name` at `:345-352`, `Speech_Name` at `:600-610`,
//! `Speak` at `:640-670`, `Speak_AI` at `:700-735`, `Stop_Speaking` at
//! `:755-765` and `Is_Speaking` at `:780-800`, and compared against the C++
//! extraction by `cpp/harness/audio_diff.cpp`.
//!
//! The sound layer is recorded, not played: `On_Sound_Effect`/`On_Speech`/
//! `On_Ping` record the intercepts. The unit's own `Is_Sample_Playing` returns
//! 0, so `Is_Speaking` can only answer false; the queue drain that runs first
//! is still observable.

use cnc_audio::*;
use std::ffi::{c_char, CStr};

const SAMPLE_SB: u32 = Sample_Type_SAMPLE_SB;
const SAMPLE_NONE: u32 = Sample_Type_SAMPLE_NONE;

/// The record is process-wide, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe { cnc_audio_record_reset() }
}

fn record() -> &'static AudioRecord {
    unsafe { &*cnc_audio_record_get() }
}

fn name(ptr: *const c_char) -> &'static str {
    unsafe { CStr::from_ptr(ptr).to_str().unwrap() }
}

/// The tables are the shipped sizes: `VOC_COUNT` 166 and `VOX_COUNT` 116.
#[test]
fn the_tables_are_the_shipped_sizes() {
    assert_eq!(VocType_VOC_COUNT, 166);
    assert_eq!(VoxType_VOX_COUNT, 116);
}

/// The world overload forwards `On_Sound_Effect(index, variation, coord,
/// house)` and nothing else (`AUDIO.CPP:407-415`).
#[test]
fn the_world_overload_is_the_intercept() {
    let _serial = serial();
    reset();
    sound_effect_at(
        VocType_VOC_ACKNOWL as i32,
        0x1234,
        2,
        HousesType_HOUSE_USSR as i32,
    );
    assert_eq!(record().OnSoundCalls, 1);
    assert_eq!(record().SoundIndex, VocType_VOC_ACKNOWL as i32);
    assert_eq!(record().Variation, 2);
    assert_eq!(record().Coord, 0x1234);
    assert_eq!(record().SoundHouse, HousesType_HOUSE_USSR as i32);
}

/// The general overload is the interception only: it zeroes the coordinate,
/// ignores the volume and pan, and returns -1 (`AUDIO.CPP:480-495`).
#[test]
fn the_general_overload_is_the_intercept() {
    let _serial = serial();
    reset();
    assert_eq!(
        sound_effect(
            VocType_VOC_ACKNOWL as i32,
            100,
            3,
            0x7FFF,
            HousesType_HOUSE_GREECE as i32
        ),
        -1
    );
    assert_eq!(record().OnSoundCalls, 1);
    assert_eq!(record().SoundIndex, VocType_VOC_ACKNOWL as i32);
    assert_eq!(record().Variation, 3);
    assert_eq!(record().Coord, 0, "the shipped body zeroes it");
    assert_eq!(record().SoundHouse, HousesType_HOUSE_GREECE as i32);
}

/// `Voc_From_Name` is case-insensitive; null and unknown are `VOC_NONE`
/// (`AUDIO.CPP:303-322`).
#[test]
fn voc_from_name_is_case_insensitive() {
    let _serial = serial();
    assert_eq!(
        voc_from_name(CStr::from_bytes_with_nul(b"ACKNO\0").unwrap()),
        VocType_VOC_ACKNOWL as i32
    );
    assert_eq!(
        voc_from_name(CStr::from_bytes_with_nul(b"ackno\0").unwrap()),
        VocType_VOC_ACKNOWL as i32
    );
    assert_eq!(
        voc_from_name(CStr::from_bytes_with_nul(b"BOMBIT1\0").unwrap()),
        VocType_VOC_TANYA_CHING as i32
    );
    assert_eq!(
        voc_from_name(CStr::from_bytes_with_nul(b"nope\0").unwrap()),
        VocType_VOC_NONE as i32
    );
    unsafe {
        assert_eq!(
            cnc_audio_voc_from_name(std::ptr::null()),
            VocType_VOC_NONE as i32
        );
    }
}

/// `Voc_Name` and `Speech_Name` return the table entry, or `"none"`
/// (`AUDIO.CPP:345-352`, `:600-610`).
#[test]
fn the_names_are_the_table_entries() {
    let _serial = serial();
    assert_eq!(name(voc_name(VocType_VOC_ACKNOWL as i32)), "ACKNO");
    assert_eq!(name(voc_name(VocType_VOC_NONE as i32)), "none");
    assert_eq!(
        name(speech_name(VoxType_VOX_ACCOMPLISHED as i32)),
        "MISNWON1"
    );
    assert_eq!(name(speech_name(VoxType_VOX_LOAD1 as i32)), "LOAD1");
    assert_eq!(name(speech_name(VoxType_VOX_NONE as i32)), "none");
}

/// `Speak` forwards `On_Speech`, and `On_Ping` only when a coordinate is given
/// (`AUDIO.CPP:640-670`).
#[test]
fn speak_forwards_and_pings_on_a_coordinate() {
    let _serial = serial();
    let house = 0x1234usize as *mut std::ffi::c_void;

    reset();
    speak(VoxType_VOX_NONE as i32, house, 0);
    assert_eq!(record().OnSpeechCalls, 0, "VOX_NONE returns first");

    speak(VoxType_VOX_ACCOMPLISHED as i32, house, 0);
    assert_eq!(record().OnSpeechCalls, 1);
    assert_eq!(record().SpeechIndex, VoxType_VOX_ACCOMPLISHED as i32);
    assert_eq!(record().SpeechHouse, house);
    assert_eq!(record().OnPingCalls, 0);

    speak(VoxType_VOX_ACCOMPLISHED as i32, house, 0x99);
    assert_eq!(record().OnPingCalls, 1);
    assert_eq!(record().PingHouse, house);
    assert_eq!(record().PingCoord, 0x99);
    assert_eq!(record().OnSpeechCalls, 2);
}

/// `Speak_AI` drains a pending queue through `On_Speech(queue, NULL)`
/// (`AUDIO.CPP:700-735`).
#[test]
fn speak_ai_drains_the_queue() {
    let _serial = serial();
    reset();
    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    speak_ai();
    assert_eq!(record().OnSpeechCalls, 1);
    assert_eq!(record().SpeechIndex, VoxType_VOX_ACCOMPLISHED as i32);
    assert!(record().SpeechHouse.is_null());
    assert_eq!(speak_queue(), VoxType_VOX_NONE as i32);
}

/// `Stop_Speaking` clears the queue (`AUDIO.CPP:755-765`).
#[test]
fn stop_speaking_clears_the_queue() {
    let _serial = serial();
    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    stop_speaking();
    assert_eq!(speak_queue(), VoxType_VOX_NONE as i32);
}

/// `Is_Speaking` runs `Speak_AI` first, so a queued voice is drained and the
/// answer is false; the sample driver is the unit's own constant 0
/// (`AUDIO.CPP:780-800`).
#[test]
fn speaking_state_is_the_drained_queue_gate() {
    let _serial = serial();
    configure(SAMPLE_SB, false);
    set_speak_queue(VoxType_VOX_NONE as i32);
    reset();
    assert!(!is_speaking(), "an empty queue and no playing sample");
    assert_eq!(record().OnSpeechCalls, 0);

    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    reset();
    assert!(!is_speaking(), "Speak_AI drains the queue before the test");
    assert_eq!(record().OnSpeechCalls, 1);
    assert_eq!(speak_queue(), VoxType_VOX_NONE as i32);

    configure(SAMPLE_NONE, false);
    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    reset();
    assert!(!is_speaking(), "SampleType == 0 gates the test out");
    assert_eq!(record().OnSpeechCalls, 1, "the drain still ran");

    configure(SAMPLE_SB, true);
    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    reset();
    assert!(!is_speaking(), "Debug_Quiet gates the test out");
    assert_eq!(record().OnSpeechCalls, 1, "the drain still ran");
}
