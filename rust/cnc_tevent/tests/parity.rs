//! Parity pins for `REDALERT/TEVENT.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/tevent_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted stub tables.
//!
//! The globals are process-wide, so the scenario runs as one
//! sequential test.

use cnc_tevent::*;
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

        // Name table roundtrip + needs/attaches sweeps (shipped pins).
        assert_eq!(
            cstr(cnc_tevent_name_from_event(TEVENT_NONE as i32)),
            "-No Event-"
        );
        assert_eq!(
            cstr(cnc_tevent_name_from_event(TEVENT_CREDITS as i32)),
            "Credits exceed (x100)..."
        );
        assert_eq!(
            cstr(cnc_tevent_name_from_event(TEVENT_TIME as i32)),
            "Elapsed Time (1/10th min)..."
        );
        assert_eq!(
            cnc_tevent_event_from_name(c"Any Event".as_ptr()),
            TEVENT_ANY as i32
        );
        assert_eq!(
            cnc_tevent_event_from_name(c"any event".as_ptr()),
            TEVENT_ANY as i32
        );
        assert_eq!(
            cnc_tevent_event_from_name(std::ptr::null()),
            TEVENT_NONE as i32
        );
        assert_eq!(
            cnc_tevent_event_needs(TEVENT_CREDITS as i32),
            10 /* NEED_NUMBER */
        );
        assert_eq!(
            cnc_tevent_event_needs(TEVENT_LEAVES_MAP as i32),
            12 /* NEED_TEAM */
        );
        assert_eq!(
            cnc_tevent_event_needs(TEVENT_BUILD as i32),
            8 /* NEED_STRUCTURE */
        );
        assert_eq!(
            cnc_tevent_event_needs(TEVENT_NONE as i32),
            0 /* NEED_NONE */
        );
        assert_eq!(
            cnc_tevent_attaches_to(TEVENT_PLAYER_ENTERED as i32),
            3 /* ATTACH_CELL|ATTACH_OBJECT */
        );
        assert_eq!(cnc_tevent_attaches_to(TEVENT_CREDITS as i32), 8); // ATTACH_HOUSE
        assert_eq!(
            cnc_tevent_event_choice_event(TEVENT_CREDITS as i32),
            TEVENT_CREDITS as i32
        );

        // Credits event against the scripted house money.
        let mut ev = TEvent::new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(ev.raw() as *mut _, 6, 500);
        let td = TdEvent::new();
        cnc_tevent_house_set(HOUSE_GOOD as i32, 0, 499);
        assert!(!ev.call(td.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));
        cnc_tevent_house_set(HOUSE_GOOD as i32, 0, 500);
        assert!(ev.call(td.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));

        // Forced trips latch.
        let mut ev2 = TEvent::new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(ev2.raw() as *mut _, 6, 99999);
        let td2 = TdEvent::new();
        assert!(ev2.call(td2.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), true));
        assert!((*td2.raw()).IsTripped != 0);
        assert!(ev2.call(td2.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));

        // Time event: Reset arms Timer = Value * 90 ticks.
        let mut ev3 = TEvent::new(TEVENT_TIME);
        cnc_tevent_set_event_data(ev3.raw() as *mut _, 6, 2);
        let td3 = TdEvent::new();
        ev3.reset(td3.raw());
        assert_eq!((*td3.raw()).Timer.Value_, 180);
        assert!(!ev3.call(td3.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));
        cnc_tevent_set_td_timer(td3.raw() as *mut _, 0, 0);
        assert!(ev3.call(td3.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));

        // Global flag gate.
        let mut ev4 = TEvent::new(TEVENT_GLOBAL_SET);
        cnc_tevent_set_event_data(ev4.raw() as *mut _, 6, 3);
        let td4 = TdEvent::new();
        assert!(!ev4.call(td4.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));
        cnc_tevent_set_global_flag(3, 1);
        assert!(ev4.call(td4.raw(), TEVENT_NONE, HOUSE_GOOD, std::ptr::null(), false));

        // Build_INI_Entry format: "%d,%d,%d" event, team id, value.
        let id = cnc_tevent_add_teamtype(c"AlphaTeam".as_ptr());
        assert_eq!(id, 0);
        let ev5 = TEvent::new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(ev5.raw() as *mut _, 6, 42);
        cnc_tevent_set_event_data(ev5.raw() as *mut _, 7, 0);
        let mut buf = [0i8; 64];
        ev5.build_ini_entry(buf.as_mut_ptr());
        assert_eq!(cstr(buf.as_ptr()), "12,0,42");

        // Read_INI default format via primed strtok.
        record_reset();
        let id = cnc_tevent_add_teamtype(c"AlphaTeam".as_ptr());
        assert_eq!(id, 0);
        cnc_tevent_set_new_ini_format(2);
        let mut ev6 = TEvent::new(TEVENT_NONE);
        let text = CString::new("EVT,12,1,4567").unwrap();
        let mut buf = text.into_bytes_with_nul();
        cnc_tevent_strtok_prime(buf.as_mut_ptr() as *mut c_char);
        ev6.read_ini();
        assert_eq!((*ev6.raw()).Event, TEVENT_CREDITS);
        assert_eq!((*ev6.raw()).Data.Value, 4567);
    }
}
