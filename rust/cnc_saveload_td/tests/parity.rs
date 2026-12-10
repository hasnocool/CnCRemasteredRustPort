// Parity vs shipped TIBERIANDAWN/SAVELOAD.CPP behaviour (in-memory files).
use cnc_saveload_td::*;
use std::ffi::{c_char, c_void, CString};
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}
fn setup_globals() {
    heap_names_init();
    file_clear();
    rec_clear();
    heap_fail_clear();
    set_fail_open(false);
    set_fail_write(false);
    set_force_cd(true);
    set_running_dll(false);
    set_required_cd(-2);
    set_scenario(7);
    set_frame(12345);
    set_player_house(HousesType_HOUSE_GOOD);
    selection_clear();
    // misc scalars
    unsafe {
        global_set_pub(0, 777);
        global_set_pub(1, 55);
        global_set_pub(2, 3);
        global_set_pub(3, 99);
        global_set_pub(4, 1);
        global_set_pub(5, 2);
    }
    for i in 0..28 {
        array_set_pub(0, i, (i * 3) as i64);
    }
    for i in 0..4 {
        array_set_pub(1, i, (100 + i) as i64);
    }
    str_set_pub(0, cs("WIN.VQ"));
    str_set_pub(1, cs("LOSE.VQ"));
    str_set_pub(2, cs("BRIEF.VQ"));
    str_set_pub(3, cs("ACT.VQ"));
    str_set_pub(4, cs("Briefing text here"));
}
// small local wrappers via C ABI-style pub fns in generated (globals are pub statics)
fn global_set_pub(f: i32, v: i64) {
    unsafe {
        cnc_saveload_td_global_set(f, v);
    }
}
fn array_set_pub(f: i32, i: i32, v: i64) {
    unsafe {
        cnc_saveload_td_array_set(f, i, v);
    }
}
fn str_set_pub(f: i32, v: CString) {
    unsafe {
        cnc_saveload_td_str_set(f, v.as_ptr());
    }
}
#[test]
fn version_matches_shipped_formula() {
    let _g = lock();
    // 44 + 0x01000003 + 29*64-class sum: 25*64 + 4*108 + 512 + 56 = 16779863 (C++ probe)
    assert_eq!(save_version(), 16779863);
    assert_eq!(std::mem::size_of::<InfantryTypeClass>(), 108);
    assert_eq!(std::mem::size_of::<HouseClass>(), 64);
    assert_eq!(std::mem::size_of::<AircraftClass>(), 64);
}
#[test]
fn vtable_get_set() {
    let _g = lock();
    let mut buf = [0u8; 64];
    let sentinel = 0x1234_5678_usize as *mut c_void;
    unsafe {
        Set_VTable_78(buf.as_mut_ptr() as *mut c_void, 16, sentinel);
        assert_eq!(Get_VTable_77(buf.as_mut_ptr() as *mut c_void, 16), sentinel);
        // stored at offset 12
        assert_eq!(
            u32::from_ne_bytes(buf[12..16].try_into().unwrap()),
            0x1234_5678u32
        );
    }
}
#[test]
fn target_conversions() {
    let _g = lock();
    heap_names_init();
    unsafe {
        let inf = InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E2);
        let t = TechnoType_To_Target_75(inf as *const TechnoTypeClass);
        assert_eq!(t, (3u16 << 12) | 1); // KIND_INFANTRY=3, E2=1
        assert_eq!(Target_To_TechnoType_76(t), inf as *const TechnoTypeClass);
        let unt = UnitTypeClass::As_Reference(UnitType_UNIT_MTANK);
        let t2 = TechnoType_To_Target_75(unt as *const TechnoTypeClass);
        assert_eq!(t2, (2u16 << 12) | 1); // KIND_UNIT=2, MTANK=1
        assert_eq!(Target_To_TechnoType_76(t2), unt as *const TechnoTypeClass);
        let air = AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA);
        let t3 = TechnoType_To_Target_75(air as *const TechnoTypeClass);
        assert_eq!(t3, (6u16 << 12) | 4); // KIND_AIRCRAFT=6, ORCA=4
        assert_eq!(Target_To_TechnoType_76(t3), air as *const TechnoTypeClass);
        let bld = BuildingTypeClass::As_Reference(StructType_STRUCT_HELIPAD);
        let t4 = TechnoType_To_Target_75(bld as *const TechnoTypeClass);
        assert_eq!(t4, (4u16 << 12) | 9); // KIND_BUILDING=4, HELIPAD=9
        assert_eq!(Target_To_TechnoType_76(t4), bld as *const TechnoTypeClass);
        assert_eq!(Target_To_TechnoType_76(0), std::ptr::null());
        let other = TechnoTypeClass::default();
        assert_eq!(TechnoType_To_Target_75(&other), 0);
    }
}
#[test]
fn misc_roundtrip() {
    let _g = lock();
    setup_globals();
    let obj1 = object_new();
    let obj2 = object_new();
    selection_add(0, obj1);
    selection_add(2, obj2);
    selection_add(2, obj1);
    let file = file_new();
    unsafe {
        assert_ne!(FileClass::Open_2(file, cs("MISC.DAT").as_ptr(), 1), 0);
        assert!(Save_Misc_Values_57(file));
        FileClass::Close(file);
    }
    // scramble globals, then load back
    set_scenario(99);
    set_frame(1);
    unsafe {
        global_set_pub(0, 0);
        array_set_pub(0, 0, 0);
    }
    selection_clear();
    set_player_ptr(std::ptr::null_mut());
    unsafe {
        assert_ne!(FileClass::Open_2(file, cs("MISC.DAT").as_ptr(), 0), 0);
        assert!(Load_Misc_Values_64(file));
        FileClass::Close(file);
    }
    assert_eq!(scenario(), 7);
    assert_eq!(frame(), 12345);
    assert_eq!(player_house(), unsafe {
        HouseClass::As_Pointer(HousesType_HOUSE_GOOD)
    });
    assert_eq!(unsafe { global_get_pub(0) }, 777);
    assert_eq!(unsafe { array_get_pub(0, 5) }, 15);
    assert_eq!(selection_count(0), 1);
    assert_eq!(selection_get(0, 0), obj1);
    assert_eq!(selection_count(2), 2);
    assert_eq!(selection_get(2, 1), obj1);
    let win = unsafe { str_get_pub(0) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(win) }.to_str().unwrap(),
        "WIN.VQ"
    );
}
fn global_get_pub(f: i32) -> i64 {
    unsafe { cnc_saveload_td_global_get(f) }
}
fn array_get_pub(f: i32, i: i32) -> i64 {
    unsafe { cnc_saveload_td_array_get(f, i) }
}
fn str_get_pub(f: i32) -> *const c_char {
    unsafe { cnc_saveload_td_str_get(f) }
}
#[test]
fn read_write_object() {
    let _g = lock();
    setup_globals();
    let file = file_new();
    let data: Vec<u8> = (0..32u8).collect();
    unsafe {
        assert_ne!(FileClass::Open_2(file, cs("OBJ.DAT").as_ptr(), 1), 0);
        assert!(Write_Object_72(data.as_ptr() as *mut c_void, 32, file));
        FileClass::Close(file);
        let mut out = [0u8; 32];
        assert_ne!(FileClass::Open_2(file, cs("OBJ.DAT").as_ptr(), 0), 0);
        assert!(Read_Object_71(
            out.as_mut_ptr() as *mut c_void,
            32,
            file,
            false
        ));
        assert_eq!(out, data.as_slice());
        FileClass::Close(file);
        // wrong size rejected
        assert_ne!(FileClass::Open_2(file, cs("OBJ.DAT").as_ptr(), 0), 0);
        assert!(!Read_Object_71(
            out.as_mut_ptr() as *mut c_void,
            16,
            file,
            false
        ));
        FileClass::Close(file);
        // has_vtable: first 4 data bytes skipped as vtable dummy, rest read
        let mut vdata = vec![0xAAu8; 4];
        vdata.extend_from_slice(&data[..28]);
        assert_ne!(FileClass::Open_2(file, cs("OBJ2.DAT").as_ptr(), 1), 0);
        assert!(Write_Object_72(vdata.as_ptr() as *mut c_void, 32, file));
        FileClass::Close(file);
        let mut out2 = [0u8; 32];
        assert_ne!(FileClass::Open_2(file, cs("OBJ2.DAT").as_ptr(), 0), 0);
        assert!(Read_Object_71(
            out2.as_mut_ptr() as *mut c_void,
            32,
            file,
            true
        ));
        assert_eq!(&out2[4..], &data[..28]);
        FileClass::Close(file);
    }
}
#[test]
fn save_load_game_roundtrip() {
    let _g = lock();
    setup_globals();
    let descr = cs("My Save Game");
    unsafe {
        assert!(Save_Game_52(cs("TESTSAV.DAT").as_ptr(), descr.as_ptr()));
    }
    assert!(file_exists(cs("TESTSAV.DAT").as_ptr()));
    // scramble
    set_scenario(42);
    set_required_cd(5);
    unsafe {
        assert!(Load_Game_59(cs("TESTSAV.DAT").as_ptr()));
    }
    assert_eq!(scenario(), 7);
    assert_eq!(frame(), 12345);
    assert_eq!(required_cd(), 0); // GOOD house, scenario 7 (<20)
                                  // savefile info
    let mut buf = vec![0u8; 128];
    let (mut scen, mut house) = (0u32, 0 as HousesType);
    unsafe {
        assert!(Save_Game_50(3, cs("By Id").as_ptr() as *mut c_char));
    }
    unsafe {
        assert!(Get_Savefile_Info_73(
            3,
            buf.as_mut_ptr() as *mut c_char,
            &mut scen,
            &mut house
        ));
    }
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const c_char) }
            .to_str()
            .unwrap(),
        "By Id"
    );
    assert_eq!(scen, 7);
    assert_eq!(house, HousesType_HOUSE_GOOD);
}
#[test]
fn save_game_fail_paths() {
    let _g = lock();
    setup_globals();
    set_fail_open(true);
    unsafe {
        assert!(!Save_Game_52(cs("NOPE.DAT").as_ptr(), cs("x").as_ptr()));
    }
    set_fail_open(false);
    heap_fail_save(0, true); // Houses.Save fails
    unsafe {
        assert!(!Save_Game_52(cs("FAIL1.DAT").as_ptr(), cs("x").as_ptr()));
    }
    heap_fail_clear();
    unsafe {
        assert!(Save_Game_52(cs("OK.DAT").as_ptr(), cs("x").as_ptr()));
    }
    heap_fail_load(5, true); // Anims.Load fails
    unsafe {
        assert!(!Load_Game_59(cs("OK.DAT").as_ptr()));
    }
    heap_fail_clear();
}
