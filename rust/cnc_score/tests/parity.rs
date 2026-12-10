// Parity vs shipped REDALERT/SCORE.CPP values.
use cnc_score::*;
use std::ffi::{c_char, c_void, CString};
fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    unsafe { score_reset() };
    unsafe { ScoreObjs_47_get_mut().fill(std::ptr::null_mut()) };
    unsafe { cnc_score_set_random(0x1234) };
    unsafe { cnc_score_set_control_q(0) };
}
fn record() -> &'static ScoreRecord {
    unsafe { &*cnc_score_record() }
}
#[test]
fn shipped_constants() {
    let _g = lock();
    reset();
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_USSR, 2);
    assert_eq!(HousesType_HOUSE_BAD, 9);
    assert_eq!(InfantryType_INFANTRY_E1, 0);
    assert_eq!(InfantryType_INFANTRY_TANYA, 5);
    assert_eq!(DoType_DO_WALK, 3);
    assert_eq!(DoType_DO_GUN_DEATH, 11);
    assert_eq!(TXT_SCORE_TIME, 271);
    assert_eq!(TXT_SCORE_TIMEFORMAT1, 282);
    // VOC_CRUMBLE/RESFACTOR are stub macros (82 / 1), exercised via Sound_Effect/XPos below.
}
#[test]
fn init_zeroes_score() {
    let _g = lock();
    reset();
    let s: *mut ScoreClass = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
    unsafe {
        (*s).Score = 99;
        (*s).NKilled = 5;
        (*s).ElapsedTime = 77;
        ScoreClass::Init(s);
    }
    assert_eq!(unsafe { (*s).Score }, 0);
    assert_eq!(unsafe { (*s).NKilled }, 0);
    assert_eq!(unsafe { (*s).GKilled }, 0);
    assert_eq!(unsafe { (*s).ElapsedTime }, 0);
    assert_eq!(unsafe { cnc_score_score_field(s, 0) }, 0);
    assert_eq!(unsafe { cnc_score_score_field(s, 10) }, 0);
}
#[test]
fn presentation_and_multi_are_dead_in_ra() {
    let _g = lock();
    reset();
    // REDALERT/SCORE.CPP wraps both bodies in #if (0): no recorder events.
    let s: *mut ScoreClass = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
    unsafe {
        ScoreClass::Presentation(s);
        Multi_Score_Presentation_88();
    }
    assert_eq!(record().TotalEvents, 0);
}
#[test]
fn int_print_formats() {
    let _g = lock();
    reset();
    for (v, want) in [(0, "0"), (-42, "-42"), (12345, "12345")] {
        let p = unsafe { Int_Print_85(v) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(p).to_str().unwrap() },
            want
        );
        let q = unsafe { cnc_score_int_print(v) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(q).to_str().unwrap() },
            want
        );
    }
}
#[test]
fn anim_time_lifecycle() {
    let _g = lock();
    reset();
    let data = unsafe { cnc_score_mix_retrieve(cs("TIME.SHP").as_ptr()) };
    let obj = unsafe { cnc_score_new_time(10, 20, data, 2, 4) };
    assert!(!obj.is_null());
    assert_eq!(unsafe { (*obj).XPos }, 10); // RESFACTOR=1
    assert_eq!(unsafe { (*obj).YPos }, 20);
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 0);
    let idx = unsafe { Alloc_Object_57(obj) };
    assert_eq!(idx, 0);
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 1);
    // Not expired: no advance.
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 1);
    // Expire and wrap at MaxStage=2.
    unsafe { cnc_score_anim_expire(obj) };
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 0);
}
#[test]
fn anim_creds_plays_sample_on_expiry() {
    let _g = lock();
    reset();
    let data = unsafe { cnc_score_mix_retrieve(cs("CREDITS.SHP").as_ptr()) };
    let obj = unsafe { cnc_score_new_creds(5, 6, data, 3, 7) };
    let idx = unsafe { Alloc_Object_57(obj) };
    assert_eq!(idx, 0);
    let before = record().TotalEvents;
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 1);
    assert!(record().TotalEvents > before); // Play_Sample + draw recorded
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 1);
}
#[test]
fn anim_print_types_letters() {
    let _g = lock();
    reset();
    let obj = unsafe { cnc_score_new_print_int(TXT_SCORE_TIME, 30, 40, std::ptr::null(), 0) };
    assert!(!obj.is_null());
    // DataPtr is the stub text for TXT_SCORE_TIME.
    let s = unsafe {
        std::ffi::CStr::from_ptr((*(obj as *const ScorePrintClass)).DataPtr as *const c_char)
            .to_str()
            .unwrap()
    };
    assert_eq!(s, "TIME:");
    let idx = unsafe { Alloc_Object_57(obj) };
    assert_eq!(idx, 0);
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 1);
    unsafe { cnc_score_anim_expire(obj) };
    unsafe { Animate_Score_Objs_78() };
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 2);
}
#[test]
fn anim_scale_advances() {
    let _g = lock();
    reset();
    let txt = cs("AB");
    let pal = cs("palpalpal");
    let obj = unsafe { cnc_score_new_scale(txt.as_ptr() as *const c_void, 10, 10, pal.as_ptr()) };
    let idx = unsafe { Alloc_Object_57(obj) };
    assert_eq!(idx, 0);
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 5);
    unsafe { Animate_Score_Objs_78() };
    // Scale ctor starts Stage at 5; Update decrements it.
    assert_eq!(unsafe { cnc_score_anim_stage(obj) }, 4);
}
#[test]
fn infantry_anim_and_bar_graphs() {
    let _g = lock();
    reset();
    unsafe { cnc_score_set_infantry_man(0, 0, 0, 0, cs("E1.SHP").as_ptr()) };
    assert_eq!(unsafe { cnc_score_infantry_man(0, 0) }, 0);
    // anim >= DO_GUN_DEATH (11): delay forced to 1.
    unsafe { New_Infantry_Anim_84(0, DoType_DO_GUN_DEATH as i32) };
    assert_eq!(unsafe { cnc_score_infantry_man(0, 2) }, 1);
    // anim < DO_GUN_DEATH: delay = Random & 15 (scripted 0x1234 & 15 = 4).
    unsafe { New_Infantry_Anim_84(0, DoType_DO_WALK as i32) };
    assert_eq!(unsafe { cnc_score_infantry_man(0, 2) }, 4);
    assert_eq!(
        unsafe { cnc_score_infantry_man(0, 0) },
        DoType_DO_WALK as i32
    );
    let before = record().TotalEvents;
    unsafe { Draw_Bar_Graphs_68(5, 10, 3) };
    assert!(record().TotalEvents > before);
}
#[test]
fn cycle_wait_click_exits_on_control_q() {
    let _g = lock();
    reset();
    unsafe { cnc_score_set_control_q(1) };
    unsafe { Cycle_Wait_Click_62(true) };
    // Initial clear + 20 minclick clears + final clear.
    assert_eq!(record().KeyboardClears, 22);
    unsafe { cnc_score_set_control_q(0) };
}
#[test]
fn call_back_delay_is_empty_in_ra() {
    let _g = lock();
    reset();
    let before = record().TotalEvents;
    unsafe { Call_Back_Delay_63(30) };
    assert_eq!(record().TotalEvents, before);
}
