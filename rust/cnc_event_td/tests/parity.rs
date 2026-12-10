//! Parity tests for `EventClass` (TIBERIANDAWN/EVENT.CPP), read off the
//! shipped TD unit and its stub closure.
//!
//! Everything goes through the safe API and the C ABI the differential
//! harness drives, so the values pinned here are the same values
//! `cpp/harness/event_td_diff.cpp` compares against the C++ extraction.
//! Tests serialise on one mutex: the world state is process-global.

use cnc_event_td::*;
use std::ffi::CString;
use std::os::raw::c_char;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serialized() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn setup(player: i32, frame: i32) -> *mut HouseClass {
    reset_world();
    set_frame(frame);
    set_player_house(player)
}

fn cstr(s: &str) -> *const c_char {
    CString::new(s).unwrap().into_raw()
}

fn text_of(p: *const c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(p) }
        .to_str()
        .unwrap()
        .to_owned()
}

fn field(p: *mut EventClass, f: i32) -> i64 {
    unsafe { cnc_event_td_get(p, f) }
}

const RTTI_UNIT_V: i32 = RTTIType_RTTI_UNIT as i32;
const RTTI_BUILDING_V: i32 = RTTIType_RTTI_BUILDING as i32;
const STRUCT_REFINERY_V: i32 = StructType_STRUCT_REFINERY as i32;

#[test]
fn shipped_constants_and_tables() {
    let _g = serialized();
    assert_eq!(EMPTY, 0);
    assert_eq!(PROCESS_TIME, 26);
    assert_eq!(LAST_EVENT, 27);
    assert_eq!(ANIM_BEACON, 79);
    assert_eq!(MISSION_ENTER, 6);
    assert_eq!(MISSION_GUARD_AREA, 9);
    assert_eq!(RADIO_HELLO, 2);
    assert_eq!(RADIO_OVER_OUT, 3);
    assert_eq!(THEME_NONE, -1);
    assert_eq!(SDLG_OPTIONS, 1);
    assert_eq!(KIND_CELL, 1);
    assert_eq!(KIND_TRIGGER, 10);
    assert_eq!(VoxType_VOX_CONTROL_EXIT, 11);
    assert_eq!(StructType_STRUCT_REFINERY, 7);

    let names = [
        "EMPTY",
        "ALLY",
        "MEGAMISSION",
        "IDLE",
        "SCATTER",
        "DESTRUCT",
        "DEPLOY",
        "PLACE",
        "OPTIONS",
        "GAMESPEED",
        "PRODUCE",
        "SUSPEND",
        "ABANDON",
        "PRIMARY",
        "SPECIAL_PLACE",
        "EXIT",
        "ANIMATION",
        "REPAIR",
        "SELL",
        "SPECIAL",
        "FRAMESYNC",
        "MESSAGE",
        "RESPONSE_TIME",
        "FRAMEINFO",
        "ARCHIVE",
        "TIMING",
        "PROCESS_TIME",
    ];
    for (i, want) in names.iter().enumerate() {
        assert_eq!(text_of(event_name(i)), *want, "name {i}");
    }
    // size_of(EventClass, Data.X) per index, over the stub layout (the
    // Linux host's `unsigned long` CRC widens FRAMEINFO to 16).
    let lengths = [
        0, 4, 8, 2, 2, 0, 0, 4, 0, 4, 8, 1, 1, 2, 8, 0, 12, 2, 2, 4, 0, 0, 1, 16, 4, 4, 2,
    ];
    for (i, want) in lengths.iter().enumerate() {
        assert_eq!(event_length(i) as i32, *want, "length {i}");
    }
    assert_eq!(std::mem::size_of::<SpecialClass>(), 4);
}

#[test]
fn constructors_stamp_id_frame_and_data() {
    let _g = serialized();
    setup(2, 1234);

    let d = new_default();
    assert_eq!(field(d, 0), EMPTY as i64);
    assert_eq!(field(d, 1), 0, "default ctor writes no frame");
    assert_eq!(field(d, 2), 0, "default ctor writes no id");
    destroy_event(d);

    let bits = SPECIAL_IS_VISIBLE_TARGET | (1 << 3);
    let s = new_special(special_from_bits(bits));
    assert_eq!(field(s, 0), SPECIAL as i64);
    assert_eq!(field(s, 1), 1234);
    assert_eq!(field(s, 2), 2);
    assert_eq!(unsafe { cnc_event_td_data_options_bits(s) }, bits);
    destroy_event(s);

    let t = new_target(REPAIR, 0x1234);
    assert_eq!(field(t, 0), REPAIR as i64);
    assert_eq!(field(t, 2), 2);
    assert_eq!(unsafe { cnc_event_td_data_target(t) }, 0x1234);
    destroy_event(t);

    let g = new_general(GAMESPEED, -77);
    assert_eq!(unsafe { cnc_event_td_data_general(g) }, -77);
    destroy_event(g);

    let n = new_navcom(ARCHIVE, 5, 77);
    assert_eq!(unsafe { cnc_event_td_data_navcom_whom(n) }, 5);
    assert_eq!(unsafe { cnc_event_td_data_navcom_where(n) }, 77);
    destroy_event(n);

    let m = new_megamission(3, MISSION_GUARD_AREA, 9, 11);
    assert_eq!(field(m, 0), MEGAMISSION as i64);
    assert_eq!(unsafe { cnc_event_td_data_mega_whom(m) }, 3);
    assert_eq!(
        unsafe { cnc_event_td_data_mega_mission(m) },
        MISSION_GUARD_AREA as i32
    );
    assert_eq!(unsafe { cnc_event_td_data_mega_target(m) }, 9);
    assert_eq!(unsafe { cnc_event_td_data_mega_destination(m) }, 11);
    destroy_event(m);

    let sp = new_specific(PRODUCE, RTTIType_RTTI_UNIT, 42);
    assert_eq!(unsafe { cnc_event_td_data_specific_type(sp) }, RTTI_UNIT_V);
    assert_eq!(unsafe { cnc_event_td_data_specific_id(sp) }, 42);
    destroy_event(sp);

    let pl = new_place(PLACE, RTTIType_RTTI_BUILDING, 300);
    assert_eq!(unsafe { cnc_event_td_data_place_type(pl) }, RTTI_BUILDING_V);
    assert_eq!(unsafe { cnc_event_td_data_place_cell(pl) }, 300);
    destroy_event(pl);

    let spl = new_special_place(SPECIAL_PLACE, 2, 55);
    assert_eq!(unsafe { cnc_event_td_data_special_id(spl) }, 2);
    assert_eq!(unsafe { cnc_event_td_data_special_cell(spl) }, 55);
    destroy_event(spl);

    let a = new_anim(ANIM_BEACON, HOUSE_GOOD, 0x1234, 5);
    assert_eq!(field(a, 0), ANIMATION as i64);
    assert_eq!(
        unsafe { cnc_event_td_data_anim_what(a) },
        ANIM_BEACON as i32
    );
    assert_eq!(
        unsafe { cnc_event_td_data_anim_owner(a) },
        HOUSE_GOOD as i32
    );
    assert_eq!(unsafe { cnc_event_td_data_anim_where(a) }, 0x1234);
    assert_eq!(unsafe { cnc_event_td_data_anim_visible(a) }, 5);
    destroy_event(a);
}

#[test]
fn equality_is_whole_object_memcmp() {
    let _g = serialized();
    setup(1, 50);
    let a = new_target(REPAIR, 7);
    let b = new_target(REPAIR, 7);
    let c = new_target(REPAIR, 8);
    let d = new_general(REPAIR, 0x10007);
    assert!(unsafe { events_equal(a, b) });
    assert!(!unsafe { events_equal(a, c) });
    assert!(!unsafe { events_equal(a, d) });
    destroy_event(a);
    destroy_event(b);
    destroy_event(c);
    destroy_event(d);
}

#[test]
fn execute_archive_sets_archive_target_only_when_active() {
    let _g = serialized();
    setup(0, 10);
    let techno = techno_new();
    register_techno(5, techno);
    let ev = new_navcom(ARCHIVE, 5, 77);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 4) },
        0,
        "inactive: untouched"
    );
    unsafe { cnc_event_td_techno_set(techno, 1, 1) };
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_techno_get(techno, 4) }, 77);
    destroy_event(ev);
}

#[test]
fn execute_ally_toggles_on_the_mask() {
    let _g = serialized();
    let h0 = setup(0, 10);
    let h1 = house_ptr(1);
    unsafe {
        cnc_event_td_house_set(h1, 1, 1);
        cnc_event_td_house_set(h0, 2, 1 << 1);
    }
    let ev = new_general(ALLY, 1);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_house_get(h0, 6) },
        1,
        "was ally: Make_Enemy"
    );
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 7) }, 1);
    assert_eq!(
        unsafe { cnc_event_td_house_get(h0, 2) },
        0,
        "mask bit cleared"
    );
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_house_get(h0, 4) },
        1,
        "now foe: Make_Ally"
    );
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 2) }, 1 << 1);
    destroy_event(ev);
}

#[test]
fn execute_destruct_and_special() {
    let _g = serialized();
    let h0 = setup(0, 10);
    unsafe {
        cnc_event_td_house_set_name(h0, cstr("GDI"));
        cnc_event_td_house_set(h0, 0, 2);
        cnc_event_td_mplayer_color_set(2, 77);
    }
    let ev = new_type(DESTRUCT);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 8) }, 1, "Flag_To_Die");
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 3) }, 1, "Resigned");
    assert_eq!(
        text_of(cnc_event_td_debug_last()),
        "C&C95 - Resignation packet received\n"
    );
    destroy_event(ev);

    let bits = SPECIAL_IS_VISIBLE_TARGET | (1 << 3);
    let ev = new_special(special_from_bits(bits));
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_special_bits(), bits);
    assert_eq!(cnc_event_td_text_string_last(), 686);
    assert_eq!(cnc_event_td_messages_calls(), 1);
    assert_eq!(cnc_event_td_messages_last_color(), 77);
    assert_eq!(cnc_event_td_messages_last_style(), 0x4046);
    assert_eq!(cnc_event_td_messages_last_timeout(), 1200);
    assert_eq!(
        text_of(cnc_event_td_messages_last_text()),
        "GDI changed game options!"
    );
    assert_eq!(cnc_event_td_map_redraw_calls(), 1);
    assert_eq!(cnc_event_td_map_last_redraw(), 0);
    destroy_event(ev);
}

#[test]
fn execute_repair_sell_place_produce_family() {
    let _g = serialized();
    let h0 = setup(0, 10);
    let h1 = house_ptr(1);
    unsafe { cnc_event_td_house_set(h1, 1, 1) };
    let techno = techno_new();
    unsafe {
        cnc_event_td_techno_set(techno, 1, 1);
        cnc_event_td_techno_set_house(techno, h0);
    }
    register_techno(5, techno);

    let ev = new_target(REPAIR, 5);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_techno_get(techno, 5) }, 1, "Repair");
    destroy_event(ev);

    let ev = new_target(SELL, 5);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 6) },
        1,
        "Sell_Back"
    );
    destroy_event(ev);

    // Enemy-owned techno: sell falls through to the cell test.
    unsafe { cnc_event_td_techno_set_house(techno, h1) };
    let ev = new_target(SELL, 5);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 6) },
        1,
        "no second Sell_Back"
    );
    assert_eq!(
        unsafe { cnc_event_td_house_get(h0, 9) },
        0,
        "not a cell target"
    );
    destroy_event(ev);

    let cell_target = ((KIND_CELL as u16) << 12) | 9;
    let ev = new_target(SELL, cell_target);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 9) }, 1, "Sell_Wall");
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 10) }, 9);
    destroy_event(ev);

    let ev = new_place(PLACE, RTTIType_RTTI_BUILDING, 300);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 11) }, 1);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 12) }, RTTI_BUILDING_V);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 13) }, 300);
    destroy_event(ev);

    let ev = new_specific(PRODUCE, RTTIType_RTTI_UNIT, 42);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 14) }, 1);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 15) }, RTTI_UNIT_V);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 16) }, 42);
    destroy_event(ev);

    let ev = new_specific(SUSPEND, RTTIType_RTTI_UNIT, 0);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 17) }, 1);
    destroy_event(ev);

    let ev = new_specific(ABANDON, RTTIType_RTTI_UNIT, 0);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 19) }, 1);
    destroy_event(ev);

    let ev = new_special_place(SPECIAL_PLACE, 2, 55);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 21) }, 1);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 22) }, 2);
    assert_eq!(unsafe { cnc_event_td_house_get(h0, 23) }, 55);
    destroy_event(ev);
}

#[test]
fn execute_primary_toggles_only_active_buildings() {
    let _g = serialized();
    setup(0, 10);
    let b = building_new();
    register_building(4, b);
    let ev = new_target(PRIMARY, 4);
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_building_get(b, 3) }, 0);
    unsafe { cnc_event_td_building_set(b, 1, 1) };
    unsafe { execute(ev) };
    assert_eq!(unsafe { cnc_event_td_building_get(b, 3) }, 1);
    destroy_event(ev);
}

#[test]
fn execute_megamission_guard_area_clicks_and_detaches() {
    let _g = serialized();
    let h0 = setup(0, 10);
    let h1 = house_ptr(1);
    unsafe {
        cnc_event_td_house_set(h1, 1, 1);
        cnc_event_td_house_set(h0, 2, 1 << 1);
    }
    let techno = techno_new();
    let team = team_new();
    unsafe {
        cnc_event_td_techno_set(techno, 0, RTTI_UNIT_V as i64);
        cnc_event_td_techno_set(techno, 1, 1);
        cnc_event_td_techno_set_house(techno, h1);
        cnc_event_td_foot_set_team(cnc_event_td_techno_as_foot(techno), team);
    }
    register_techno(5, techno);
    let object = object_new();
    unsafe { cnc_event_td_object_set_rtti(object, RTTI_BUILDING_V) };
    register_object(9, object);

    let ev = new_megamission(5, MISSION_GUARD_AREA, 9, 11);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 17) },
        1,
        "transmit"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 18) },
        RADIO_OVER_OUT as i64
    );
    assert_eq!(
        unsafe { cnc_event_td_team_removed(team) },
        1,
        "foot detached from team"
    );
    assert_eq!(
        unsafe { cnc_event_td_object_clicked_calls(object) },
        1,
        "allied click recorded"
    );
    assert_eq!(unsafe { cnc_event_td_object_last_clicked_by(object) }, 0);
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 7) },
        1,
        "assign mission"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 8) },
        MISSION_GUARD_AREA as i64
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 4) },
        9,
        "archive = target"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 9) },
        1,
        "assign target calls"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 10) },
        0,
        "target cleared"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 12) },
        9,
        "destination = target"
    );
    destroy_event(ev);
}

#[test]
fn execute_megamission_enter_refinery_hellos() {
    let _g = serialized();
    setup(0, 10);
    let techno = techno_new();
    unsafe {
        cnc_event_td_techno_set(techno, 0, RTTI_UNIT_V as i64);
        cnc_event_td_techno_set(techno, 1, 1);
        cnc_event_td_techno_set(techno, 3, 1); // tethered: no OVER_OUT
    }
    register_techno(5, techno);
    let building = building_new();
    unsafe {
        cnc_event_td_building_set(building, 0, RTTI_BUILDING_V as i64);
        cnc_event_td_building_set(building, 2, STRUCT_REFINERY_V as i64);
    }
    register_building(9, building);
    register_object(9, unsafe { cnc_event_td_building_as_object(building) });

    let ev = new_megamission(5, MISSION_ENTER, 9, 0);
    unsafe { execute(ev) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 17) },
        1,
        "only the HELLO transmit"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 18) },
        RADIO_HELLO as i64
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_transmit_target(techno) },
        building as usize
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 12) },
        0,
        "destination cleared"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 11) },
        1,
        "assign destination ran"
    );
    destroy_event(ev);
}

#[test]
fn execute_idle_scatter_gates() {
    let _g = serialized();
    setup(0, 10);
    let techno = techno_new();
    register_techno(5, techno);
    let idle = new_target(IDLE, 5);
    let scatter = new_target(SCATTER, 5);
    unsafe { execute(idle) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 13) },
        0,
        "inactive idle skipped"
    );
    unsafe { cnc_event_td_techno_set(techno, 1, 1) };
    unsafe { execute(idle) };
    assert_eq!(unsafe { cnc_event_td_techno_get(techno, 13) }, 1);
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 11) },
        1,
        "assign destination ran"
    );
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 9) },
        1,
        "assign target ran"
    );
    unsafe { cnc_event_td_techno_set(techno, 2, 1) };
    unsafe { execute(scatter) };
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 14) },
        0,
        "limbo scatter skipped"
    );
    unsafe { cnc_event_td_techno_set(techno, 2, 0) };
    unsafe { execute(scatter) };
    assert_eq!(unsafe { cnc_event_td_techno_get(techno, 14) }, 1);
    assert_eq!(
        unsafe { cnc_event_td_techno_get(techno, 16) },
        1,
        "forced scatter"
    );
    destroy_event(idle);
    destroy_event(scatter);
}

#[test]
fn execute_animation_beacon_kill_time() {
    let _g = serialized();
    setup(0, 10);
    let ev = new_anim(ANIM_BEACON, HOUSE_GOOD, 0x1234, 5);
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_anim_created(), 1);
    assert_eq!(cnc_event_td_anim_last_type(), ANIM_BEACON as i32);
    assert_eq!(cnc_event_td_anim_last_coord(), 0x1234);
    assert_eq!(cnc_event_td_anim_last_owner(), HOUSE_GOOD as i32);
    assert_eq!(cnc_event_td_anim_last_visible(), 5);
    assert_eq!(cnc_event_td_anim_kill_calls(), 1);
    assert_eq!(
        cnc_event_td_anim_last_kill_time(),
        1_000_000u64 + (3u64 << 32) + 300_000_000u64
    );
    assert_eq!(cnc_event_td_time_calls(), 1);
    destroy_event(ev);

    // Visible-target special: visibility flags become -1.
    reset_world();
    set_player_house(0);
    cnc_event_td_special_set_bits(SPECIAL_IS_VISIBLE_TARGET);
    let ev = new_anim(0, HOUSE_BAD, 7, 5);
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_anim_last_visible(), u32::MAX);
    assert_eq!(cnc_event_td_anim_kill_calls(), 0, "not a beacon");
    destroy_event(ev);
}

#[test]
fn execute_exit_options_gamespeed() {
    let _g = serialized();
    setup(0, 10);
    set_game_active(true);
    let ev = new_type(EXIT);
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_theme_queue_calls(), 1);
    assert_eq!(cnc_event_td_theme_last_song(), THEME_NONE as i32);
    assert_eq!(cnc_event_td_stop_calls(), 1);
    assert_eq!(cnc_event_td_speak_calls(), 1);
    assert_eq!(cnc_event_td_last_vox(), 11);
    assert_eq!(cnc_event_td_game_active_get(), 0);
    destroy_event(ev);

    let ev = new_type(OPTIONS);
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_special_dialog_get(), SDLG_OPTIONS as i32);
    destroy_event(ev);

    let ev = new_general(GAMESPEED, 9);
    unsafe { execute(ev) };
    assert_eq!(cnc_event_td_options_game_speed_get(), 9);
    destroy_event(ev);
}

#[test]
fn execute_timing_family() {
    let _g = serialized();
    setup(0, 100);

    let ev = new_type(RESPONSE_TIME);
    unsafe {
        cnc_event_td_set_data_frameinfo_delay(ev, 7);
        execute(ev);
    }
    assert_eq!(cnc_event_td_mplayer_max_ahead_get(), 7);
    assert_eq!(
        text_of(cnc_event_td_debug_last()),
        "C&C95 - Changing MaxAhead to 7 frames\n"
    );
    destroy_event(ev);

    let ev = new_type(TIMING);
    unsafe {
        cnc_event_td_set_data_timing(ev, 30, 12);
        execute(ev);
    }
    assert_eq!(cnc_event_td_new_max_ahead1_get(), 100);
    assert_eq!(cnc_event_td_new_max_ahead2_get(), 112);
    assert_eq!(cnc_event_td_desired_frame_rate_get(), 30);
    assert_eq!(cnc_event_td_mplayer_max_ahead_get(), 12);
    destroy_event(ev);

    // A smaller MaxAhead does not stamp the reschedule window.
    let ev = new_type(TIMING);
    unsafe {
        cnc_event_td_set_data_timing(ev, 30, 4);
        execute(ev);
    }
    assert_eq!(cnc_event_td_new_max_ahead1_get(), 100, "window unchanged");
    assert_eq!(cnc_event_td_mplayer_max_ahead_get(), 4);
    destroy_event(ev);

    // WChat heartbeat breakage: +8400/4200 = +2.
    cnc_event_td_special_set_bits(SPECIAL_IS_FROM_WCHAT);
    cnc_event_td_dde_heartbeat_set(8400);
    let ev = new_type(TIMING);
    unsafe {
        cnc_event_td_set_data_timing(ev, 30, 4);
        execute(ev);
    }
    assert_eq!(cnc_event_td_mplayer_max_ahead_get(), 6);
    destroy_event(ev);
}

#[test]
fn execute_process_time_and_invalid_type() {
    let _g = serialized();
    setup(0, 10);
    cnc_event_td_mplayer_count_set(2);
    cnc_event_td_mplayer_id_set(1, 9);
    let ev = new_type(PROCESS_TIME);
    unsafe {
        cnc_event_td_set(ev, 4, 9);
        cnc_event_td_set_data_process_time(ev, 0x123);
        execute(ev);
    }
    assert_eq!(cnc_event_td_their_process_time(1), 0x123);
    assert_eq!(cnc_event_td_their_process_time(0), 0);
    destroy_event(ev);

    let ev = new_type(PROCESS_TIME);
    unsafe {
        cnc_event_td_set(ev, 4, 8);
        cnc_event_td_set_data_process_time(ev, 0x777);
        execute(ev);
    }
    assert_eq!(
        cnc_event_td_their_process_time(1),
        0x123,
        "unknown player ignored"
    );
    destroy_event(ev);

    let before = cnc_event_td_debug_calls();
    let ev = new_default();
    unsafe {
        cnc_event_td_set(ev, 0, 30);
        cnc_event_td_set(ev, 4, 3);
        execute(ev);
    }
    assert!(
        cnc_event_td_debug_calls() >= before + 4,
        "packet dump printed"
    );
    assert_eq!(text_of(cnc_event_td_debug_last()), "\tMPlayer ID = 3\n");
    destroy_event(ev);
}
