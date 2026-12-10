// Parity vs shipped REDALERT/TEAMTYPE.CPP values.
use cnc_teamtype::*;
use std::ffi::{c_char, CString};
fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    init();
    ini_clear();
    rec_reset();
    teams_set_count(0);
    set_scenario_init(0);
    set_new_ini_format(2);
    set_random_pick(0);
}
#[test]
fn ctor_defaults() {
    let _g = lock();
    reset();
    let p = teamtype_new();
    assert!(!p.is_null());
    let s = unsafe { snapshot(p) };
    assert_eq!(s[0], 1); // IsActive (operator new)
    assert_eq!(s[1], 0); // IsRoundAbout
    assert_eq!(s[2], 0); // IsSuicide
    assert_eq!(s[3], 0); // IsAutocreate
    assert_eq!(s[4], 1); // IsPrebuilt
    assert_eq!(s[5], 1); // IsReinforcable
    assert_eq!(s[6], 0); // IsTransient
    assert_eq!(s[7], 7); // RecruitPriority
    assert_eq!(s[8], 0);
    assert_eq!(s[9], 0);
    assert_eq!(s[10], 0); // Fear
    assert_eq!(s[11], -1); // House HOUSE_NONE
    assert_eq!(s[12], -1); // Trigger raw
    assert_eq!(s[13], -1); // Origin
    assert_eq!(s[14], 0); // Number
    assert_eq!(s[15], 0); // MissionCount
    assert_eq!(s[16], 0); // ClassCount
    assert_eq!(s[17], 0); // Name TXT_NONE
    assert_eq!(s[18], 0); // ID == heap slot 0
    assert_eq!(s[19], 21); // IRTTI RTTI_TEAMTYPE
    assert_eq!(heap_id(p), 0);
    assert_eq!(heap_count(), 1);
    teamtype_delete(p);
    assert_eq!(heap_count(), 0);
    assert_eq!(unsafe { (*p).IsActive }, 0);
}
#[test]
fn mission_names() {
    let _g = lock();
    reset();
    let cases = [
        (0, "Attack..."),
        (1, "Attack Waypoint..."),
        (2, "Change Formation to..."),
        (3, "Move to waypoint..."),
        (4, "Move to Cell..."),
        (5, "Guard area (1/10th min)..."),
        (6, "Jump to line #..."),
        (7, "Attack Tarcom"),
        (8, "Unload"),
        (9, "Deploy"),
        (10, "Follow friendlies"),
        (11, "Do this..."),
        (12, "Set global..."),
        (13, "Invulnerable"),
        (14, "Load onto Transport"),
        (15, "Spy on bldg @ waypt..."),
        (16, "Patrol to waypoint..."),
    ];
    for &(i, n) in cases.iter() {
        let got = unsafe { TeamTypeClass::Name_From_Mission(i as TeamMissionType) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(got).to_str().unwrap() },
            n
        );
        let c = cstr(n);
        assert_eq!(
            unsafe { TeamTypeClass::Mission_From_Name(c.as_ptr()) } as i32,
            i
        );
    }
    let lower = cstr("attack tarcom");
    assert_eq!(
        unsafe { TeamTypeClass::Mission_From_Name(lower.as_ptr()) } as i32,
        7
    );
    let bogus = cstr("Bogus");
    assert_eq!(
        unsafe { TeamTypeClass::Mission_From_Name(bogus.as_ptr()) } as i32,
        -1
    );
    assert_eq!(
        unsafe { TeamTypeClass::Mission_From_Name(std::ptr::null()) } as i32,
        -1
    );
}
#[test]
fn mission_needs() {
    let _g = lock();
    reset();
    let need = |tm: i32| unsafe { TeamMission_Needs_24(tm as TeamMissionType) as i32 };
    assert_eq!(need(2), 16); // FORMATION -> NEED_FORMATION
    assert_eq!(need(0), 15); // ATTACK -> NEED_QUARRY
    assert_eq!(need(4), 20); // MOVECELL -> NEED_HEX_NUMBER
    assert_eq!(need(12), 10); // SET_GLOBAL -> NEED_NUMBER
    assert_eq!(need(5), 10); // GUARD
    assert_eq!(need(6), 10); // LOOP
    assert_eq!(need(16), 9); // PATROL -> NEED_WAYPOINT
    assert_eq!(need(3), 9); // MOVE
    assert_eq!(need(1), 9); // ATT_WAYPT
    assert_eq!(need(15), 9); // SPY
    assert_eq!(need(11), 19); // DO -> NEED_MISSION
    assert_eq!(need(8), 0); // UNLOAD -> NEED_NONE
    assert_eq!(need(9), 0); // DEPLOY
    assert_eq!(need(-1), 0); // NONE
}
#[test]
fn fill_in_new_format() {
    let _g = lock();
    reset();
    set_new_ini_format(2);
    let p = teamtype_new();
    let mut entry = cstr("2,17,7,1,3,5,4,2,E1:3,HTNK:2,2,0:10,5:-1");
    let name = cstr("ALPHA");
    unsafe {
        TeamTypeClass::Fill_In(
            p,
            name.as_ptr() as *mut c_char,
            entry.as_ptr() as *mut c_char,
        )
    };
    let s = unsafe { snapshot(p) };
    assert_eq!(
        unsafe {
            std::ffi::CStr::from_ptr((*p).IniName.as_ptr())
                .to_str()
                .unwrap()
        },
        "ALPHA"
    );
    assert_eq!(s[11], 2); // House USSR
    assert_eq!(s[1], 1); // RoundAbout bit0 of 17
    assert_eq!(s[2], 0);
    assert_eq!(s[3], 0);
    assert_eq!(s[4], 0);
    assert_eq!(s[5], 1); // Reinforcable bit4
    assert_eq!(s[7], 7);
    assert_eq!(s[8], 1); // InitNum
    assert_eq!(s[9], 3); // MaxAllowed
    assert_eq!(s[13], 5); // Origin
    assert_eq!(s[12], 4); // Trigger raw (new format token)
    assert_eq!(s[16], 2); // ClassCount
    assert_eq!(s[60], 3); // E1 quantity
    assert_eq!(s[61], 0); // E1 == INFANTRY_E1
    assert_eq!(s[62], 2);
    assert_eq!(s[15], 2); // MissionCount
    assert_eq!(s[20], 0);
    assert_eq!(s[21], 10);
    assert_eq!(s[22], 5);
    assert_eq!(s[23], -1);
    // Build_INI_Entry round-trips the canonical entry.
    let mut buf = vec![0 as c_char; 512];
    unsafe { TeamTypeClass::Build_INI_Entry(p, buf.as_mut_ptr()) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()).to_str().unwrap() },
        "2,17,7,1,3,5,4,2,E1:3,HTNK:2,2,0:10,5:-1"
    );
    let _ = &mut entry;
}
#[test]
fn fill_in_old_format() {
    let _g = lock();
    reset();
    set_new_ini_format(0);
    let p = teamtype_new();
    // House,RA,Suicide,Auto,Prebuilt,Reinf,Recruit,Init,Max,Origin,throwaway,ClassCount,E1:1,Missions,Trigger
    let mut entry = cstr("3,1,0,1,0,1,9,2,4,7,99,1,E1:1,1,5:42,6");
    let name = cstr("BRAVO");
    unsafe {
        TeamTypeClass::Fill_In(
            p,
            name.as_ptr() as *mut c_char,
            entry.as_ptr() as *mut c_char,
        )
    };
    let s = unsafe { snapshot(p) };
    assert_eq!(s[11], 3);
    assert_eq!(s[1], 1);
    assert_eq!(s[3], 1);
    assert_eq!(s[4], 0);
    assert_eq!(s[5], 1);
    assert_eq!(s[7], 9);
    assert_eq!(s[13], 7);
    assert_eq!(s[12], 6); // trailing trigger token (NewINIFormat<2)
    assert_eq!(s[16], 1);
    assert_eq!(s[20], 5);
    assert_eq!(s[21], 42);
    let _ = &mut entry;
}
#[test]
fn fill_in_unknown_class() {
    let _g = lock();
    reset();
    let p = teamtype_new();
    let mut entry = cstr("2,0,7,1,3,5,4,1,ZZZZ:1,0");
    let name = cstr("GAMMA");
    unsafe {
        TeamTypeClass::Fill_In(
            p,
            name.as_ptr() as *mut c_char,
            entry.as_ptr() as *mut c_char,
        )
    };
    let s = unsafe { snapshot(p) };
    assert_eq!(s[16], 0); // ClassCount decremented, break at index 0
    let _ = &mut entry;
}
#[test]
fn read_write_ini() {
    let _g = lock();
    reset();
    ini_set(
        cstr("TeamTypes").as_ptr(),
        cstr("ALPHA").as_ptr(),
        cstr("2,17,7,1,3,5,4,1,E1:3,1,5:9").as_ptr(),
    );
    ini_set(
        cstr("TeamTypes").as_ptr(),
        cstr("BRAVO").as_ptr(),
        cstr("3,0,5,0,2,1,7,1,HTNK:1,1,3:2").as_ptr(),
    );
    let ini = ini_new();
    unsafe { TeamTypeClass::Read_INI(ini) };
    assert_eq!(heap_count(), 2);
    let a = unsafe { TeamTypeClass::As_Pointer(cstr("alpha").as_ptr()) };
    assert!(!a.is_null());
    let b = unsafe { TeamTypeClass::From_Name(cstr("BRAVO").as_ptr()) };
    assert!(!b.is_null() && b != a);
    assert!(unsafe { TeamTypeClass::As_Pointer(std::ptr::null()) }.is_null());
    assert!(unsafe { TeamTypeClass::From_Name(cstr("ZZZ").as_ptr()) }.is_null());
    // Write_INI clears then rewrites both entries.
    ini_set(
        cstr("TeamTypes").as_ptr(),
        cstr("STALE").as_ptr(),
        cstr("junk").as_ptr(),
    );
    unsafe { TeamTypeClass::Write_INI(ini) };
    let mut buf = vec![0 as c_char; 512];
    let ok = unsafe {
        CCINIClass::Get_String(
            ini,
            cstr("TeamTypes").as_ptr(),
            cstr("ALPHA").as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            512,
        )
    };
    assert!(ok);
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()).to_str().unwrap() },
        "2,17,7,1,3,5,4,1,E1:3,1,5:9"
    );
    let ok2 = unsafe {
        CCINIClass::Get_String(
            ini,
            cstr("TeamTypes").as_ptr(),
            cstr("STALE").as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            512,
        )
    };
    assert!(!ok2);
}
#[test]
fn create_one_of_gates() {
    let _g = lock();
    reset();
    let p = teamtype_new();
    unsafe {
        (*p).MaxAllowed = 1;
        (*p).Number = 1;
    }
    assert!(unsafe { TeamTypeClass::Create_One_Of(p) }.is_null());
    assert_eq!(rec_count(), 0);
    unsafe {
        (*p).Number = 0;
    }
    let t = unsafe { TeamTypeClass::Create_One_Of(p) };
    assert!(!t.is_null());
    assert_eq!(rec_count(), 1);
    assert_eq!(rec_a(0), t as *mut std::ffi::c_void);
    assert_eq!(rec_b(0), p as *mut std::ffi::c_void);
    unsafe {
        (*p).Number = 5;
    }
    set_scenario_init(1);
    assert!(!unsafe { TeamTypeClass::Create_One_Of(p) }.is_null());
}
#[test]
fn destroy_all_of() {
    let _g = lock();
    reset();
    let p = teamtype_new();
    let q = teamtype_new();
    let mk = |cls: *const TeamTypeClass| {
        let t = team_new();
        unsafe {
            (*t).Class = cls;
        }
        t
    };
    let t1 = mk(p);
    let t2 = mk(q);
    let t3 = mk(p);
    teams_register(0, t1);
    teams_register(1, t2);
    teams_register(2, t3);
    teams_set_count(3);
    unsafe { TeamTypeClass::Destroy_All_Of(p) };
    assert_eq!(teams_count(), 1);
    let teams_raw = &raw mut Teams_21;
    let rem = unsafe {
        TeamHeap::Ptr(
            &raw const (*std::cell::LazyCell::force_mut(&mut *teams_raw)),
            0,
        )
    };
    assert_eq!(rem, t2);
}
#[test]
fn suggested_new_team() {
    let _g = lock();
    reset();
    let house = unsafe { HouseClass::As_Pointer(HousesType_HOUSE_USSR) };
    assert!(!house.is_null());
    let mk = |h: HousesType, maxallowed: u8, number: i32, autocreate: u32| {
        let p = teamtype_new();
        unsafe {
            (*p).House = h;
            (*p).MaxAllowed = maxallowed;
            (*p).Number = number;
            (*p).IsAutocreate = autocreate;
        }
        p
    };
    let a = mk(HousesType_HOUSE_USSR, 2, 0, 0);
    let _b = mk(HousesType_HOUSE_USSR, 2, 2, 0); // Number !< maxnum: excluded
    let _c = mk(HousesType_HOUSE_ENGLAND, 2, 0, 0); // wrong house
    let best = unsafe { TeamTypeClass::Suggested_New_Team(house, 0, 0, 0, 0, false) };
    assert_eq!(best, a as *const TeamTypeClass);
    // alerted=false excludes autocreate teams (maxnum=0).
    let _d = mk(HousesType_HOUSE_USSR, 5, 0, 1);
    let best2 = unsafe { TeamTypeClass::Suggested_New_Team(house, 0, 0, 0, 0, false) };
    assert_eq!(best2, a as *const TeamTypeClass);
    // alerted=true excludes non-autocreate.
    let best3 = unsafe { TeamTypeClass::Suggested_New_Team(house, 0, 0, 0, 0, true) };
    assert_eq!(best3 as *mut TeamTypeClass, heap_ptr(3));
    let _ = best3;
}
#[test]
fn detach_trigger() {
    let _g = lock();
    reset();
    let p = teamtype_new();
    let mut entry = cstr("2,0,7,1,3,5,4,0,0");
    let name = cstr("DELTA");
    unsafe {
        TeamTypeClass::Fill_In(
            p,
            name.as_ptr() as *mut c_char,
            entry.as_ptr() as *mut c_char,
        )
    };
    assert_eq!(unsafe { (*p).Trigger.ID }, 4);
    let wrong = unsafe { Build_Target_3(RTTIType_RTTI_TRIGGERTYPE, 9) };
    unsafe { TeamTypeClass::Detach(p, wrong, true) };
    assert_eq!(unsafe { (*p).Trigger.ID }, 4);
    let right = unsafe { Build_Target_3(RTTIType_RTTI_TRIGGERTYPE, 4) };
    unsafe { TeamTypeClass::Detach(p, right, true) };
    assert_eq!(unsafe { (*p).Trigger.ID }, -1);
    let _ = &mut entry;
}
