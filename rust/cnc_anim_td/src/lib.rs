//! `AnimClass` -- `TIBERIANDAWN/ANIM.CPP`, translated.
//! Closure flattened in `cpp/extracted/anim_td/`; base-field hoisting,
//! nested StageClass subobject, dropped `~AnimClass`/default ctors,
//! pool `new` sites and recorder globals restored by
//! `tools/patch_anim_td_output.py`. TD TARGET encoding: u16, kind<<12.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::{c_char, c_void};

pub fn frame_get() -> i32 {
    unsafe { *Frame_63_get() }
}
pub fn set_frame(v: i32) {
    unsafe { *Frame_63_get_mut() = v }
}
pub fn game_active() -> bool {
    unsafe { *GameActive_64_get() }
}
pub fn set_game_active(v: bool) {
    unsafe { *GameActive_64_get_mut() = v }
}
pub fn scenario_init() -> i32 {
    unsafe { *ScenarioInit_65_get() }
}
pub fn set_scenario_init(v: i32) {
    unsafe { *ScenarioInit_65_get_mut() = v }
}
pub fn game_to_play() -> i32 {
    unsafe { *GameToPlay_0_get() }
}
pub fn set_game_to_play(v: i32) {
    unsafe { *GameToPlay_0_get_mut() = v }
}
pub fn game_speed() -> i32 {
    unsafe { *GameSpeed_98_get() }
}
pub fn set_game_speed(v: i32) {
    unsafe { *GameSpeed_98_get_mut() = v }
}
pub fn random_pick_calls() -> i32 {
    unsafe { *RandomPickCalls_43_get() }
}
pub fn set_player_ptr(h: *mut HouseClass) {
    unsafe { *PlayerPtr_66_get_mut() = h }
}
pub fn player_ptr() -> *mut HouseClass {
    unsafe { *PlayerPtr_66_get() }
}
pub fn anims() -> &'static mut AnimPoolClass {
    unsafe { Anims_92_get_mut() }
}
pub fn map() -> &'static mut MapClass {
    unsafe { Map_70_get_mut() }
}
pub fn logic() -> &'static mut LogicStub {
    unsafe { Logic_71_get_mut() }
}
pub fn init() {
    unsafe { AnimClass::Init() }
}
pub fn pool_id(ptr: *const AnimClass) -> i32 {
    unsafe { AnimPoolClass::ID(&raw const (*Anims_92_get_mut()), ptr) }
}
pub fn anims_count() -> i32 {
    unsafe { AnimPoolClass::Count(&raw const (*Anims_92_get_mut())) }
}
pub fn pool_ptr(i: i32) -> *mut AnimClass {
    unsafe { AnimPoolClass::Ptr(&raw const (*Anims_92_get_mut()), i) }
}
pub fn register_object(obj: *mut ObjectClass) {
    unsafe { Stub_RegisterObject_137(obj) }
}
pub fn unregister_object(obj: *mut ObjectClass) {
    unsafe { Stub_UnregisterObject_138(obj) }
}
pub fn reset_registry() {
    unsafe { Stub_ResetRegistry_139() }
}
pub fn set_explosion_victim(v: *mut c_void) {
    unsafe { BulletStub_SetExplosionVictim_143(v) }
}
pub fn anim_type_slot(anim: i32) -> *mut AnimTypeClass {
    unsafe { AnimStub_TypeSlot_136(anim) }
}
pub fn anim_type_set_field(slot: *mut AnimTypeClass, field: i32, value: i64) {
    unsafe {
        match field {
            0 => (*slot).Type = value as AnimType,
            1 => (*slot).Size = value as i32,
            2 => (*slot).Biggest = value as i32,
            3 => (*slot).Damage = value as u32,
            4 => (*slot).Delay = value as u8,
            5 => (*slot).Start = value as i32,
            6 => (*slot).LoopStart = value as i32,
            7 => (*slot).LoopEnd = value as i32,
            8 => (*slot).Stages = value as i32,
            9 => (*slot).Loops = value as c_char,
            10 => (*slot).Sound = value as VocType,
            11 => (*slot).ChainTo = value as AnimType,
            12 => (*slot).VirtualStages = value as i32,
            13 => (*slot).VirtualScale = value as i32,
            14 => (*slot).VirtualAnim = value as AnimType,
            15 => (*slot).IsNormalized = value as u32,
            16 => (*slot).IsGroundLayer = value as u32,
            17 => (*slot).IsTranslucent = value as u32,
            18 => (*slot).IsWhiteTrans = value as u32,
            19 => (*slot).IsFlameThrower = value as u32,
            20 => (*slot).IsScorcher = value as u32,
            21 => (*slot).IsCraterForming = value as u32,
            22 => (*slot).IsSticky = value as u32,
            _ => {}
        }
    }
}
pub fn anim_type_get_field(slot: *const AnimTypeClass, field: i32) -> i64 {
    unsafe {
        match field {
            0 => (*slot).Type as i64,
            1 => (*slot).Size as i64,
            2 => (*slot).Biggest as i64,
            3 => (*slot).Damage as i64,
            4 => (*slot).Delay as i64,
            5 => (*slot).Start as i64,
            6 => (*slot).LoopStart as i64,
            7 => (*slot).LoopEnd as i64,
            8 => (*slot).Stages as i64,
            9 => (*slot).Loops as i64,
            10 => (*slot).Sound as i64,
            11 => (*slot).ChainTo as i64,
            12 => (*slot).VirtualStages as i64,
            13 => (*slot).VirtualScale as i64,
            14 => (*slot).VirtualAnim as i64,
            15 => (*slot).IsNormalized as i64,
            16 => (*slot).IsGroundLayer as i64,
            17 => (*slot).IsTranslucent as i64,
            18 => (*slot).IsWhiteTrans as i64,
            19 => (*slot).IsFlameThrower as i64,
            20 => (*slot).IsScorcher as i64,
            21 => (*slot).IsCraterForming as i64,
            22 => (*slot).IsSticky as i64,
            _ => 0,
        }
    }
}
pub fn anim_type_set_image(slot: *mut AnimTypeClass, image: usize) {
    unsafe { (*slot).ImageData = image as *const c_void }
}
pub fn make_house(h: HousesType) -> *mut HouseClass {
    unsafe { HouseClass::As_Pointer(h) }
}
pub fn house_pool(i: i32) -> *mut HouseClass {
    unsafe { &raw mut (*CNC_Houses_144_get_mut())[i as usize] }
}
pub fn housetype_new(h: HousesType) -> *mut HouseTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseTypeClass>() }));
    unsafe { HouseTypeClass::construct_1(p, h) };
    p
}
pub fn make_object(rtti: RTTIType, id: i32) -> *mut ObjectClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<ObjectClass>() }));
    unsafe { ObjectClass::construct_2(p, rtti, id) };
    unsafe { AbstractClass::Set_Active(std::ptr::addr_of_mut!(*p) as *mut AbstractClass) };
    p
}
pub fn make_techno(rtti: RTTIType, id: i32) -> *mut TechnoClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<TechnoClass>() }));
    unsafe { TechnoClass::construct_2(p, rtti, id) };
    unsafe { AbstractClass::Set_Active(std::ptr::addr_of_mut!(*p) as *mut AbstractClass) };
    p
}
pub fn make_building() -> *mut BuildingClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingClass>() }));
    let x = NoInitClass {};
    unsafe { BuildingClass::construct_1(p, &raw const x) };
    (*p).RTTI = RTTIType_RTTI_BUILDING;
    (*p).IsInLimbo = 1;
    unsafe { AbstractClass::Set_Active(std::ptr::addr_of_mut!(*p) as *mut AbstractClass) };
    p
}
pub fn make_unit() -> *mut UnitClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<UnitClass>() }));
    let x = NoInitClass {};
    unsafe { UnitClass::construct_1(p, &raw const x) };
    (*p).RTTI = RTTIType_RTTI_UNIT;
    (*p).IsInLimbo = 1;
    unsafe { AbstractClass::Set_Active(std::ptr::addr_of_mut!(*p) as *mut AbstractClass) };
    p
}
pub fn anim_new(
    animnum: AnimType,
    coord: u32,
    timedelay: u8,
    loop_: c_char,
    alt: bool,
) -> *mut AnimClass {
    unsafe {
        let p = AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass;
        if !p.is_null() {
            AnimClass::construct_1(p, animnum, coord, timedelay, loop_, alt);
        }
        p
    }
}
pub fn anim_free(f: *mut AnimClass) {
    unsafe {
        if !f.is_null() && (*f).IsActive != 0 {
            AnimClass::destroy(f);
            AnimClass::operator_delete(f as *mut c_void);
        }
    }
}
pub fn map_cell(cell: i16) -> *mut CellClass {
    unsafe { &raw mut (*StubMapCells_69_get_mut())[(cell as u16 & 0x3FFF) as usize] }
}
pub fn logic_submit(obj: *mut ObjectClass) {
    unsafe { LogicStub::Submit(Logic_71_get_mut(), obj) }
}
pub fn logic_clear() {
    unsafe {
        let l = Logic_71_get_mut();
        l.CountVal = 0;
        l.SubmitCalls = 0;
        l.DeleteCalls = 0;
        for i in 0..64 {
            l.Items[i] = std::ptr::null_mut();
        }
    }
}
pub fn reset_counters() {
    unsafe {
        *DrawShapeCalls_74_get_mut() = 0;
        *ExplosionCalls_84_get_mut() = 0;
        *ExplosionLastCoord_85_get_mut() = 0;
        *ExplosionLastStrength_86_get_mut() = 0;
        *ExplosionLastWarhead_87_get_mut() = -1;
        *ExplosionLastSource_88_get_mut() = std::ptr::null_mut();
        *DrawShapeCalls_74_get_mut() = 0;
        *DrawShapeLastX_75_get_mut() = 0;
        *DrawShapeLastY_76_get_mut() = 0;
        *DrawShapeLastNum_77_get_mut() = 0;
        *DrawShapeLastWindow_78_get_mut() = 0;
        *DrawShapeLastFlags_79_get_mut() = 0;
        *DrawShapeLastShape_80_get_mut() = std::ptr::null();
        *DrawShapeLastFading_81_get_mut() = std::ptr::null();
        *DrawShapeLastGhost_82_get_mut() = std::ptr::null();
        *DrawShapeLastObj_83_get_mut() = std::ptr::null();
        *SoundEffectCalls_145_get_mut() = 0;
        *SoundLastSound_146_get_mut() = -1;
        *SoundLastCoord_147_get_mut() = 0;
        *ShakeScreenCalls_158_get_mut() = 0;
        *ShakeScreenLast_159_get_mut() = 0;
        *FadeCalls_89_get_mut() = 0;
        *FadeLastPalette_90_get_mut() = std::ptr::null();
        *FadeLastTicks_91_get_mut() = 0;
        *BuildFrameCountCalls_148_get_mut() = 0;
        *BuildFrameHeightCalls_150_get_mut() = 0;
        *FileTimeCalls_152_get_mut() = 0;
        *RandomPickCalls_43_get_mut() = 0;
        *ShortenCalls_127_get_mut() = 0;
        let a = Anims_92_get_mut();
        a.AllocateCalls = 0;
        a.FreeCalls = 0;
        a.FreeAllCalls = 0;
        SmudgeClass::Reset();
        let o = Options_100_get_mut();
        o.Normalize_Delay_Calls = 0;
    }
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_make(
    animnum: i32,
    coord: u32,
    timedelay: i32,
    loop_: i32,
    alt: i32,
) -> *mut AnimClass {
    anim_new(
        std::mem::transmute(animnum as i8),
        coord,
        timedelay as u8,
        loop_ as c_char,
        alt != 0,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_free(f: *mut AnimClass) {
    anim_free(f)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_init() {
    init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_ai(f: *mut AnimClass) {
    unsafe { AnimClass::AI(&mut *f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_mark(f: *mut AnimClass, mark: i32) -> i32 {
    unsafe { AnimClass::Mark(&mut *f, std::mem::transmute(mark as u8)) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_it(f: *mut AnimClass, x: i32, y: i32, window: i32) {
    unsafe { AnimClass::Draw_It(&mut *f, x, y, std::mem::transmute(window as u8)) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_render(f: *mut AnimClass, forced: i32) -> i32 {
    unsafe { AnimClass::Render(&mut *f, forced != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_detach(f: *mut AnimClass, target: u32, all: i32) {
    unsafe { AnimClass::Detach(&mut *f, target as u16, all != 0) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_attach_to(f: *mut AnimClass, obj: *mut ObjectClass) {
    unsafe { AnimClass::Attach_To(f, obj) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sort_above(f: *mut AnimClass, target: u32) {
    unsafe { AnimClass::Sort_Above(f, target as u16) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_owner(f: *mut AnimClass, owner: i32) {
    unsafe { AnimClass::Set_Owner(&mut *f, std::mem::transmute(owner as i8)) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_visible_flags(f: *mut AnimClass, flags: u32) {
    unsafe { AnimClass::Set_Visible_Flags(f, flags) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_get_visible_flags(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Get_Visible_Flags(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_make_invisible(f: *mut AnimClass) {
    unsafe { AnimClass::Make_Invisible(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_make_visible(f: *mut AnimClass) {
    unsafe { AnimClass::Make_Visible(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_kill_at(f: *mut AnimClass, kill_time: u64) {
    unsafe { AnimClass::Kill_At(f, kill_time) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_center_coord(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Center_Coord(&*f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sort_y(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Sort_Y(&*f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_in_which_layer(f: *const AnimClass) -> i32 {
    unsafe { AnimClass::In_Which_Layer(&*f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_overlap_list(f: *const AnimClass) -> *const i16 {
    unsafe { AnimClass::Overlap_List(&*f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_occupy_list(f: *const AnimClass) -> *const i16 {
    unsafe { AnimClass::Occupy_List(&*f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_start(f: *mut AnimClass) {
    unsafe { AnimClass::Start(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_middle(f: *mut AnimClass) {
    unsafe { AnimClass::Middle(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_chain(f: *mut AnimClass) {
    unsafe { AnimClass::Chain(f) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_adjust_coord(f: *mut AnimClass, coord: u32) -> u32 {
    unsafe { AnimClass::Adjust_Coord(f, coord) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_as_target(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::As_Target(&*f) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_shorten(obj: *mut ObjectClass) {
    unsafe { Shorten_Attached_Anims_120(obj) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_owner(f: *const AnimClass) -> i32 {
    unsafe { AnimClass::Owner(&*f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_class_of_type(f: *const AnimClass) -> i32 {
    unsafe { AnimClass::to_AnimType(f) as i32 }
}
// -- AnimClass field accessors ------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_coord(f: *const AnimClass) -> u32 {
    unsafe { (*f).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_coord(f: *mut AnimClass, v: u32) {
    unsafe { (*f).Coord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_active(f: *const AnimClass) -> i32 {
    unsafe { (*f).IsActive as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_active(f: *mut AnimClass, v: i32) {
    unsafe { (*f).IsActive = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_rtti(f: *const AnimClass) -> i32 {
    unsafe { (*f).RTTI as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_id(f: *const AnimClass) -> i32 {
    unsafe { (*f).ID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_object(f: *const AnimClass) -> *mut ObjectClass {
    unsafe { (*f).Object }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_object(f: *mut AnimClass, v: *mut ObjectClass) {
    unsafe { (*f).Object = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sort_target(f: *const AnimClass) -> i32 {
    unsafe { (*f).SortTarget as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_sort_target(f: *mut AnimClass, v: u32) {
    unsafe { (*f).SortTarget = v as u16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_owner_house(f: *const AnimClass) -> i32 {
    unsafe { (*f).OwnerHouse as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_owner_house(f: *mut AnimClass, v: i32) {
    unsafe { (*f).OwnerHouse = v as HousesType }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_loops(f: *const AnimClass) -> i32 {
    unsafe { (*f).Loops as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_loops(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Loops = v as c_char }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_delay(f: *const AnimClass) -> i32 {
    unsafe { (*f).Delay as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_delay(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Delay = v as u8 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_accum(f: *const AnimClass) -> i32 {
    unsafe { (*f).Accum as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_accum(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Accum = v as u8 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_stage(f: *const AnimClass) -> i32 {
    unsafe { (*f).Stage.Stage as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_stage(f: *mut AnimClass, v: i32) {
    unsafe { StageClass::Set_Stage(&raw mut (*f).Stage, v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_rate(f: *const AnimClass) -> i32 {
    unsafe { (*f).Stage.Rate as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_rate(f: *mut AnimClass, v: i32) {
    unsafe { StageClass::Set_Rate(&raw mut (*f).Stage, v as u8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_to_delete(f: *const AnimClass) -> i32 {
    unsafe { (((*f).AnimFlags >> 0) & 1) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_is_to_delete(f: *mut AnimClass, v: i32) {
    unsafe { (*f).AnimFlags = ((*f).AnimFlags & !1_u32) | (((v as u32) & 1) << 0) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_brand_new(f: *const AnimClass) -> i32 {
    unsafe { (((*f).AnimFlags >> 1) & 1) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_is_brand_new(f: *mut AnimClass, v: i32) {
    unsafe { (*f).AnimFlags = ((*f).AnimFlags & !2_u32) | (((v as u32) & 1) << 1) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_alternate(f: *const AnimClass) -> i32 {
    unsafe { (((*f).AnimFlags >> 2) & 1) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_is_alternate(f: *mut AnimClass, v: i32) {
    unsafe { (*f).AnimFlags = ((*f).AnimFlags & !4_u32) | (((v as u32) & 1) << 2) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_invisible(f: *const AnimClass) -> i32 {
    unsafe { (((*f).AnimFlags >> 3) & 1) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_is_invisible(f: *mut AnimClass, v: i32) {
    unsafe {
        (*f).IsInLimbo = (*f).IsInLimbo;
        (*f).AnimFlags = ((*f).AnimFlags & !8_u32) | (((v as u32) & 1) << 3)
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_visible_flags(f: *const AnimClass) -> u32 {
    unsafe { (*f).VisibleFlags }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_virtual_anim(f: *const AnimClass) -> *mut AnimClass {
    unsafe { (*f).VirtualAnim }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_virtual_anim(f: *mut AnimClass, v: *mut AnimClass) {
    unsafe { (*f).VirtualAnim = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_kill_time(f: *const AnimClass) -> u64 {
    unsafe { (*f).KillTime }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_kill_time(f: *mut AnimClass, v: u64) {
    unsafe { (*f).KillTime = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_is_to_display(f: *const AnimClass) -> i32 {
    unsafe { (*f).IsToDisplay as i32 }
}
// -- Object fixture makers + fields ------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_object_new(rtti: i32, id: i32) -> *mut ObjectClass {
    make_object(std::mem::transmute(rtti as u8), id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_techno_new(rtti: i32, id: i32) -> *mut TechnoClass {
    make_techno(std::mem::transmute(rtti as u8), id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_building_new() -> *mut BuildingClass {
    make_building()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_unit_new() -> *mut UnitClass {
    make_unit()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_register_object(obj: *mut ObjectClass) {
    register_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_unregister_object(obj: *mut ObjectClass) {
    unregister_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_reset_registry() {
    reset_registry()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_coord(p: *const ObjectClass) -> u32 {
    unsafe { (*p).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_coord(p: *mut ObjectClass, v: u32) {
    unsafe { (*p).Coord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_strength(p: *const ObjectClass) -> i32 {
    unsafe { (*p).Strength as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_strength(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).Strength = v as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_active(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).IsActive = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_limbo(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).IsInLimbo = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_down(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).IsDown = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_to_display(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).IsToDisplay = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_anim_attached(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).IsAnimAttached = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_is_anim_attached(p: *const ObjectClass) -> i32 {
    unsafe { (*p).IsAnimAttached as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_layer(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).LayerVal = std::mem::transmute(v as i8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_mark_calls(p: *const ObjectClass) -> i32 {
    unsafe { (*p).MarkCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_fire_out_calls(p: *const ObjectClass) -> i32 {
    unsafe { (*p).FireOutCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_take_damage_calls(p: *const ObjectClass) -> i32 {
    unsafe { (*p).TakeDamageCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_last_damage(p: *const ObjectClass) -> i32 {
    unsafe { (*p).LastDamage }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_damage_result(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).DamageResult = std::mem::transmute(v as u8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_enter_cell_result(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).EnterCellResult = std::mem::transmute(v as u8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_sentient(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).StubTypeObj.IsSentient = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_footprint(p: *mut ObjectClass, v: i32) {
    unsafe { (*p).StubTypeObj.IsFootprint = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_obj_set_fixup(p: *mut ObjectClass, v: u32) {
    unsafe { (*p).StubTypeObj.FixupCoord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_building_set_type(p: *mut BuildingClass, v: i32) {
    unsafe { (*p).Type = v as StructType }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_unit_set_type(p: *mut UnitClass, v: i32) {
    unsafe { (*p).Type = v as UnitType }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_techno_set_house(p: *mut TechnoClass, h: *mut HouseClass) {
    unsafe { (*p).House = h }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_techno_set_risk(p: *mut TechnoClass, v: i32) {
    unsafe { (*p).RiskValue = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_housetype_new(h: i32) -> *mut HouseTypeClass {
    housetype_new(std::mem::transmute(h as i8))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_house_as_pointer(h: i32) -> *mut HouseClass {
    make_house(std::mem::transmute(h as i8))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_house_pool(i: i32) -> *mut HouseClass {
    house_pool(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_house_set_class(p: *mut HouseClass, t: *mut HouseTypeClass) {
    unsafe { (*p).Class = t }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_house_set_human(p: *mut HouseClass, v: i32) {
    unsafe { (*p).IsHuman = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_house_set_remap(p: *mut HouseClass, v: usize) {
    unsafe { (*p).RemapTableValue = v as *const c_void }
}
// -- AnimType fixture ----------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_anim_type_slot(t: i32) -> *mut AnimTypeClass {
    anim_type_slot(t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_anim_type_set_field(
    slot: *mut AnimTypeClass,
    field: i32,
    value: i64,
) {
    anim_type_set_field(slot, field, value)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_anim_type_get_field(
    slot: *const AnimTypeClass,
    field: i32,
) -> i64 {
    anim_type_get_field(slot, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_anim_type_set_image(slot: *mut AnimTypeClass, image: usize) {
    anim_type_set_image(slot, image)
}
// -- Map / Logic / Cell ---------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_cell(cell: i32) -> *mut CellClass {
    map_cell(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_set_building(cell: i32, v: i32) {
    unsafe { (*map_cell(cell as i16)).BuildingHere = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_set_terrain(cell: i32, v: usize) {
    unsafe { (*map_cell(cell as i16)).TerrainVal = v as *const c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_set_unit(cell: i32, v: *mut UnitClass) {
    unsafe { (*map_cell(cell as i16)).UnitFixture = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_set_tiberium(cell: i32, v: i32) {
    unsafe { (*map_cell(cell as i16)).TiberiumLevel = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_tiberium(cell: i32) -> i32 {
    unsafe { (*map_cell(cell as i16)).TiberiumLevel }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_reduce_calls(cell: i32) -> i32 {
    unsafe { (*map_cell(cell as i16)).ReduceTiberiumCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_logic_submit(obj: *mut ObjectClass) {
    logic_submit(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_logic_clear() {
    logic_clear()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_logic_count() -> i32 {
    unsafe { (*Logic_71_get()).CountVal }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_logic_ptr(i: i32) -> *mut ObjectClass {
    unsafe { (*Logic_71_get()).Items[i as usize] }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_shadow(v: usize) {
    unsafe { (*Map_70_get_mut()).UnitShadow = v as *const c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_white(v: usize) {
    unsafe { (*Map_70_get_mut()).WhiteTranslucentTable = v as *const c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_translucent(v: usize) {
    unsafe { (*Map_70_get_mut()).TranslucentTable = v as *const c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_remap(house: i32, idx: i32, v: usize) {
    unsafe { (*Map_70_get_mut()).RemapTables[house as usize][idx as usize] = v as *const c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_closest(v: u32) {
    unsafe { (*Map_70_get_mut()).ClosestResult = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_in_radar(v: i32) {
    unsafe { (*Map_70_get_mut()).InRadarVal = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_set_coord_to_pixel(result: i32, x: i32, y: i32) {
    unsafe {
        let m = Map_70_get_mut();
        m.CoordToPixelResult = result != 0;
        m.PixelX = x;
        m.PixelY = y;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_refresh_calls() -> i32 {
    unsafe { (*Map_70_get()).RefreshCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_refresh_cell() -> i32 {
    unsafe { (*Map_70_get()).LastRefreshCell as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_remove_calls() -> i32 {
    unsafe { (*Map_70_get()).RemoveCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_submit_calls() -> i32 {
    unsafe { (*Map_70_get()).SubmitCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_sight_calls() -> i32 {
    unsafe { (*Map_70_get()).SightCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_closest_calls() -> i32 {
    unsafe { (*Map_70_get()).ClosestCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_overlap_up_calls() -> i32 {
    unsafe { (*Map_70_get()).OverlapUpCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_overlap_down_calls() -> i32 {
    unsafe { (*Map_70_get()).OverlapDownCalls }
}
// -- Globals / recorders ---------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_frame_set(v: i32) {
    set_frame(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_frame_get() -> i32 {
    frame_get()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_game_active_set(v: i32) {
    set_game_active(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_scenario_init_set(v: i32) {
    set_scenario_init(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_game_to_play_set(v: i32) {
    set_game_to_play(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_game_speed_set(v: i32) {
    set_game_speed(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_player_ptr_set(h: *mut HouseClass) {
    set_player_ptr(h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_random_pick_calls() -> i32 {
    random_pick_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_pool_allocate_calls() -> i32 {
    unsafe { (*Anims_92_get()).AllocateCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_pool_free_calls() -> i32 {
    unsafe { (*Anims_92_get()).FreeCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_pool_free_all_calls() -> i32 {
    unsafe { (*Anims_92_get()).FreeAllCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_anims_count() -> i32 {
    anims_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_pool_ptr(i: i32) -> *mut AnimClass {
    pool_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_pool_id(p: *const AnimClass) -> i32 {
    pool_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_calls() -> i32 {
    unsafe { *DrawShapeCalls_74_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_x() -> i32 {
    unsafe { *DrawShapeLastX_75_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_y() -> i32 {
    unsafe { *DrawShapeLastY_76_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_num() -> i32 {
    unsafe { *DrawShapeLastNum_77_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_window() -> i32 {
    unsafe { *DrawShapeLastWindow_78_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_flags() -> i32 {
    unsafe { *DrawShapeLastFlags_79_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_shape() -> usize {
    unsafe { *DrawShapeLastShape_80_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_fading() -> usize {
    unsafe { *DrawShapeLastFading_81_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_ghost() -> usize {
    unsafe { *DrawShapeLastGhost_82_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_draw_shape_obj() -> *const ObjectClass {
    unsafe { *DrawShapeLastObj_83_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_explosion_calls() -> i32 {
    unsafe { *ExplosionCalls_84_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_explosion_coord() -> u32 {
    unsafe { *ExplosionLastCoord_85_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_explosion_strength() -> i32 {
    unsafe { *ExplosionLastStrength_86_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_explosion_warhead() -> i32 {
    unsafe { *ExplosionLastWarhead_87_get() as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_explosion_source() -> *mut TechnoClass {
    unsafe { *ExplosionLastSource_88_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_set_explosion_victim(v: *mut c_void) {
    set_explosion_victim(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sound_calls() -> i32 {
    unsafe { *SoundEffectCalls_145_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sound_last() -> i32 {
    unsafe { *SoundLastSound_146_get() as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_sound_coord() -> u32 {
    unsafe { *SoundLastCoord_147_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_shake_calls() -> i32 {
    unsafe { *ShakeScreenCalls_158_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_shake_last() -> i32 {
    unsafe { *ShakeScreenLast_159_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_fade_calls() -> i32 {
    unsafe { *FadeCalls_89_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_fade_last_palette() -> usize {
    unsafe { *FadeLastPalette_90_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_fade_last_ticks() -> i32 {
    unsafe { *FadeLastTicks_91_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_white_palette() -> usize {
    unsafe { *WhitePalette_72_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_game_palette() -> usize {
    unsafe { *GamePalette_73_get() as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_buildframe_set_count(v: i32) {
    unsafe { *BuildFrameCountFixture_149_get_mut() = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_buildframe_set_height(v: i32) {
    unsafe { *BuildFrameHeightFixture_151_get_mut() = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_buildframe_count_calls() -> i32 {
    unsafe { *BuildFrameCountCalls_148_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_buildframe_height_calls() -> i32 {
    unsafe { *BuildFrameHeightCalls_150_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_filetime_set(low: u64, high: u64) {
    unsafe {
        *FileTimeLowFixture_153_get_mut() = low;
        *FileTimeHighFixture_154_get_mut() = high;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_filetime_calls() -> i32 {
    unsafe { *FileTimeCalls_152_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_smudge_live_count() -> i32 {
    unsafe { SmudgeClass::LiveCount() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_smudge_ctor_calls() -> i32 {
    unsafe { *CtorCalls_95_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_smudge_last_type() -> i32 {
    unsafe { *LastType_96_get() as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_smudge_last_coord() -> u32 {
    unsafe { *LastCoord_97_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_smudge_reset() {
    unsafe { SmudgeClass::Reset() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_reset_counters() {
    reset_counters()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_map_reset() {
    unsafe {
        *Map_70_get_mut() = MapClass::default();
        (*Map_70_get_mut()).InRadarVal = true;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cells_reset() {
    unsafe {
        for c in StubMapCells_69_get_mut().iter_mut() {
            *c = CellClass::default();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_coord_cell(coord: u32) -> i32 {
    unsafe { Coord_Cell_41(coord) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_xy_cell(x: i32, y: i32) -> i32 {
    unsafe { XY_Cell_26(x, y) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_td_cell_coord(cell: i32) -> u32 {
    unsafe { Cell_Coord_27(cell as i16) }
}
