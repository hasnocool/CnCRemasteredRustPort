//! `AnimClass` from `REDALERT/ANIM.CPP`, checked against shipped source.
//! Differential harness `cpp/harness/anim_diff.cpp`: 27377 checks.
use cnc_anim::*;

static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn xy(x: u32, y: u32) -> u32 {
    x | (y << 16)
}
fn anim_type(v: i8) -> AnimType {
    unsafe { std::mem::transmute(v) }
}

fn reset() {
    set_frame(0);
    set_game_active(false);
    set_scenario_init(0);
    set_rule(0, 0);
    set_session_type(0);
    set_player_ptr(std::ptr::null_mut());
    reset_registry();
    init();
    unsafe { cnc_anim_smudge_reset() };
}

#[test]
fn construction_state() {
    let _clock = take_clock();
    reset();
    // ANIM_SMOKE_PUFF = 10; stages=3 (field 8), delay=2 (4), loops=1 (9), sound=7 (10).
    let slot = anim_type_slot(10);
    anim_type_set_field(slot, 0, 10);
    anim_type_set_field(slot, 8, 3);
    anim_type_set_field(slot, 4, 2);
    anim_type_set_field(slot, 9, 1);
    anim_type_set_field(slot, 10, 7);
    anim_type_set_image(slot, 0x7100);
    let a = Anim::new(anim_type(10), xy(0x1080, 0x2080), 0, 1);
    assert!(!a.is_null());
    assert!(a.is_active());
    assert_eq!(a.rtti(), RTTI_ANIM);
    assert_eq!(unsafe { cnc_anim_pool_id(a.as_ptr()) }, 1);
    assert_eq!(a.anim_type(), anim_type(10));
    assert_eq!(a.loops(), 1);
    assert_eq!(a.stage(), 0);
    assert_eq!(a.rate(), 2);
    assert_eq!(a.stage_timer(), 2);
    assert!(a.is_brand_new());
    assert_eq!(a.visible_flags(), u32::MAX);
    assert_eq!(a.xobject(), 0);
}

#[test]
fn stage_advance_and_self_delete() {
    let _clock = take_clock();
    reset();
    let slot = anim_type_slot(10);
    anim_type_set_field(slot, 0, 10);
    anim_type_set_field(slot, 8, 2);
    anim_type_set_field(slot, 4, 1);
    anim_type_set_field(slot, 9, 1);
    anim_type_set_field(slot, 14, -1);
    anim_type_set_field(slot, 11, -1);
    anim_type_set_field(slot, 12, -1);
    let mut a = Anim::new(anim_type(10), xy(0x1080, 0x2080), 0, 1);
    a.ai(); // brand-new pass clears the flag only
    assert!(!a.is_brand_new());
    assert_eq!(a.stage(), 0);
    set_frame(1);
    a.ai();
    assert_eq!(a.stage(), 1);
    set_frame(2);
    a.ai(); // stage 2 == Stages: loops exhausted, self-deletes
    assert!(!a.is_active());
}

#[test]
fn attach_detach_and_from_name() {
    let _clock = take_clock();
    reset();
    set_game_active(true);
    let slot = anim_type_slot(10);
    anim_type_set_field(slot, 0, 10);
    anim_type_set_field(slot, 8, 3);
    anim_type_set_field(slot, 4, 1);
    anim_type_set_field(slot, 14, -1);
    anim_type_set_field(slot, 11, -1);
    anim_type_set_ininame(slot, b"SMOKE1\0".as_ptr() as *const std::ffi::c_char);
    let house = make_house(false, false, false, HOUSE_NONE);
    let ty = make_techno_type(0x7100, false, false);
    let tech = make_techno(RTTI_ANIM, 7, house, ty, xy(0x3080, 0x4080), 0, 100);
    register_object(tech as *mut ObjectClass);
    let mut a = Anim::new(anim_type(10), xy(0x3080, 0x4080), 0, 1);
    a.attach_to(tech as *mut ObjectClass);
    assert_eq!(a.xobject(), unsafe { cnc_anim_build_target(3, 7) });
    assert_eq!(a.height(), FLIGHT_LEVEL);
    let tgt = a.xobject();
    a.detach(tgt, false);
    assert!(!a.is_to_delete());
    a.detach(tgt, true);
    assert!(a.is_to_delete());
    assert_eq!(a.xobject(), 0);
    let found = unsafe { cnc_anim_anim_from_name(b"smoke1\0".as_ptr() as *const std::ffi::c_char) };
    assert_eq!(found, 10);
}
