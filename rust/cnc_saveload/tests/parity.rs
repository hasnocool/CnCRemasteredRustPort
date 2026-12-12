// Parity vs shipped REDALERT/SAVELOAD.CPP values.
use cnc_saveload::*;
use std::ffi::{c_char, CString};
fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}
unsafe fn force_mut<T>(cell: *mut std::cell::LazyCell<T>) -> &'static mut T {
    unsafe { std::cell::LazyCell::force_mut(&mut *cell) }
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn scen_mut() -> &'static mut ScenarioClass {
    unsafe { force_mut(&raw mut Scen_43) }
}
fn setup_globals() {
    heap_names_init();
    rec_clear();
    file_clear();
    set_fail_open(false);
    set_fail_write(false);
    set_force_cd(true);
    heap_fail_clear();
    set_frame(12345);
    set_player_house(HousesType_HOUSE_GOOD);
    set_running_dll(false);
    set_required_cd(-2);
    scen_mut().Scenario = 7;
    unsafe {
        *force_mut(&raw mut ScenarioInit_41) = 0;
        *force_mut(&raw mut Seed_58) = 42;
        *force_mut(&raw mut BuildLevel_38) = 3;
        *force_mut(&raw mut Debug_Unshroud_57) = true;
        *force_mut(&raw mut IsTanyaDead_55) = true;
        *force_mut(&raw mut SaveTanya_56) = false;
        *force_mut(&raw mut Whom_42) = HousesType_HOUSE_NONE;
    }
    selection_clear();
    let o1 = object_new();
    let o2 = object_new();
    selection_add(0, o1);
    selection_add(2, o1);
    selection_add(2, o2);
    unsafe {
        (*o1).ITarget = Build_Target_2(RTTIType_RTTI_INFANTRY, 0);
        (*o2).ITarget = Build_Target_2(RTTIType_RTTI_UNIT, 5);
    }
    unsafe {
        let mt = force_mut(&raw mut MapTriggers_51);
        DynamicVectorClass_TriggerClass_ptr_::Clear(mt);
        let lt = force_mut(&raw mut LogicTriggers_52);
        DynamicVectorClass_TriggerClass_ptr_::Clear(lt);
        let ht = force_mut(&raw mut HouseTriggers_53);
        for v in ht.iter_mut() {
            DynamicVectorClass_TriggerClass_ptr_::Clear(v);
        }
        *force_mut(&raw mut Carryover_50) = std::ptr::null_mut();
    }
}
fn mem_pipe(name: &str) -> *mut Pipe {
    let f: *mut BufferIOFileClass = Box::leak(Box::new(BufferIOFileClass::default()));
    let n = cs(name);
    unsafe {
        BufferIOFileClass::construct_1(f, n.as_ptr());
    }
    std::mem::forget(n);
    let p: *mut Pipe = Box::leak(Box::new(Pipe::default()));
    unsafe {
        (*p).File = f as *mut MemFileClass;
        (*p).IsFile = true;
    }
    p
}
fn mem_straw(name: &str) -> *mut Straw {
    let f: *mut BufferIOFileClass = Box::leak(Box::new(BufferIOFileClass::default()));
    let n = cs(name);
    unsafe {
        BufferIOFileClass::construct_1(f, n.as_ptr());
    }
    std::mem::forget(n);
    let p: *mut Straw = Box::leak(Box::new(Straw::default()));
    unsafe {
        (*p).File = f as *mut MemFileClass;
        (*p).IsFile = true;
    }
    p
}
#[test]
fn version_matches_shipped_formula() {
    let _g = lock();
    setup_globals();
    // Measured from the C++ stub: DESCRIP_MAX(44) + 0x01000006 + sizeof sum.
    assert_eq!(save_version(), 16780118);
}
#[test]
fn misc_roundtrip() {
    let _g = lock();
    setup_globals();
    let pipe = mem_pipe("MISC.DAT");
    assert!(unsafe { Save_Misc_Values_64(pipe) });
    set_frame(999);
    unsafe {
        *force_mut(&raw mut IsTanyaDead_55) = false;
        *force_mut(&raw mut SaveTanya_56) = true;
    }
    selection_clear();
    let straw = mem_straw("MISC.DAT");
    assert!(unsafe { Load_Misc_Values_82(straw) });
    assert_eq!(frame(), 12345);
    assert_eq!(
        unsafe { (*(*player_house()).Class).House },
        HousesType_HOUSE_GOOD
    );
    assert!(unsafe { *force_mut(&raw mut IsTanyaDead_55) });
    assert!(!unsafe { *force_mut(&raw mut SaveTanya_56) });
    assert_eq!(selection_count(0), 1);
    assert_eq!(selection_count(2), 2);
}
#[test]
fn mplayer_roundtrip() {
    let _g = lock();
    setup_globals();
    let pipe = mem_pipe("MPLAY.DAT");
    assert!(unsafe { Save_MPlayer_Values_65(pipe) });
    unsafe {
        *force_mut(&raw mut Seed_58) = 7;
        *force_mut(&raw mut BuildLevel_38) = 9;
        *force_mut(&raw mut Debug_Unshroud_57) = false;
        *force_mut(&raw mut Whom_42) = HousesType_HOUSE_USSR;
    }
    let straw = mem_straw("MPLAY.DAT");
    assert!(unsafe { Load_MPlayer_Values_83(straw) });
    assert_eq!(unsafe { *force_mut(&raw mut Seed_58) }, 42);
    assert_eq!(unsafe { *force_mut(&raw mut BuildLevel_38) }, 3);
    assert!(unsafe { *force_mut(&raw mut Debug_Unshroud_57) });
    assert_eq!(
        unsafe { *force_mut(&raw mut Whom_42) },
        HousesType_HOUSE_NONE
    );
}
#[test]
fn save_load_game_roundtrip() {
    let _g = lock();
    setup_globals();
    let descr = cs("Round Trip");
    assert!(unsafe { Save_Game_69(cs("TEST1.DAT").as_ptr(), descr.as_ptr()) });
    assert!(file_exists(cs("TEST1.DAT").as_ptr()));
    assert!(unsafe { Save_Game_66(1, descr.as_ptr(), false) });
    let mut buf = vec![0 as c_char; 512];
    let mut scen2: u32 = 0;
    let mut house2: HousesType = HousesType_HOUSE_NONE;
    assert!(unsafe { Get_Savefile_Info_89(1, buf.as_mut_ptr(), &mut scen2, &mut house2) });
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()).to_str().unwrap() },
        "Round Trip"
    );
    assert_eq!(scen2, 7);
    assert_eq!(house2, HousesType_HOUSE_GOOD);
    assert!(!unsafe { Get_Savefile_Info_89(99, buf.as_mut_ptr(), &mut scen2, &mut house2) });
    set_frame(555);
    set_required_cd(5);
    selection_clear();
    assert!(unsafe { Load_Game_74(cs("TEST1.DAT").as_ptr()) });
    assert_eq!(frame(), 12345);
    assert_eq!(required_cd(), 0);
    assert_eq!(
        unsafe { *force_mut(&raw mut Whom_42) },
        HousesType_HOUSE_GOOD
    );
    assert_eq!(selection_count(0), 1);
    assert_eq!(selection_count(2), 2);
    assert_eq!(scenario_init(), 0);
    assert!(!unsafe { Load_Game_74(cs("MISSING.DAT").as_ptr()) });
}
#[test]
fn code_decode_pointers() {
    let _g = lock();
    setup_globals();
    let o1 = selection_get(0, 0);
    let target = unsafe { (*o1).ITarget };
    unsafe { Code_All_Pointers_70() };
    assert_eq!(selection_get(0, 0) as i64, target as i64);
    unsafe { Decode_All_Pointers_72() };
    let back = selection_get(0, 0);
    // As_Object returns one shared storage; the last decoded entry (vec2[1], o2) wins.
    assert_eq!(unsafe { (*back).ITarget }, unsafe {
        Build_Target_2(RTTIType_RTTI_UNIT, 5)
    });
    assert_eq!(
        unsafe { *force_mut(&raw mut Whom_42) },
        HousesType_HOUSE_GOOD
    );
    assert!(map_pending().is_null());
}
