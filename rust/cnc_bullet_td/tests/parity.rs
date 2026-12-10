//! `BulletClass` from `TIBERIANDAWN/BULLET.CPP`, checked against shipped source.
//! Differential harness `cpp/harness/bullet_td_diff.cpp`: 8299 checks.
use cnc_bullet_td::*;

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
fn bitfield_word_layout() {
    // BULLET.H:111,116 share one word before Altitude; IsLocked is its
    // own word before SaveLoadPadding. TYPE.H: twelve bits share one
    // word before BulletTypeClass::Type.
    assert_eq!(
        std::mem::offset_of!(BulletClass, Altitude),
        std::mem::offset_of!(BulletClass, BulletFlags) + 4
    );
    assert_eq!(
        std::mem::offset_of!(BulletClass, SaveLoadPadding),
        std::mem::offset_of!(BulletClass, BulletLockedFlags) + 4
    );
    assert_eq!(
        std::mem::offset_of!(BulletTypeClass, Type),
        std::mem::offset_of!(BulletTypeClass, BulletTypeFlags) + 4
    );
}

#[test]
fn bullet_type_absolute_layout() {
    // Restored EA base layout (TYPE.H AbstractTypeClass/ObjectTypeClass):
    // IniName[9], Name, eight flag bits in one word (IsSentient = bit 7),
    // Armor, MaxStrength, ImageData, RadarIcon, then BulletTypeClass's
    // twelve bits in one word before Type. Rust flattened structs drop
    // the C++ vptr word and allocate full bitfield containers; the C++
    // counterparts are pinned by static_asserts in
    // cpp/harness/bullet_td_diff.cpp (AbstractTypeClass 24/8/20,
    // ObjectTypeClass 48/25/26/32/40, BulletTypeClass 64, Type 50,
    // Arming 56, Range 60 on the 64-bit harness).
    assert_eq!(
        std::mem::offset_of!(BulletTypeClass, Armor),
        std::mem::offset_of!(BulletTypeClass, ObjectTypeFlags) + 4
    );
    assert_eq!(
        std::mem::offset_of!(BulletTypeClass, ImageData),
        std::mem::offset_of!(BulletTypeClass, RadarIcon) - 8
    );
    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::offset_of!(BulletTypeClass, IniName), 0);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, Name), 12);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, ObjectTypeFlags), 16);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, Armor), 20);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, MaxStrength), 22);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, ImageData), 24);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, RadarIcon), 32);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, BulletTypeFlags), 40);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, Type), 44);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, Arming), 52);
        assert_eq!(std::mem::offset_of!(BulletTypeClass, Range), 56);
        assert_eq!(std::mem::size_of::<BulletTypeClass>(), 64);
        assert_eq!(std::mem::size_of::<ObjectTypeClass>(), 40);
        assert_eq!(std::mem::size_of::<AbstractTypeClass>(), 16);
    }
}

#[test]
fn construction_state() {
    let _clock = take_clock();
    reset();
    let slot = bullet_type_slot(4);
    bullet_type_set_field(slot, 0, 4); // Type = BULLET_SSM
    bullet_type_set_field(slot, 27, 100); // MaxStrength
    let b = Bullet::new(BULLET_SSM);
    assert!(!b.is_null());
    assert!(b.is_active());
    assert_eq!(b.rtti(), RTTI_NONE);
    assert_eq!(b.what_am_i(), RTTI_BULLET);
    assert_eq!(unsafe { cnc_bullet_td_pool_id(b.as_ptr()) }, 1);
    assert_eq!(b.height(), 0);
    assert_eq!(b.strength(), 100);
    assert!(b.is_locked());
    assert_eq!(b.tarcom(), 0);
    assert_eq!(b.altitude(), 0);
    assert_eq!(b.riser(), 0);
    assert_eq!(b.bullet_type(), BULLET_SSM);
    assert_eq!(b.primary_facing_current(), 0);
    assert_eq!(b.fuse_timer(), 0);
    assert_eq!(b.fly_speed_add(), 0);
}

#[test]
fn default_construction_state() {
    let _clock = take_clock();
    reset();
    let b = Bullet::new_default();
    assert!(!b.is_null());
    assert!(b.is_active());
    assert_eq!(b.strength(), 0);
    assert!(b.is_locked());
    assert_eq!(b.tarcom(), 0);
    assert_eq!(b.altitude(), 0);
    assert_eq!(b.riser(), 0);
    assert!(b.payback_is(std::ptr::null_mut()));
}

#[test]
fn unlimbo_arms_fuse_and_flies() {
    let _clock = take_clock();
    reset();
    set_game_active(true);
    let slot = bullet_type_slot(4);
    bullet_type_set_field(slot, 0, 4); // Type = BULLET_SSM
    bullet_type_set_field(slot, 16, 40); // MaxSpeed
    bullet_type_set_field(slot, 17, 1); // Warhead = WARHEAD_HE
    bullet_type_set_field(slot, 27, 100); // MaxStrength
    let house = make_house(false, HOUSE_NONE);
    let ty = make_techno_type(0x7100, false, false);
    let air = make_aircraft(9, house, ty, xy(0x4080, 0x1080), 300, 100, 2i8);
    register_object(air as *mut ObjectClass);
    let mut b = Bullet::new(BULLET_SSM);
    b.set_coord(xy(0x1080, 0x2080));
    b.set_is_in_limbo(true);
    b.assign_target(unsafe { cnc_bullet_td_build_target(6, 9) });
    assert!(b.unlimbo(xy(0x1080, 0x2080), 0));
    assert_eq!(b.fuse_timer(), 255);
    assert_eq!(b.fly_speed_add(), 40);
    set_frame(1);
    b.ai();
    assert!(b.is_active());
    assert_eq!(b.strength(), 100);
    assert_eq!(b.fuse_timer(), 254);
}

#[test]
fn occupy_flame_list() {
    let _clock = take_clock();
    reset();
    let slot = bullet_type_slot(8);
    bullet_type_set_field(slot, 0, 8); // Type = BULLET_FLAME
    let mut b = Bullet::new(BULLET_FLAME);
    b.set_coord(xy(0x1080, 0x2080));
    let list = b.occupy_list();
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
    assert_eq!(vals[0], 0);
    assert_eq!(vals.len(), 5);
    assert_eq!(*vals.last().unwrap(), 32767);
}

#[test]
fn init_frees_pool() {
    let _clock = take_clock();
    reset();
    let before = pool_free_all_calls();
    let _b = Bullet::new(BULLET_SSM);
    init();
    assert_eq!(pool_free_all_calls(), before + 1);
    assert_eq!(unsafe { BulletPoolClass::Count(&*bullets()) }, 0);
}
