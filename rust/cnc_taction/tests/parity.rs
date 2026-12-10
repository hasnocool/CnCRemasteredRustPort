//! Parity pins for `REDALERT/TACTION.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/taction_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted stub tables.
//!
//! The globals are process-wide, so the scenario runs as one
//! sequential test.

use cnc_taction::*;
use std::ffi::{c_char, CStr, CString};
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn cstr(ptr: *const c_char) -> String {
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

#[test]
fn sequential_scenario() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        record_reset();

        // Name table + needs sweeps (shipped pins).
        assert_eq!(cstr(name_from_action(TACTION_NONE)), "-No Action-");
        assert_eq!(cstr(name_from_action(TACTION_WIN)), "Winner is...");
        assert_eq!(
            action_from_name(c"Winner is...".as_ptr()) as i32,
            TACTION_WIN as i32
        );
        assert_eq!(
            action_from_name(c"winner is...".as_ptr()) as i32,
            TACTION_WIN as i32
        );
        assert_eq!(
            action_from_name(std::ptr::null()) as i32,
            TACTION_NONE as i32
        );
        assert_eq!(action_needs(TACTION_WIN) as i32, NEED_HOUSE as i32);
        assert_eq!(action_needs(TACTION_CREATE_TEAM) as i32, NEED_TEAM as i32);
        assert_eq!(action_needs(TACTION_PLAY_MUSIC) as i32, NEED_THEME as i32);
        assert_eq!(action_needs(TACTION_NONE) as i32, NEED_NONE as i32);
        assert_eq!(
            event_choice_action(TACTION_WIN as i32) as i32,
            TACTION_WIN as i32
        );

        // Timer set/add/sub arithmetic (900 ticks/minute).
        let mut ev = TAction::new(TACTION_SET_TIMER);
        cnc_taction_set_data(ev.raw() as *mut _, 9, 3);
        assert!(ev.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!(snapshot_values(ev.raw())[14], 270);
        let mut ev2 = TAction::new(TACTION_ADD_TIMER);
        cnc_taction_set_data(ev2.raw() as *mut _, 9, 1);
        assert!(ev2.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!(snapshot_values(ev2.raw())[14], 360);
        let mut ev3 = TAction::new(TACTION_SUB_TIMER);
        cnc_taction_set_data(ev3.raw() as *mut _, 9, 10);
        assert!(ev3.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!(snapshot_values(ev3.raw())[14], 0);

        // Global set/clear through Scen.
        let mut ev4 = TAction::new(TACTION_SET_GLOBAL);
        cnc_taction_set_data(ev4.raw() as *mut _, 9, 7);
        assert!(ev4.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).LastGlobalValue, 1);
        let mut ev5 = TAction::new(TACTION_CLEAR_GLOBAL);
        cnc_taction_set_data(ev5.raw() as *mut _, 9, 7);
        assert!(ev5.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).LastGlobalValue, 0);

        // Win/lose flag routing through PlayerPtr.
        record_reset();
        cnc_taction_set_player_house(HOUSE_GOOD as i32);
        let mut ev6 = TAction::new(TACTION_WIN);
        cnc_taction_set_data(ev6.raw() as *mut _, 4, HOUSE_GOOD as i64);
        assert!(ev6.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).FlagWinCalls, 1);
        let mut ev7 = TAction::new(TACTION_WIN);
        cnc_taction_set_data(ev7.raw() as *mut _, 4, HOUSE_BAD as i64);
        assert!(ev7.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).FlagLoseCalls, 1);

        // Build_INI_Entry format: "%d,%d,%d,%d".
        record_reset();
        let id = cnc_taction_add_teamtype(c"AlphaTeam".as_ptr());
        assert_eq!(id, 0);
        let tid = cnc_taction_add_triggertype(c"TrigA".as_ptr());
        assert_eq!(tid, 0);
        let ev8 = TAction::new(TACTION_CREATE_TEAM);
        cnc_taction_set_data(ev8.raw() as *mut _, 10, 0);
        cnc_taction_set_data(ev8.raw() as *mut _, 11, 0);
        cnc_taction_set_data(ev8.raw() as *mut _, 9, 42);
        let mut buf = [0i8; 64];
        ev8.build_ini_entry(buf.as_mut_ptr());
        assert_eq!(cstr(buf.as_ptr()), "4,0,0,42");

        // Read_INI default format via primed strtok.
        record_reset();
        let _id = cnc_taction_add_teamtype(c"AlphaTeam".as_ptr());
        cnc_taction_set_new_ini_format(2);
        let mut ev9 = TAction::new(TACTION_NONE);
        let text = CString::new("EVT,12,0,1,4567").unwrap();
        let mut buf = text.into_bytes_with_nul();
        cnc_taction_strtok_prime(buf.as_mut_ptr() as *mut c_char);
        ev9.read_ini();
        assert_eq!((*ev9.raw()).Action, TACTION_DESTROY_TRIGGER);
        assert_eq!((*ev9.raw()).Data.Value, 4567);
    }
}

#[test]
fn read_ini_value_feeds_operator_members() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        record_reset();
        cnc_taction_set_new_ini_format(2);
        // PLAY_MUSIC: Read_INI writes Data.Value; operator() must
        // read it back through Data.Theme (one union storage).
        let mut ev = TAction::new(TACTION_NONE);
        let text = CString::new("EVT,20,0,0,4").unwrap();
        let mut buf = text.into_bytes_with_nul();
        cnc_taction_strtok_prime(buf.as_mut_ptr() as *mut c_char);
        ev.read_ini();
        assert_eq!((*ev.raw()).Action, TACTION_PLAY_MUSIC);
        assert_eq!((*ev.raw()).Data.Value, 4);
        assert_eq!((*ev.raw()).Data.Theme, 4);
        assert!(ev.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).QueueSongCalls, 1);
        assert_eq!((*record_get()).LastSong, 4);
        // PLAY_SOUND (19): same flow through Data.Sound.
        record_reset();
        let mut ev2 = TAction::new(TACTION_NONE);
        let text2 = CString::new("EVT,19,0,0,9").unwrap();
        let mut buf2 = text2.into_bytes_with_nul();
        cnc_taction_strtok_prime(buf2.as_mut_ptr() as *mut c_char);
        ev2.read_ini();
        assert_eq!((*ev2.raw()).Action as i32, 19);
        assert_eq!((*ev2.raw()).Data.Sound, 9);
        assert!(ev2.call(HOUSE_GOOD, std::ptr::null_mut(), -1, 0));
        assert_eq!((*record_get()).SoundCalls, 1);
        assert_eq!((*record_get()).LastSound, 9);
    }
}
