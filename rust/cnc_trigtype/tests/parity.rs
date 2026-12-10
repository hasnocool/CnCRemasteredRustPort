// The shipped values and behaviours, read off the shipped function, not
// guessed: `REDALERT/TRIGTYPE.CPP:71-2126`, `TRIGTYPE.H:56-140`,
// `TEVENT.H:33-160`/`TEVENT.CPP:486-551,677-766`,
// `TACTION.H:33-130`/`TACTION.CPP:197-276`, `TYPE.H:50-110` and
// `DEFINES.H:421-456,557,587,605-617`. The event/action token parsers and
// `Attaches_To(TEventType)` are the narrowed reproductions declared in
// `cpp/extracted/trigtype/trigtypestub.h`; the module's own control flow
// is what these tests pin.

use std::ffi::{CStr, CString};

use cnc_trigtype::{
    as_target, attaches_to, attaches_to_event, build_ini_entry, count, create, delete, detach,
    fill_in, from_name, id, ini_delete, ini_new, init, logical_id, new_ini_format, ptr, read_ini,
    set_new_ini_format, team_add, team_clear, team_count, team_logical, team_ptr, write_ini,
    AttachType_ATTACH_CELL, AttachType_ATTACH_GENERAL, AttachType_ATTACH_HOUSE,
    AttachType_ATTACH_MAP, AttachType_ATTACH_NONE, AttachType_ATTACH_OBJECT, HousesType_HOUSE_NONE,
    HousesType_HOUSE_SPAIN, MultiStyleType_MULTI_AND, MultiStyleType_MULTI_LINKED,
    MultiStyleType_MULTI_ONLY, MultiStyleType_MULTI_OR, TriggerTypeClass_PersistantType_PERSISTANT,
    TriggerTypeClass_PersistantType_SEMIPERSISTANT, TriggerTypeClass_PersistantType_VOLATILE,
    ATTACH_MAP, RTTI_TEAM, RTTI_TRIGGERTYPE, TACTION_ALLOWWIN, TEVENT_ANY, TEVENT_LEAVES_MAP,
};

/// The pools and the format counter are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset_world() {
    init();
    team_clear();
    set_new_ini_format(0);
}

fn cstring(text: &str) -> CString {
    CString::new(text).unwrap()
}

fn ini_name(pointer: *const cnc_trigtype::TriggerTypeClass) -> String {
    unsafe {
        let name = cnc_trigtype::TriggerTypeClass::Name(pointer);
        CStr::from_ptr(name).to_string_lossy().into_owned()
    }
}

fn event_field(pointer: *const cnc_trigtype::TriggerTypeClass, which: i32, field: i32) -> i64 {
    unsafe { cnc_trigtype::cnc_trigtype_event_field(pointer, which, field) }
}

fn action_field(pointer: *const cnc_trigtype::TriggerTypeClass, which: i32, field: i32) -> i64 {
    unsafe { cnc_trigtype::cnc_trigtype_action_field(pointer, which, field) }
}

#[test]
fn the_shipped_enumerations_are_pinned() {
    let _guard = serial();
    assert_eq!(RTTI_TEAM, 20);
    assert_eq!(RTTI_TRIGGERTYPE, 27);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_SPAIN, 0);
    assert_eq!(TEVENT_ANY, 8);
    assert_eq!(TEVENT_LEAVES_MAP, 23);
    assert_eq!(TACTION_ALLOWWIN, 15);
    assert_eq!(AttachType_ATTACH_NONE, 0);
    assert_eq!(AttachType_ATTACH_CELL, 0x01);
    assert_eq!(AttachType_ATTACH_OBJECT, 0x02);
    assert_eq!(ATTACH_MAP, 0x04);
    assert_eq!(AttachType_ATTACH_HOUSE, 0x08);
    assert_eq!(AttachType_ATTACH_GENERAL, 0x10);
    assert_eq!(cnc_trigtype::ATTACH_TEAM, 0x20);
    assert_eq!(MultiStyleType_MULTI_ONLY, 0);
    assert_eq!(MultiStyleType_MULTI_AND, 1);
    assert_eq!(MultiStyleType_MULTI_OR, 2);
    assert_eq!(MultiStyleType_MULTI_LINKED, 3);
    assert_eq!(TriggerTypeClass_PersistantType_VOLATILE, 0);
    assert_eq!(TriggerTypeClass_PersistantType_SEMIPERSISTANT, 1);
    assert_eq!(TriggerTypeClass_PersistantType_PERSISTANT, 2);
    assert_eq!(cnc_trigtype::TXT_NONE, 0);
}

#[test]
fn a_fresh_type_is_at_the_shipped_defaults() {
    let _guard = serial();
    reset_world();
    let first = create();
    assert!(!first.is_null());
    assert_eq!(count(), 1);
    assert_eq!(id(first), 0);
    assert_eq!(ptr(0), first);
    unsafe {
        assert_eq!((*first).RTTI, RTTI_TRIGGERTYPE);
        assert_eq!((*first).ID, 0);
        assert_eq!((*first).FullName, cnc_trigtype::TXT_NONE);
        assert_eq!(ini_name(first), "x");
        assert_eq!((*first).IsActive, 1);
        assert_eq!(
            (*first).IsPersistant,
            TriggerTypeClass_PersistantType_VOLATILE
        );
        assert_eq!((*first).House, HousesType_HOUSE_SPAIN);
        assert_eq!((*first).EventControl, MultiStyleType_MULTI_ONLY);
        assert_eq!((*first).ActionControl, MultiStyleType_MULTI_ONLY);
    }
    assert_eq!(event_field(first, 0, 0), 0);
    assert_eq!(event_field(first, 0, 1), -1);
    assert_eq!(event_field(first, 0, 2), 0);
    assert_eq!(event_field(first, 1, 0), 0);
    assert_eq!(event_field(first, 1, 1), -1);
    assert_eq!(event_field(first, 1, 2), 0);
    assert_eq!(action_field(first, 0, 0), 0);
    assert_eq!(action_field(first, 0, 1), -1);
    assert_eq!(action_field(first, 0, 2), -1);
    assert_eq!(action_field(first, 0, 3), -1);
    assert_eq!(action_field(first, 1, 0), 0);
    assert_eq!(action_field(first, 1, 3), -1);
    // The second allocation takes the next pool slot.
    let second = create();
    assert_eq!(count(), 2);
    assert_eq!(id(second), 1);
    assert_eq!(ptr(1), second);
    unsafe {
        assert_eq!((*second).ID, 1);
    }
    // Deleting compacts the pool; the surviving ID field is untouched.
    unsafe { delete(first) };
    assert_eq!(count(), 1);
    assert_eq!(ptr(0), second);
    assert_eq!(id(second), 0);
    unsafe {
        assert_eq!((*second).ID, 1);
        assert_eq!((*second).IsActive, 1);
    }
    unsafe { delete(second) };
    assert_eq!(count(), 0);
}

#[test]
fn as_target_and_from_name_follow_the_pool() {
    let _guard = serial();
    reset_world();
    let first = create();
    let second = create();
    unsafe {
        cnc_trigtype::TriggerTypeClass::Set_Name(first, cstring("Alpha").as_ptr());
        cnc_trigtype::TriggerTypeClass::Set_Name(second, cstring("beta").as_ptr());
    }
    assert_eq!(unsafe { as_target(first) }, (27 << 24) | 0);
    assert_eq!(unsafe { as_target(second) }, (27 << 24) | 1);
    assert_eq!(unsafe { from_name(cstring("ALPHA").as_ptr()) }, first);
    assert_eq!(unsafe { from_name(cstring("Beta").as_ptr()) }, second);
    assert!(unsafe { from_name(cstring("gamma").as_ptr()) }.is_null());
    assert!(unsafe { from_name(std::ptr::null()) }.is_null());
    unsafe { delete(first) };
    unsafe { delete(second) };
}

#[test]
fn attaches_to_ors_the_second_event_unless_multi_only() {
    let _guard = serial();
    reset_world();
    let type_ = create();
    unsafe {
        // TEVENT_ANY (8) attaches to cell|object|map|house|general.
        (*type_).Event1.Event = TEVENT_ANY;
        (*type_).Event2.Event = 13; // TEVENT_TIME: general only.
        (*type_).EventControl = MultiStyleType_MULTI_ONLY;
    }
    assert_eq!(
        unsafe { attaches_to(type_) },
        AttachType_ATTACH_CELL
            | AttachType_ATTACH_OBJECT
            | AttachType_ATTACH_MAP
            | AttachType_ATTACH_HOUSE
            | AttachType_ATTACH_GENERAL
    );
    assert_eq!(unsafe { attaches_to(type_) }, unsafe {
        attaches_to_event(TEVENT_ANY)
    });
    unsafe {
        (*type_).Event1.Event = 0; // TEVENT_NONE: cell|object.
        (*type_).EventControl = MultiStyleType_MULTI_AND;
    }
    assert_eq!(
        unsafe { attaches_to(type_) },
        AttachType_ATTACH_CELL | AttachType_ATTACH_OBJECT | AttachType_ATTACH_GENERAL
    );
    // A plain event with no attachments.
    unsafe {
        (*type_).Event1.Event = 12; // TEVENT_CREDITS: house.
        (*type_).Event2.Event = 12;
        (*type_).EventControl = MultiStyleType_MULTI_OR;
    }
    assert_eq!(unsafe { attaches_to(type_) }, AttachType_ATTACH_HOUSE);
    unsafe { delete(type_) };
}

#[test]
fn detach_clears_only_the_matching_references() {
    let _guard = serial();
    reset_world();
    assert_eq!(team_add(cstring("TEAM_A").as_ptr()), 0);
    assert_eq!(team_add(cstring("TEAM_B").as_ptr()), 1);
    let type_ = create();
    let other = create();
    unsafe {
        cnc_trigtype::cnc_trigtype_set_action(type_, 0, 15, 0, 1, 99);
        cnc_trigtype::cnc_trigtype_set_action(type_, 1, 1, 1, 0, -1);
    }
    // A team target for TEAM_B clears only Action2's team.
    let team_target = ((RTTI_TEAM as i32) << 24) | 1;
    unsafe { detach(type_, team_target, true) };
    assert_eq!(action_field(type_, 0, 1), 0);
    assert_eq!(action_field(type_, 1, 1), -1);
    assert_eq!(action_field(type_, 0, 2), 1);
    // A trigger-type target for `other` (pool index 1) clears only
    // Action1's trigger.
    let type_target = unsafe { as_target(other) };
    unsafe { detach(type_, type_target, false) };
    assert_eq!(action_field(type_, 0, 2), -1);
    assert_eq!(action_field(type_, 1, 2), 0);
    unsafe {
        delete(type_);
        delete(other);
    }
}

#[test]
fn fill_in_default_format_reads_every_token() {
    let _guard = serial();
    reset_world();
    set_new_ini_format(2);
    let type_ = create();
    let name = cstring("TRIG1");
    let mut entry = cstring("2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1");
    unsafe {
        fill_in(type_, name.as_ptr().cast_mut(), entry.as_ptr().cast_mut());
        assert_eq!(
            (*type_).IsPersistant,
            TriggerTypeClass_PersistantType_PERSISTANT
        );
        assert_eq!((*type_).House, 3);
        assert_eq!((*type_).EventControl, MultiStyleType_MULTI_AND);
        assert_eq!((*type_).ActionControl, MultiStyleType_MULTI_OR);
    }
    assert_eq!(ini_name(type_), "TRIG1");
    assert_eq!(event_field(type_, 0, 0), 8);
    assert_eq!(event_field(type_, 0, 1), 1);
    assert_eq!(event_field(type_, 0, 2), 42);
    assert_eq!(event_field(type_, 1, 0), 6);
    assert_eq!(event_field(type_, 1, 1), 0);
    assert_eq!(event_field(type_, 1, 2), -7);
    assert_eq!(action_field(type_, 0, 0), 15);
    assert_eq!(action_field(type_, 0, 1), 2);
    assert_eq!(action_field(type_, 0, 2), 3);
    assert_eq!(action_field(type_, 0, 3), 99);
    assert_eq!(action_field(type_, 1, 0), 0);
    assert_eq!(action_field(type_, 1, 1), 0);
    assert_eq!(action_field(type_, 1, 2), 0);
    assert_eq!(action_field(type_, 1, 3), -1);
    unsafe { delete(type_) };
}

#[test]
fn fill_in_old_format_resolves_teams_and_stores_trigger_names() {
    let _guard = serial();
    reset_world();
    assert_eq!(team_add(cstring("TEAM_A").as_ptr()), 0);
    assert_eq!(team_add(cstring("TEAM_B").as_ptr()), 1);
    set_new_ini_format(0);
    let type_ = create();
    let name = cstring("TRIG1");
    // Header, then per event: event,skip,skip,team,data,skip; per
    // action: action,team,trigger-name,data.
    let mut entry =
        cstring("1,2,0,3,8,x,x,TEAM_B,42,x,6,x,x,TEAM_A,-7,x,15,TEAM_A,OTHER,99,1,TEAM_B,TRIG1,-1");
    unsafe {
        fill_in(type_, name.as_ptr().cast_mut(), entry.as_ptr().cast_mut());
        assert_eq!(
            (*type_).IsPersistant,
            TriggerTypeClass_PersistantType_SEMIPERSISTANT
        );
        assert_eq!((*type_).House, 2);
    }
    assert_eq!(event_field(type_, 0, 0), 8);
    assert_eq!(event_field(type_, 0, 1), 1);
    assert_eq!(event_field(type_, 0, 2), 42);
    assert_eq!(event_field(type_, 1, 0), 6);
    assert_eq!(event_field(type_, 1, 1), 0);
    assert_eq!(event_field(type_, 1, 2), -7);
    assert_eq!(action_field(type_, 0, 0), 15);
    assert_eq!(action_field(type_, 0, 1), 0);
    assert_eq!(action_field(type_, 0, 3), 99);
    // The trigger references are the strdup'd names, not yet resolved.
    for (which, expected) in [(0, "OTHER"), (1, "TRIG1")] {
        let raw = action_field(type_, which, 2);
        assert_ne!(raw, 0);
        let text = unsafe { CStr::from_ptr(raw as *const std::ffi::c_char) };
        assert_eq!(text.to_str().unwrap(), expected);
        // The harness-side C++ build frees through the same heap; the
        // Rust side releases through the shim.
        unsafe { cnc_trigtype::libcshim::cnc_free(raw as *mut std::ffi::c_void) };
    }
    unsafe { delete(type_) };
}

fn ini_put(ini: *mut cnc_trigtype::CCINIClass, section: &str, entry: &str, value: &str) {
    let section = cstring(section);
    let entry = cstring(entry);
    let value = cstring(value);
    unsafe {
        cnc_trigtype::cnc_trigtype_ini_put(ini, section.as_ptr(), entry.as_ptr(), value.as_ptr());
    }
}

fn ini_get(ini: *mut cnc_trigtype::CCINIClass, section: &str, entry: &str) -> String {
    let section = cstring(section);
    let entry = cstring(entry);
    let mut buffer = vec![0i8; 512];
    unsafe {
        cnc_trigtype::cnc_trigtype_ini_get(
            ini,
            section.as_ptr(),
            entry.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
        );
        CStr::from_ptr(buffer.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

#[test]
fn read_ini_default_format_builds_the_pool() {
    let _guard = serial();
    reset_world();
    set_new_ini_format(2);
    let ini = ini_new();
    ini_put(
        ini,
        "Trigs",
        "TRIG1",
        "2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1",
    );
    ini_put(ini, "Trigs", "TRIG2", "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0");
    unsafe { read_ini(ini) };
    assert_eq!(count(), 2);
    let first = ptr(0);
    let second = ptr(1);
    assert_eq!(ini_name(first), "TRIG1");
    assert_eq!(ini_name(second), "TRIG2");
    assert_eq!(event_field(first, 0, 0), 8);
    assert_eq!(action_field(first, 0, 2), 3);
    assert_eq!(event_field(second, 0, 0), 0);
    assert_eq!(action_field(second, 1, 3), 0);
    // Format >= 2 has no fixup: the raw trigger IDs stay as read.
    assert_eq!(action_field(first, 0, 5), -1);
    unsafe {
        ini_delete(ini);
        delete(first);
        delete(second);
    }
}

#[test]
fn read_ini_old_format_fixes_up_trigger_names() {
    let _guard = serial();
    reset_world();
    assert_eq!(team_add(cstring("TEAM_A").as_ptr()), 0);
    set_new_ini_format(0);
    let ini = ini_new();
    // TRIG1's Action1 points at TRIG2 by name; TRIG2's Action2 at TRIG1.
    ini_put(
        ini,
        "Trigs",
        "TRIG1",
        "2,3,1,2,8,x,x,TEAM_A,42,x,6,x,x,TEAM_A,-7,x,15,TEAM_A,TRIG2,99,1,TEAM_A,TRIG1,-1",
    );
    ini_put(
        ini,
        "Trigs",
        "TRIG2",
        "0,0,0,0,0,x,x,TEAM_A,0,x,0,x,x,TEAM_A,0,x,0,TEAM_A,TEAM_A,0,0,TEAM_A,TRIG1,0",
    );
    unsafe { read_ini(ini) };
    assert_eq!(count(), 2);
    let first = ptr(0);
    let second = ptr(1);
    assert_eq!(ini_name(first), "TRIG1");
    assert_eq!(ini_name(second), "TRIG2");
    // The fixup resolved the names to pool indices.
    assert_eq!(action_field(first, 0, 2), 1);
    assert_eq!(action_field(first, 1, 2), 0);
    assert_eq!(action_field(first, 0, 5), 1);
    assert_eq!(action_field(second, 1, 2), 0);
    assert_eq!(logical_id(first), 0);
    assert_eq!(logical_id(second), 1);
    unsafe {
        ini_delete(ini);
        delete(first);
        delete(second);
    }
}

#[test]
fn write_ini_round_trips_through_build_ini_entry() {
    let _guard = serial();
    reset_world();
    set_new_ini_format(2);
    assert_eq!(team_add(cstring("TEAM_A").as_ptr()), 0);
    assert_eq!(team_add(cstring("TEAM_B").as_ptr()), 1);
    let first = create();
    let second = create();
    unsafe {
        cnc_trigtype::TriggerTypeClass::Set_Name(first, cstring("TRIG1").as_ptr());
        cnc_trigtype::TriggerTypeClass::Set_Name(second, cstring("TRIG2").as_ptr());
        cnc_trigtype::cnc_trigtype_set(first, 2, 3, 1, 2);
        cnc_trigtype::cnc_trigtype_set_event(first, 0, 8, 1, 42);
        cnc_trigtype::cnc_trigtype_set_event(first, 1, 6, 0, -7);
        cnc_trigtype::cnc_trigtype_set_action(first, 0, 15, 1, 1, 99);
        cnc_trigtype::cnc_trigtype_set_action(first, 1, 0, -1, -1, -1);
        cnc_trigtype::cnc_trigtype_set(second, 0, 0, 0, 0);
    }
    let mut buffer = vec![0i8; 512];
    unsafe {
        build_ini_entry(first, buffer.as_mut_ptr());
    }
    let built = unsafe { CStr::from_ptr(buffer.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    assert_eq!(built, "2,3,1,2,8,1,42,6,0,-7,15,1,1,99,0,-1,-1,-1");

    let ini = ini_new();
    ini_put(ini, "Triggers", "STALE", "junk");
    ini_put(ini, "Trigs", "STALE", "junk");
    unsafe { write_ini(ini) };
    let section = cstring("Triggers");
    let trigs = cstring("Trigs");
    assert_eq!(
        unsafe { cnc_trigtype::cnc_trigtype_ini_entry_count(ini, section.as_ptr()) },
        0
    );
    assert_eq!(
        unsafe { cnc_trigtype::cnc_trigtype_ini_entry_count(ini, trigs.as_ptr()) },
        2
    );
    assert_eq!(ini_get(ini, "Trigs", "TRIG1"), built);
    assert_eq!(
        ini_get(ini, "Trigs", "TRIG2"),
        "0,0,0,0,0,-1,0,0,-1,0,0,-1,-1,-1,0,-1,-1,-1"
    );
    unsafe {
        ini_delete(ini);
        delete(first);
        delete(second);
    }
}

#[test]
fn init_frees_the_whole_pool() {
    let _guard = serial();
    reset_world();
    let first = create();
    let second = create();
    assert_eq!(count(), 2);
    init();
    assert_eq!(count(), 0);
    assert!(ptr(0).is_null());
    assert_eq!(id(first), -1);
    assert_eq!(id(second), -1);
    assert_eq!(logical_id(first), -1);
    assert_eq!(team_count(), 0);
    assert!(team_ptr(0).is_null());
    assert_eq!(
        team_logical(first.cast::<cnc_trigtype::TeamTypeClass>()),
        -1
    );
    let _ = new_ini_format();
}
