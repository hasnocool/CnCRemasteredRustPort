//! `BulletClass` from `REDALERT/BULLET.CPP`, checked against shipped source.
//! Differential harness `cpp/harness/bullet_diff.cpp`: 13179 checks.
use cnc_bullet::*;

static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn xy(x: u32, y: u32) -> u32 {
    x | (y << 16)
}

fn reset() {
    set_frame(0);
    set_game_active(false);
    set_scenario_init(0);
    set_rule(0, 0, 0);
    set_session_type(0);
    set_player_ptr(std::ptr::null_mut());
    reset_registry();
    init();
}

#[test]
fn construction_state() {
    let _clock = take_clock();
    reset();
    let slot = bullet_type_slot(1);
    bullet_type_set_field(slot, 0, 1);
    let tgt = unsafe { cnc_bullet_build_target(7, 0x1234) };
    let mut b = Bullet::new(1, tgt, std::ptr::null_mut(), 100, WARHEAD_AP, 40);
    assert!(!b.is_null());
    assert!(b.is_active());
    assert_eq!(b.rtti(), RTTI_BULLET);
    assert_eq!(unsafe { cnc_bullet_pool_id(b.as_ptr()) }, 1);
    assert_eq!(b.height(), FLIGHT_LEVEL);
    assert_eq!(b.strength(), 100);
    assert!(b.is_locked());
    assert_eq!(b.tarcom(), tgt);
    assert_eq!(b.max_speed(), 40);
    assert_eq!(b.warhead(), WARHEAD_AP);
    assert_eq!(b.primary_facing_current(), 0);
    assert_eq!(b.fuse_timer(), 0);
    assert_eq!(b.fly_speed_add(), 0);
}

#[test]
fn unlimbo_arms_fuse_and_flies() {
    let _clock = take_clock();
    reset();
    set_game_active(true);
    let slot = bullet_type_slot(5);
    bullet_type_set_field(slot, 1, 10); // ROT
    let house = make_house(false, false, false, HOUSE_NONE);
    let ty = make_techno_type(0x7100, false, false);
    let air = make_aircraft(9, house, ty, xy(0x4080, 0x1080), 300, 100, unsafe {
        std::mem::transmute(3i8)
    });
    register_object(air as *mut ObjectClass);
    let mut b = Bullet::new(5, 0, air as *mut TechnoClass, 100, WARHEAD_AP, 40);
    b.set_coord(xy(0x1080, 0x2080));
    b.set_is_in_limbo(true);
    let celltgt = unsafe { cnc_bullet_as_target_coord(xy(0x8080, 0x8080)) };
    b.assign_target(celltgt);
    assert!(b.unlimbo(xy(0x1080, 0x2080), 0));
    assert_eq!(b.fuse_timer(), 255);
    assert_eq!(b.fly_speed_add(), 40);
    b.assign_target(unsafe { cnc_bullet_build_target(1, 9) });
    set_frame(1);
    b.ai();
    assert!(b.is_active());
    assert_eq!(b.coord(), xy(0x1089, 0x205a));
    assert_eq!(b.primary_facing_current(), 10);
    assert_eq!(b.fuse_timer(), 254);
}

#[test]
fn occupy_gigundo_list() {
    let _clock = take_clock();
    reset();
    let slot = bullet_type_slot(1);
    bullet_type_set_field(slot, 21, 1); // IsGigundo
    let mut b = Bullet::new(1, 0, std::ptr::null_mut(), 100, WARHEAD_AP, 40);
    b.set_coord(xy(0x1080, 0x2080));
    let list = b.occupy_list(false);
    assert!(!list.is_null());
    let mut vals = Vec::new();
    unsafe {
        let mut i = 0;
        loop {
            let v = *list.add(i);
            vals.push(v);
            if v == 32767 {
                break;
            }
            i += 1;
        }
    }
    assert_eq!(vals[0], -1);
    assert_eq!(*vals.last().unwrap(), 32767);
}
