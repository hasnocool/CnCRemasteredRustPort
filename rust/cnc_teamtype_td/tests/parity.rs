// Parity vs shipped TIBERIANDAWN/TEAMTYPE.CPP values.
use cnc_teamtype_td::*;
use std::ffi::{c_char, CString};
fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
#[test]
fn ctor_defaults() {
    let _g = lock();
    init();
    let p = teamtype_new();
    unsafe {
        assert_eq!((*p).IsPrebuilt, 1);
        assert_eq!((*p).IsReinforcable, 1);
        assert_eq!((*p).IsRoundAbout, 0);
        assert_eq!((*p).RecruitPriority, 7);
        assert_eq!((*p).MaxAllowed, 0);
        assert_eq!((*p).House, HousesType_HOUSE_NONE);
        assert_eq!((*p).MissionCount, 0);
        assert_eq!((*p).ClassCount, 0);
        assert_eq!((*p).IniName[0], 0);
        assert_eq!((*p).IsActive, 1);
    }
    assert_eq!(heap_id(p), 0);
    assert_eq!(heap_count(), 1);
    teamtype_delete(p);
    assert_eq!(heap_count(), 0);
}
#[test]
fn mission_names() {
    let _g = lock();
    let cases = [
        "Attack Base",
        "Attack Units",
        "Attack Civil.",
        "Rampage",
        "Defend Base",
        "Move",
        "Move to Cell",
        "Retreat",
        "Guard",
        "Loop",
        "Attack Tarcom",
        "Unload",
    ];
    for (i, n) in cases.iter().enumerate() {
        let c = cstr(n);
        assert_eq!(mission_from_name(c.as_ptr()), i as TeamMissionType, "{n}");
        let back = name_from_mission(i as TeamMissionType);
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(back) }.to_str().unwrap(),
            *n
        );
    }
    assert_eq!(
        mission_from_name(cstr("Harvest").as_ptr()),
        TeamMissionType_TMISSION_NONE
    );
    assert_eq!(
        mission_from_name(std::ptr::null()),
        TeamMissionType_TMISSION_NONE
    );
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(name_from_mission(TeamMissionType_TMISSION_NONE)) }
            .to_str()
            .unwrap(),
        "None"
    );
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(name_from_mission(TeamMissionType_TMISSION_COUNT)) }
            .to_str()
            .unwrap(),
        "None"
    );
}
#[test]
fn fill_in_parses() {
    let _g = lock();
    init();
    let p = teamtype_new();
    let mut entry =
        cstr("GoodGuy,1,0,1,0,1,9,4,2,7,4,E1:2,MTNK:3,TRAN:1,XXXX:9,2,Attack Base:5,Guard:1,0,1");
    let name = cstr("Alpha");
    unsafe {
        TeamTypeClass::Fill_In(
            p,
            name.as_ptr() as *mut c_char,
            entry.as_ptr() as *mut c_char,
        );
    }
    unsafe {
        assert_eq!(
            std::ffi::CStr::from_ptr((*p).IniName.as_ptr())
                .to_str()
                .unwrap(),
            "Alpha"
        );
        assert_eq!((*p).House, HousesType_HOUSE_GOOD);
        assert_eq!(
            (
                (*p).IsRoundAbout,
                (*p).IsLearning,
                (*p).IsSuicide,
                (*p).IsAutocreate,
                (*p).IsMercenary
            ),
            (1, 0, 1, 0, 1)
        );
        assert_eq!((*p).RecruitPriority, 9);
        assert_eq!(((*p).MaxAllowed, (*p).InitNum, (*p).Fear), (4, 2, 7));
        assert_eq!((*p).ClassCount, 3);
        assert_eq!((*p).DesiredNum[0], 2);
        assert_eq!((*p).DesiredNum[1], 3);
        assert_eq!((*p).DesiredNum[2], 1);
        assert_eq!((*(*p).Class[0]).IRTTI, RTTIType_RTTI_INFANTRYTYPE);
        assert_eq!((*(*p).Class[1]).IRTTI, RTTIType_RTTI_UNITTYPE);
        assert_eq!((*(*p).Class[2]).IRTTI, RTTIType_RTTI_AIRCRAFTTYPE);
        assert_eq!((*p).MissionCount, 2);
        assert_eq!(
            (*p).MissionList[0].Mission,
            TeamMissionType_TMISSION_ATTACKBASE
        );
        assert_eq!((*p).MissionList[0].Argument, 5);
        assert_eq!((*p).MissionList[1].Mission, TeamMissionType_TMISSION_GUARD);
        assert_eq!((*p).IsReinforcable, 0);
        assert_eq!((*p).IsPrebuilt, 1);
    }
    // As_Pointer case-insensitive
    assert_eq!(as_pointer(cstr("alpha").as_ptr() as *mut c_char), p);
    assert!(as_pointer(std::ptr::null_mut()).is_null());
    // As_Target: KIND_TEAMTYPE(12)<<12 | id(0)
    assert_eq!(unsafe { TeamTypeClass::As_Target(p) }, (12u16 << 12));
}
#[test]
fn read_write_ini_roundtrip() {
    let _g = lock();
    init();
    ini_clear();
    ini_set(
        cstr("TeamTypes").as_ptr(),
        cstr("Bravo").as_ptr(),
        cstr("BadGuy,0,1,0,0,0,3,2,1,5,1,E2:4,1,Move:7,1,0").as_ptr(),
    );
    let mut buf = vec![0u8; 4096];
    unsafe {
        TeamTypeClass::Read_INI(buf.as_mut_ptr() as *mut c_char);
    }
    assert_eq!(heap_count(), 1);
    let p = heap_ptr(0);
    unsafe {
        assert_eq!(
            std::ffi::CStr::from_ptr((*p).IniName.as_ptr())
                .to_str()
                .unwrap(),
            "Bravo"
        );
        assert_eq!((*p).House, HousesType_HOUSE_BAD);
        assert_eq!((*p).ClassCount, 1);
        assert_eq!((*p).MissionList[0].Mission, TeamMissionType_TMISSION_MOVE);
    }
    ini_clear();
    unsafe {
        TeamTypeClass::Write_INI(buf.as_mut_ptr() as *mut c_char, true);
    }
    let v = ini_get(cstr("TeamTypes").as_ptr(), cstr("Bravo").as_ptr());
    assert!(!v.is_null());
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(v) }.to_str().unwrap(),
        "BadGuy,0,1,0,0,0,3,2,1,5,1,E2:4,1,Move:7,1,0"
    );
}
#[test]
fn create_one_of_gates() {
    let _g = lock();
    init();
    let p = teamtype_new();
    unsafe {
        (*p).MaxAllowed = 2;
    }
    set_number(heap_id(p) as usize, 2);
    set_scenario_init(0);
    rec_reset();
    assert!(unsafe { TeamTypeClass::Create_One_Of(p) }.is_null());
    set_scenario_init(1);
    let t = unsafe { TeamTypeClass::Create_One_Of(p) };
    assert!(!t.is_null());
    assert_eq!(rec_count(), 1);
    assert_eq!(rec_b(0) as *const TeamTypeClass, p);
}
#[test]
fn suggested_new_team() {
    let _g = lock();
    init();
    // p0: GOOD, autocreate=0, max=3, priority 5, needs infantry E2 (idx1)
    let p0 = teamtype_new();
    let p1 = teamtype_new();
    unsafe {
        (*p0).House = HousesType_HOUSE_GOOD;
        (*p0).MaxAllowed = 3;
        (*p0).RecruitPriority = 5;
        (*p0).IsAutocreate = 0;
        (*p0).ClassCount = 1;
        (*p0).Class[0] = AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_TRANSPORT);
        (*p1).House = HousesType_HOUSE_GOOD;
        (*p1).MaxAllowed = 3;
        (*p1).RecruitPriority = 9;
        (*p1).IsAutocreate = 1;
        (*p1).ClassCount = 1;
        (*p1).Class[0] = UnitTypeClass::As_Reference(UnitType_UNIT_MTANK);
    }
    let house = unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) };
    // alerted=false blocks autocreate p1 (threshold 0); p0 wins with value 5/2=2
    let best = unsafe { TeamTypeClass::Suggested_New_Team(house, 1 << 1, 0, false) };
    assert_eq!(best, p0 as *const TeamTypeClass);
    let best2 = unsafe { TeamTypeClass::Suggested_New_Team(house, 1 << 1, 0, false) };
    assert_eq!(best2, p0 as *const TeamTypeClass);
    let best3 = unsafe { TeamTypeClass::Suggested_New_Team(house, 0, 0, true) };
    assert_eq!(best3, p1 as *const TeamTypeClass);
}
