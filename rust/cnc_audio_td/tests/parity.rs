//! `TIBERIANDAWN/AUDIO.CPP`, checked against the shipped source.
//!
//! Every expectation is read off the shipped function (the file-name
//! arithmetic at `AUDIO.CPP:355-415`, `Speak` at `:500-520`, the queue state at
//! `:600-636`) and compared against the C++ extraction by
//! `cpp/harness/audio_td_diff.cpp`.
//!
//! The sound layer is recorded, not played: `MixFileClass::Retrieve` records the
//! name it was asked for and returns a sentinel, so `Play_Sample` is reached and
//! reports 1 (the unit's own Win32 stand-in). The record also carries the
//! `On_Sound_Effect` / `On_Speech` / `On_Ping` intercepts.

use cnc_audio_td::*;
use std::ffi::{c_char, CStr};

const SAMPLE_SB: u32 = Sample_Type_SAMPLE_SB;
const SAMPLE_NONE: u32 = Sample_Type_SAMPLE_NONE;

/// The record is process-wide, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe { cnc_audio_td_record_reset() }
}

fn record() -> &'static AudioRecord {
    unsafe { &*cnc_audio_td_record_get() }
}

fn retrieved() -> &'static str {
    unsafe {
        let name = &record().RetrieveName;
        CStr::from_ptr(name.as_ptr() as *const c_char)
            .to_str()
            .unwrap()
    }
}

/// The volume gate: `!Options.Volume` returns -1 before any lookup
/// (`AUDIO.CPP:358-360`).
#[test]
fn a_zero_volume_plays_nothing() {
    let _serial = serial();
    configure(0, 1, 0, SAMPLE_SB);
    reset();
    assert_eq!(
        sound_effect(VocType_VOC_RAMBO_PRESENT as i32, 100, 0, 0),
        -1
    );
    assert_eq!(record().RetrieveCalls, 0, "nothing was looked up");
}

/// `voc == VOC_NONE` and `!SoundOn` and `SampleType == SAMPLE_NONE` are the
/// other three gates.
#[test]
fn the_other_gates_play_nothing() {
    let _serial = serial();

    configure(100, 1, 0, SAMPLE_SB);
    reset();
    assert_eq!(sound_effect(VocType_VOC_NONE as i32, 100, 0, 0), -1);
    assert_eq!(record().RetrieveCalls, 0);

    configure(100, 0, 0, SAMPLE_SB);
    reset();
    assert_eq!(
        sound_effect(VocType_VOC_RAMBO_PRESENT as i32, 100, 0, 0),
        -1
    );
    assert_eq!(record().RetrieveCalls, 0);

    configure(100, 1, 0, SAMPLE_NONE);
    reset();
    assert_eq!(
        sound_effect(VocType_VOC_RAMBO_PRESENT as i32, 100, 0, 0),
        -1
    );
    assert_eq!(record().RetrieveCalls, 0);
}

/// `IN_NOVAR`: the plain `.AUD` name (`AUDIO.CPP:368-392`).
#[test]
fn a_no_variation_sound_is_the_plain_aud_name() {
    let _serial = serial();
    configure(100, 1, 0, SAMPLE_SB);
    reset();
    assert_eq!(sound_effect(VocType_VOC_RAMBO_PRESENT as i32, 100, 0, 0), 1);
    assert_eq!(record().RetrieveCalls, 1);
    assert_eq!(retrieved(), "BOMBIT1.AUD");
}

/// `IN_JUV` with `Special.IsJuvenile`: `.JUV` replaces `.AUD`
/// (`AUDIO.CPP:363-366`).
#[test]
fn a_juvenile_sound_takes_the_juv_extension() {
    let _serial = serial();
    configure(100, 1, 1, SAMPLE_SB);
    reset();
    assert_eq!(sound_effect(VocType_VOC_BAZOOKA as i32, 100, 0, 0), 1);
    assert_eq!(retrieved(), "BAZOOK1.JUV");
}

/// `IN_VAR`: the sign and parity of `variation` pick `.V00`-`.V03`
/// (`AUDIO.CPP:369-390`).
#[test]
fn a_variable_sound_picks_the_variation_extension() {
    let _serial = serial();
    configure(100, 1, 0, SAMPLE_SB);

    for (variation, ext) in [
        (0, ".V03"),
        (1, ".V01"),
        (2, ".V03"),
        (3, ".V01"),
        (-1, ".V00"),
        (-2, ".V02"),
        (-3, ".V00"),
    ] {
        reset();
        assert_eq!(
            sound_effect(VocType_VOC_ACKNOWL as i32, 100, variation, 0),
            1
        );
        assert_eq!(
            retrieved(),
            format!("ACKNO{ext}"),
            "variation {variation} selects {ext}"
        );
    }
}

/// The world overload forwards `On_Sound_Effect(index, variation, coord)` and
/// nothing else (`AUDIO.CPP:338-346`).
#[test]
fn the_world_overload_is_the_intercept() {
    let _serial = serial();
    reset();
    sound_effect_at(VocType_VOC_UP as i32, 0x1234, 2);
    assert_eq!(record().OnSoundCalls, 1);
    assert_eq!(record().SoundIndex, VocType_VOC_UP as i32);
    assert_eq!(record().Variation, 2);
    assert_eq!(record().Coord, 0x1234);
    assert_eq!(record().RetrieveCalls, 0);
}

/// `Speak` forwards `On_Speech`, and `On_Ping` only when a coordinate is given
/// (`AUDIO.CPP:500-520`).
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
    assert_eq!(record().PingCoord, 0x99);
    assert_eq!(record().OnSpeechCalls, 2);
}

/// `Is_Speaking` is the queue-or-playing test, gated on a real sample driver
/// (`AUDIO.CPP:616-636`), and `Stop_Speaking` clears the queue.
#[test]
fn speaking_state_is_the_queue_gate() {
    let _serial = serial();
    configure(100, 1, 0, SAMPLE_SB);

    set_speak_queue(VoxType_VOX_NONE as i32);
    assert!(!is_speaking(), "an empty queue and no playing sample");

    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    assert!(is_speaking(), "a queued voice");

    stop_speaking();
    assert!(!is_speaking(), "Stop_Speaking clears the queue");
    assert_eq!(speak_queue(), VoxType_VOX_NONE as i32);

    // With no digitized driver at all, even a queued voice is not "speaking".
    configure(100, 1, 0, SAMPLE_NONE);
    set_speak_queue(VoxType_VOX_ACCOMPLISHED as i32);
    assert!(!is_speaking(), "SampleType == 0 gates the test out");

    speak_ai();
}
