// Parity vs shipped TIBERIANDAWN/ANIM.CPP values (verified against
// cpp/harness/anim_td_diff.cpp, 1401 checks).
use cnc_anim_td::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn xyu(x: i32, y: i32) -> u32 {
    ((x & 0xFFFF) as u32) | (((y & 0xFFFF) as u32) << 16)
}
fn cc(cx: i32, cy: i32) -> u32 {
    xyu(cx * 256 + 128, cy * 256 + 128)
}
fn reset() {
    init();
    reset_registry();
    set_frame(0);
    set_game_active(true);
    set_scenario_init(0);
    set_game_to_play(0);
    set_game_speed(0);
    set_player_ptr(std::ptr::null_mut());
    unsafe {
        cnc_anim_td_map_reset();
        cnc_anim_td_cells_reset();
    }
    logic_clear();
    reset_counters();
}
fn tt_reset(ty: AnimType) {
    let s = anim_type_slot(ty as i32);
    for f in 0..=22 {
        let mut dflt: i64 = 0;
        if f == 9 {
            dflt = 1;
        }
        if f == 12 {
            dflt = -1;
        }
        if f == 13 {
            dflt = 0x100;
        }
        if f == 0 || f == 11 || f == 14 || f == 10 {
            dflt = -1;
        }
        anim_type_set_field(s, f, dflt);
    }
    anim_type_set_image(s, 0);
}
fn tt_set(ty: AnimType, field: i32, v: i64) {
    anim_type_set_field(anim_type_slot(ty as i32), field, v);
}
fn tt_type(ty: AnimType) {
    tt_reset(ty);
    tt_set(ty, 0, ty as i64);
}
fn house_setup(h: HousesType) -> *mut HouseClass {
    let ht = housetype_new(h);
    let house = make_house(h);
    unsafe {
        (*house).Class = ht;
    }
    house
}
fn building(stype: StructType, coord: u32, house: *mut HouseClass) -> *mut BuildingClass {
    let b = make_building();
    unsafe {
        cnc_anim_td_building_set_type(b, stype as i32);
        (*b).Coord = coord;
        (*b).House = house;
        (*b).IsInLimbo = 0; // fixture Unlimbo so Logic scans blame this building
    }
    register_object(b as *mut ObjectClass);
    b
}
fn techno(rtti: RTTIType, id: i32, coord: u32, house: *mut HouseClass) -> *mut TechnoClass {
    let t = make_techno(rtti, id);
    unsafe {
        (*t).Coord = coord;
        (*t).House = house;
    }
    register_object(t as *mut ObjectClass);
    t
}

#[test]
fn constants_pinned() {
    assert_eq!(AnimType_ANIM_FIRE_SMALL, 30);
    assert_eq!(AnimType_ANIM_ATOM_BLAST, 60);
    assert_eq!(AnimType_ANIM_NONE, -1);
    assert_eq!(WarheadType_WARHEAD_FIRE, 3);
    assert_eq!(WarheadType_WARHEAD_PB, 5);
    assert_eq!(WarheadType_WARHEAD_NONE, -1);
    assert_eq!(WindowNumberType_WINDOW_TACTICAL, 2);
    assert_eq!(WindowNumberType_WINDOW_VIRTUAL, 7);
}

#[test]
fn ctor_loops_and_lazy_stages() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, -1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, -1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 2);
    tt_type(AnimType_ANIM_SMOKE_M);
    tt_set(AnimType_ANIM_SMOKE_M, 8, 4);
    tt_set(AnimType_ANIM_SMOKE_M, 7, 4);
    tt_set(AnimType_ANIM_SMOKE_M, 9, -1);
    unsafe {
        cnc_anim_td_buildframe_set_count(7);
        let a2 = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 2, 3, false);
        assert_eq!((*a2).Loops, 6); // loop 3 * Class Loops 2
        assert_eq!(
            anim_type_get_field(anim_type_slot(AnimType_ANIM_FIRE_SMALL as i32), 8),
            7
        ); // lazy Stages from build-frame count
        let a3 = anim_new(AnimType_ANIM_SMOKE_M, cc(12, 12), 0, 5, false);
        assert_eq!((*a3).Loops, -1); // negative Class Loops passes through
    }
}

#[test]
fn ai_end_deletes() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, 2);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, 2);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 4, 1);
    unsafe {
        let a = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 0, 1, false);
        for _ in 0..4 {
            AnimClass::AI(&mut *a);
        }
        assert_eq!((*a).IsActive, 0);
        assert_eq!((*a).AnimFlags & 1, 0);
        assert_eq!((*a).Stage.Stage, 3);
    }
}

#[test]
fn bitfield_word_layout() {
    // ANIM.H: four `unsigned :1` share one word before VisibleFlags.
    assert_eq!(
        std::mem::offset_of!(AnimClass, VisibleFlags),
        std::mem::offset_of!(AnimClass, AnimFlags) + 4
    );
}

#[test]
fn damage_ticks() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, 9);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, 9);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 4, 1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 3, 300);
    unsafe {
        let o = make_object(RTTIType_RTTI_UNIT, 3);
        (*o).Coord = cc(15, 15);
        register_object(o);
        let a = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 0, 1, false);
        (*a).Object = o;
        (*o).DamageResult = ResultType_RESULT_NONE;
        AnimClass::AI(&mut *a); // brand-new clear
        AnimClass::AI(&mut *a);
        AnimClass::AI(&mut *a);
        assert_eq!((*o).TakeDamageCalls, 2);
        (*o).DamageResult = ResultType_RESULT_DESTROYED;
        AnimClass::AI(&mut *a);
        assert_eq!((*o).TakeDamageCalls, 3);
        assert_eq!((*o).Strength, 252); // 255 - 3 ticks
        assert_eq!((*a).IsActive, 0); // Delete_This on DESTROYED
    }
}

#[test]
fn loop_chain() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, 4);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, 3);
    tt_set(AnimType_ANIM_FIRE_SMALL, 6, 1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 5, 0);
    tt_set(AnimType_ANIM_FIRE_SMALL, 4, 1);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 2);
    tt_set(AnimType_ANIM_FIRE_SMALL, 11, AnimType_ANIM_SMOKE_M as i64);
    tt_set(AnimType_ANIM_FIRE_SMALL, 2, 99);
    tt_type(AnimType_ANIM_SMOKE_M);
    tt_set(AnimType_ANIM_SMOKE_M, 8, 5);
    tt_set(AnimType_ANIM_SMOKE_M, 7, 5);
    tt_set(AnimType_ANIM_SMOKE_M, 5, 2);
    tt_set(AnimType_ANIM_SMOKE_M, 4, 3);
    tt_set(AnimType_ANIM_SMOKE_M, 9, 1);
    unsafe {
        let a = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 0, 1, false);
        for _ in 0..12 {
            AnimClass::AI(&mut *a);
        }
        assert_eq!((*(*a).Class).Type, AnimType_ANIM_SMOKE_M);
        assert_eq!((*a).Stage.Stage, 3);
        assert_eq!((*a).Stage.Rate, 3);
    }
}

#[test]
fn atom_middle() {
    let _g = lock();
    reset();
    let hi = house_setup(HousesType_HOUSE_GOOD);
    let _htbad = house_setup(HousesType_HOUSE_BAD);
    let temple = building(StructType_STRUCT_TEMPLE, cc(20, 20), hi);
    let _eye = building(StructType_STRUCT_EYE, cc(22, 22), hi);
    let backup = techno(RTTIType_RTTI_UNIT, 31, cc(21, 21), hi);
    logic_submit(backup as *mut ObjectClass);
    logic_submit(temple as *mut ObjectClass);
    logic_submit(_eye as *mut ObjectClass);
    tt_type(AnimType_ANIM_ATOM_BLAST);
    tt_set(AnimType_ANIM_ATOM_BLAST, 8, 2);
    tt_set(AnimType_ANIM_ATOM_BLAST, 7, 2);
    tt_set(AnimType_ANIM_ATOM_BLAST, 9, 1);
    unsafe {
        let a = anim_new(AnimType_ANIM_ATOM_BLAST, cc(20, 20), 1, 1, false);
        (*a).OwnerHouse = HousesType_HOUSE_GOOD;
        reset_counters();
        AnimClass::Middle(a);
        assert_eq!(cnc_anim_td_explosion_calls(), 81);
        assert_eq!(cnc_anim_td_explosion_strength(), 333); // 1000 / 3
        assert_eq!(
            cnc_anim_td_explosion_warhead(),
            WarheadType_WARHEAD_FIRE as i32
        );
        assert_eq!(SmudgeClass::LiveCount(), 81);
        assert_eq!(cnc_anim_td_fade_last_ticks(), 15);
    }
}

#[test]
fn ion_middle() {
    let _g = lock();
    reset();
    let hi = house_setup(HousesType_HOUSE_GOOD);
    let eye = building(StructType_STRUCT_EYE, cc(22, 22), hi);
    logic_submit(eye as *mut ObjectClass);
    tt_type(AnimType_ANIM_ION_CANNON);
    tt_set(AnimType_ANIM_ION_CANNON, 8, 2);
    tt_set(AnimType_ANIM_ION_CANNON, 7, 2);
    tt_set(AnimType_ANIM_ION_CANNON, 9, 1);
    unsafe {
        let a = anim_new(AnimType_ANIM_ION_CANNON, cc(20, 20), 1, 1, false);
        (*a).OwnerHouse = HousesType_HOUSE_GOOD;
        reset_counters();
        AnimClass::Middle(a);
        assert_eq!(cnc_anim_td_explosion_calls(), 1);
        assert_eq!(cnc_anim_td_explosion_strength(), 600);
        assert_eq!(
            cnc_anim_td_explosion_warhead(),
            WarheadType_WARHEAD_PB as i32
        );
        assert_eq!(cnc_anim_td_explosion_source() as *mut BuildingClass, eye);
    }
}

#[test]
fn draw_shape_recorder() {
    let _g = lock();
    reset();
    let hi = house_setup(HousesType_HOUSE_GOOD);
    unsafe {
        cnc_anim_td_map_set_shadow(0x1111usize);
        cnc_anim_td_map_set_white(0x2222usize);
        cnc_anim_td_map_set_translucent(0x3333usize);
        cnc_anim_td_map_set_remap(HousesType_HOUSE_GOOD as i32, 0, 0x4444usize);
        cnc_anim_td_buildframe_set_height(20);
    }
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, 3);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, 3);
    tt_set(AnimType_ANIM_FIRE_SMALL, 5, 5);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 1);
    anim_type_set_image(anim_type_slot(AnimType_ANIM_FIRE_SMALL as i32), 0x1234);
    unsafe {
        let a = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 5, 1, false);
        StageClass::Set_Stage(&raw mut (*a).Stage, 1);
        reset_counters();
        AnimClass::Draw_It(&mut *a, 100, 100, WindowNumberType_WINDOW_TACTICAL);
        assert_eq!(cnc_anim_td_draw_shape_calls(), 1);
        assert_eq!(cnc_anim_td_draw_shape_num(), 6); // Start 5 + Stage 1
        assert_eq!(cnc_anim_td_draw_shape_x(), 100);
        assert_eq!(cnc_anim_td_draw_shape_y(), 100);
        assert_eq!(cnc_anim_td_draw_shape_window(), 2);
        assert_eq!(cnc_anim_td_draw_shape_flags(), 48); // 32|16
                                                        // beyond Stages: tactical draws nothing
        StageClass::Set_Stage(&raw mut (*a).Stage, 5);
        reset_counters();
        AnimClass::Draw_It(&mut *a, 100, 100, WindowNumberType_WINDOW_TACTICAL);
        assert_eq!(cnc_anim_td_draw_shape_calls(), 0);
        let _ = hi;
    }
}

#[test]
fn attach_sort_overlap_shorten() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_FIRE_SMALL);
    tt_set(AnimType_ANIM_FIRE_SMALL, 8, 2);
    tt_set(AnimType_ANIM_FIRE_SMALL, 7, 2);
    tt_set(AnimType_ANIM_FIRE_SMALL, 9, 1);
    tt_type(AnimType_ANIM_MOVE_FLASH);
    tt_set(AnimType_ANIM_MOVE_FLASH, 8, 2);
    tt_set(AnimType_ANIM_MOVE_FLASH, 7, 2);
    tt_set(AnimType_ANIM_MOVE_FLASH, 9, 1);
    tt_type(AnimType_ANIM_CHEM_N);
    tt_set(AnimType_ANIM_CHEM_N, 8, 2);
    tt_set(AnimType_ANIM_CHEM_N, 7, 2);
    tt_set(AnimType_ANIM_CHEM_N, 9, 1);
    unsafe {
        let o = make_object(RTTIType_RTTI_UNIT, 7);
        (*o).Coord = cc(20, 20);
        register_object(o);
        let a = anim_new(AnimType_ANIM_FIRE_SMALL, cc(10, 10), 1, 1, false);
        let am = anim_new(AnimType_ANIM_MOVE_FLASH, cc(10, 10), 1, 1, false);
        let ac = anim_new(AnimType_ANIM_CHEM_N, cc(10, 10), 1, 1, false);
        AnimClass::Attach_To(a, o);
        AnimClass::Sort_Above(am, ((2u32 << 12) | 7) as u16);
        assert_eq!(
            AnimClass::Sort_Y(&*a),
            xyu(20 * 256 + 128, 20 * 256 + 128 + 1)
        );
        assert_eq!(AnimClass::Center_Coord(&*a), cc(10, 10));
        assert_eq!(
            AnimClass::Sort_Y(&*am),
            xyu(20 * 256 + 128, 20 * 256 + 128 + 1)
        );
        let lst = AnimClass::Overlap_List(&*ac);
        let expect: [i16; 8] = [0, -64, -65, -63, -128, -127, -129, 32767];
        for (i, &e) in expect.iter().enumerate() {
            assert_eq!(*lst.add(i), e);
        }
        Shorten_Attached_Anims_120(o);
        assert_eq!((*a).Loops, 0);
        assert_eq!((*am).Loops, 1);
    }
}

#[test]
fn killtime_deletes_on_ai() {
    let _g = lock();
    reset();
    tt_type(AnimType_ANIM_SMOKE_M);
    tt_set(AnimType_ANIM_SMOKE_M, 8, 4);
    tt_set(AnimType_ANIM_SMOKE_M, 7, 4);
    tt_set(AnimType_ANIM_SMOKE_M, 9, 1);
    tt_set(AnimType_ANIM_SMOKE_M, 16, 1); // IsGroundLayer
    unsafe {
        cnc_anim_td_filetime_set(200, 0);
        let a = anim_new(AnimType_ANIM_SMOKE_M, cc(12, 12), 0, 1, false);
        (*a).KillTime = 100;
        AnimClass::AI(&mut *a);
        assert_eq!((*a).IsActive, 0);
    }
}
