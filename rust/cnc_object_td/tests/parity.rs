//! Parity pins for `ObjectClass`/`ObjectTypeClass`
//! (`TIBERIANDAWN/OBJECT.CPP`), read off the shipped source. The C++
//! differential harness (`cpp/harness/object_td_diff.cpp`) drives the
//! same operations against the extraction.
//!
//! One sequential suite: the recorder globals are process-global, so
//! the cases run in a fixed order in a single test.

use cnc_object_td::*;

fn make_type(immune: bool, sentient: bool, max_strength: u16, name: i32) -> ObjectTypeClass {
    unsafe {
        let mut raw: ObjectTypeClass = std::mem::zeroed();
        ObjectTypeClass::construct(
            &raw mut raw,
            sentient,
            false,
            false,
            false,
            true,
            true,
            false,
            immune,
            name,
            b"TEST\0".as_ptr() as *const std::ffi::c_char,
            0,
            max_strength,
        );
        raw
    }
}

macro_rules! damage {
    ($obj:expr, $amount:expr, $source:expr) => {{
        let mut dmg: i32 = $amount;
        let result = $obj.take_damage(&raw mut dmg, 0, 0, $source);
        (result, dmg)
    }};
}

#[test]
fn shipped_constants() {
    assert_eq!(REFRESH_EOL, 32767);
    assert_eq!(TARGET_NONE, 0);
    assert_eq!(CONQUER_PATH_MAX, 9);
    assert_eq!(HousesType_HOUSE_NONE as i32, -1);
    assert_eq!(EventType_EVENT_NONE as i32, -1);
    assert_eq!(RTTIType_RTTI_INFANTRY as i32, 1);
    assert_eq!(FacingType_FACING_NONE as i32, -1);
}

#[test]
fn parity_suite() {
    // --- ObjectTypeClass ctor + one-line queries (OBJECT.CPP:111-269)
    let ty = ObjectType::new(
        true,
        false,
        true,
        false,
        true,
        true,
        false,
        true,
        42,
        b"ABCD\0".as_ptr() as *const std::ffi::c_char,
        3,
        77,
    );
    assert_eq!(ty.is_sentient(), 1);
    assert_eq!(ty.is_flammable(), 0);
    assert_eq!(ty.is_crushable(), 1);
    assert_eq!(ty.is_stealthy(), 0);
    assert_eq!(ty.is_selectable(), 1);
    assert_eq!(ty.is_legal_target(), 1);
    assert_eq!(ty.is_insignificant(), 0);
    assert_eq!(ty.is_immune(), 1);
    assert_eq!(ty.name(), 42);
    assert_eq!(ty.armor(), 3);
    assert_eq!(ty.max_strength(), 77);
    assert_eq!(ty.ini_name(), [65, 66, 67, 68, 0, 0, 0, 0, 0]);
    assert_eq!(ty.max_pips(), 0);
    assert_eq!(ty.dimensions(), (10, 10));
    assert_eq!(ty.cost_of(), 0);
    assert_eq!(ty.time_to_build(HousesType_HOUSE_NONE), 0);
    assert!(ty.who_can_build_me().is_null());
    assert!(ty.get_cameo_data().is_null());
    assert!(ty.get_image_data().is_null());
    let occupy = ty.occupy_list();
    assert_eq!(unsafe { *occupy }, 0);
    assert_eq!(unsafe { *occupy.add(1) }, REFRESH_EOL);
    let overlap = ty.overlap_list();
    assert_eq!(unsafe { *overlap }, REFRESH_EOL);

    // --- ObjectClass ctor defaults (OBJECT.CPP:290-303)
    let mut obj = GameObject::new();
    assert_eq!(obj.coord(), 0xFFFF_FFFF);
    assert_eq!(obj.strength(), 255);
    assert_eq!(obj.is_in_limbo(), 1);
    assert_eq!(obj.is_down(), 0);
    assert_eq!(obj.is_to_damage(), 0);
    assert_eq!(obj.is_to_display(), 0);
    assert_eq!(obj.is_selected(), 0);
    assert_eq!(obj.is_selected_mask(), 0);
    assert_eq!(obj.is_anim_attached(), 0);
    assert_eq!(obj.owner_house(), HousesType_HOUSE_NONE);
    assert_eq!(obj.get_mission() as i32, -1);

    // --- Coordinate defaults all answer Coord (OBJECT.CPP:556-566)
    obj.set_coord(0xABCDEF01);
    assert_eq!(obj.target_coord(), 0xABCDEF01);
    assert_eq!(obj.center_coord(), 0xABCDEF01);
    assert_eq!(obj.render_coord(), 0xABCDEF01);
    assert_eq!(obj.docking_coord(), 0xABCDEF01);
    assert_eq!(obj.sort_y(), 0xABCDEF01);
    assert_eq!(obj.fire_coord(0), 0xABCDEF01);
    let fire = obj.fire_data(0);
    assert_eq!(fire.Center, 0xABCDEF01);
    assert_eq!(fire.Distance, 0);
    assert_eq!(obj.as_target(), TARGET_NONE);
    assert_eq!(obj.weapon_range(0), 0);
    assert!(!obj.in_range(0xABCDEF01, 10));
    assert!(!obj.catch_fire());
    assert_eq!(obj.exit_object(), 0);

    // --- Dispatch overrides stand in for the derived-class answers
    assert_eq!(obj.what_am_i() as i32, 23);
    assert!(!obj.is_techno());
    assert_eq!(obj.in_which_layer() as i32, 0);
    obj.set_techno_override(true);
    assert!(obj.is_techno());
    obj.set_techno_override(false);
    assert!(!obj.is_techno());
    obj.set_layer_override(2);
    assert_eq!(obj.in_which_layer() as i32, 2);
    obj.set_layer_override(-1);
    assert_eq!(obj.in_which_layer() as i32, -1);
    obj.set_rtti_override(RTTIType_RTTI_INFANTRY as i32);
    assert_eq!(obj.what_am_i(), RTTIType_RTTI_INFANTRY);

    // --- Full_Name + Health_Ratio read through ClassOf
    let raw_ty = make_type(false, false, 100, 7);
    obj.set_class_of(&raw const raw_ty);
    assert_eq!(obj.full_name(), 7);
    obj.set_strength(50);
    assert_eq!(obj.health_ratio(), 128);
    obj.set_strength(100);
    assert_eq!(obj.health_ratio(), 256);
    obj.set_strength(0);
    assert_eq!(obj.health_ratio(), 0);
    let raw_ty0 = make_type(false, false, 0, 7);
    obj.set_class_of(&raw const raw_ty0);
    obj.set_strength(10);
    assert_eq!(obj.health_ratio(), 65535);

    // --- Take_Damage ladder (OBJECT.CPP:1383-1467), identity modify
    world_reset();
    let mut house = GameHouse::new(0);
    house.link_class();
    set_player_ptr(house.ptr());
    assert_eq!(player_ptr(), house.ptr());
    let ladder_ty = make_type(false, false, 100, 7);
    let mut victim = GameObject::new();
    victim.set_class_of(&raw const ladder_ty);
    victim.set_strength(100);
    let (result, applied) = damage!(victim, 10, std::ptr::null_mut());
    assert_eq!(result as i32, 1);
    assert_eq!(applied, 10);
    assert_eq!(victim.strength(), 90);
    let (result, applied) = damage!(victim, 60, std::ptr::null_mut());
    assert_eq!(result as i32, 2);
    assert_eq!(applied, 60);
    assert_eq!(victim.strength(), 30);
    let (result, applied) = damage!(victim, 29, std::ptr::null_mut());
    assert_eq!(result as i32, 3);
    assert_eq!(applied, 29);
    assert_eq!(victim.strength(), 1);
    let (result, applied) = damage!(victim, 5, std::ptr::null_mut());
    assert_eq!(result as i32, 4);
    assert_eq!(applied, 1);
    assert_eq!(victim.strength(), 0);
    let (result, applied) = damage!(victim, 5, std::ptr::null_mut());
    assert_eq!(result as i32, 0);
    assert_eq!(applied, 5);
    assert_eq!(victim.strength(), 0);

    // --- Take_Damage immune and zero guards
    let immune_ty = make_type(true, false, 100, 7);
    let mut immune_obj = GameObject::new();
    immune_obj.set_class_of(&raw const immune_ty);
    immune_obj.set_strength(100);
    let (result, applied) = damage!(immune_obj, 10, std::ptr::null_mut());
    assert_eq!(result as i32, 0);
    assert_eq!(applied, 10);
    assert_eq!(immune_obj.strength(), 100);
    let (result, applied) = damage!(victim, 0, std::ptr::null_mut());
    assert_eq!(result as i32, 0);
    assert_eq!(applied, 0);

    // --- Take_Damage knob returning zero stops after Modify_Damage
    world_reset();
    set_player_ptr(house.ptr());
    set_modify_damage_return(0);
    let mut knob_obj = GameObject::new();
    knob_obj.set_class_of(&raw const ladder_ty);
    knob_obj.set_strength(100);
    let (result, applied) = damage!(knob_obj, 10, std::ptr::null_mut());
    assert_eq!(result as i32, 0);
    assert_eq!(applied, 0);
    assert_eq!(knob_obj.strength(), 100);
    assert_eq!(modify_damage_calls(), 1);
    set_modify_damage_return(-1);

    // --- Take_Damage trigger springs only on non-fatal sourced hits
    let mut trigger = TriggerClass {
        SpringCalls: 0,
        LastEvent: EventType_EVENT_NONE,
        LastObject: std::ptr::null_mut(),
    };
    let mut source = GameTechno::new();
    let source_ptr = source.object() as *mut TechnoClass;
    let mut trig_obj = GameObject::new();
    trig_obj.set_class_of(&raw const ladder_ty);
    trig_obj.set_strength(100);
    trig_obj.set_trigger(&raw mut trigger);
    let (result, _) = damage!(trig_obj, 10, source_ptr);
    assert_eq!(result as i32, 1);
    assert_eq!(trigger.SpringCalls, 1);
    assert_eq!(trigger.LastEvent as i32, 2);
    assert_eq!(trigger.LastObject as *const ObjectClass, trig_obj.raw());
    let (result, _) = damage!(trig_obj, 500, source_ptr);
    assert_eq!(result as i32, 4);
    assert_eq!(trig_obj.strength(), 0);
    assert_eq!(trigger.SpringCalls, 1);

    // --- Limbo/Unlimbo gates (OBJECT.CPP:1140-1219)
    world_reset();
    let gate_ty = make_type(false, false, 100, 7);
    let mut gate = GameObject::new();
    gate.set_class_of(&raw const gate_ty);
    assert!(!gate.limbo());
    gate.set_is_down(true);
    assert!(!gate.unlimbo(0x1111, 0));
    assert_eq!(gate.coord(), 0xFFFF_FFFF);
    gate.set_is_down(false);
    gate.set_can_enter(5);
    assert!(!gate.unlimbo(0x2222, 0));
    assert_eq!(gate.is_in_limbo(), 1);
    assert_eq!(gate.coord(), 0xFFFF_FFFF);
    gate.set_can_enter(0);
    assert!(!gate.unlimbo(0x3333, 0));
    assert_eq!(gate.is_in_limbo(), 0);
    assert_eq!(gate.coord(), 0x3333);

    // --- Limbo/Unlimbo success path
    let mut placed = GameObject::new();
    placed.set_class_of(&raw const gate_ty);
    placed.set_is_active(true);
    assert!(placed.unlimbo(0x4444, 0));
    assert_eq!(placed.coord(), 0x4444);
    assert_eq!(placed.is_in_limbo(), 0);
    assert_eq!(placed.is_down(), 1);
    assert_eq!(placed.is_to_display(), 1);
    assert!(placed.limbo());
    assert_eq!(placed.is_in_limbo(), 1);
    assert_eq!(placed.is_down(), 0);
    assert_eq!(placed.is_to_display(), 0);
    assert!(!placed.limbo());

    // --- Techno/foot recorder spot checks
    let mut techno = GameTechno::new();
    assert_eq!(techno.risk(), 0);
    techno.set_risk(9);
    assert_eq!(techno.risk(), 9);
    let techno_flag = unsafe { (*techno.object()).Is_Techno() };
    assert!(techno_flag);
    let mut foot = GameFoot::new();
    let foot_rtti = unsafe { (*foot.object()).What_Am_I() };
    assert_eq!(foot_rtti, RTTIType_RTTI_INFANTRY);

    // --- Debug_Dump exercises the Mono recorder + Printf formatter
    set_player_ptr(house.ptr());
    let mut mono = GameMono::new();
    placed.debug_dump(mono.ptr());
}
