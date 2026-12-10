//! `SidebarGlyphxClass` from `REDALERT/SIDEBARGlyphx.CPP` / `SIDEBARGlyphx.H`.
//!
//! The GlyphX (multiplayer) sidebar stub: per-player production strips
//! without the display hierarchy. Measured with
//! `tools/measure_units.py --defines shipped`: 308 own live lines reaching
//! EventClass, FactoryClass, HouseClass, SidebarGlyphxClass, StripClass,
//! TechnoClass and TechnoTypeClass.
//!
//! The closure those lines reach (factories, house, techno types, events,
//! speech, the Straw/Pipe save buffer) is carried by
//! `cpp/extracted/sidebarglyphx/sidebarglyphxstub.h`/.cpp, translated with
//! the unit, so both halves of the differential harness run the same
//! closure. Pinned shipped values: RTTIType (`DEFINES.H:422-455`),
//! SpecialWeaponType (`DEFINES.H:806-818`), HOUSE_NONE -1, the VoxType
//! sequence (`DEFINES.H:3349-3405`), KN_BUTTON 0x8000 (`KEY.H:63`).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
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
    include!("generated.rs");
}

pub use generated::*;

/// Initialise one strip exactly as the shipped `StripClass` constructor
/// (`SIDEBARGlyphx.CPP:296-312`) does. cpp2rust's `Default` zeroes the
/// buildables, but the shipped constructor writes `Factory = -1`.
pub fn init_strip_shipped(strip: &mut SidebarGlyphxClass_StripClass) {
    strip.ParentSidebar = std::ptr::null_mut();
    strip.IsBuilding = 0;
    strip.BuildableCount = 0;
    for b in strip.Buildables.iter_mut() {
        b.BuildableID = 0;
        b.BuildableType = RTTIType_RTTI_NONE;
        b.Factory = -1;
        b.BuildableViaCapture = false;
    }
}

/// A `SidebarGlyphxClass` in the shipped freshly-constructed state.
pub fn new_sidebar() -> Box<SidebarGlyphxClass> {
    let mut sb = Box::new(SidebarGlyphxClass::default());
    for col in sb.Column.iter_mut() {
        init_strip_shipped(col);
    }
    sb.SidebarPlayerPtr = std::ptr::null_mut();
    sb
}

/// Semantic tag for a `SidebarPlayerPtr` value, comparable across the C++
/// and Rust halves: null -1, HOUSE_NONE-encoded -2, small encoded house
/// values as themselves, live pointers as their `Class->House`.
pub fn player_tag(p: *mut HouseClass) -> i64 {
    if p.is_null() {
        return -1;
    }
    let v = p as usize;
    if v == usize::MAX {
        return -2;
    }
    if v < 16 {
        return v as i64;
    }
    unsafe {
        let cls = (*p).Class;
        if cls.is_null() {
            return -3;
        }
        (*cls).House as i64
    }
}

/// Snapshot layout: `[player_tag, (is_building, count, 75*(id,type,factory,
/// via_capture)) x2]` = 605 values. Strip `ID` is excluded: the shipped
/// constructors never set it.
pub fn snapshot(sb: &SidebarGlyphxClass) -> Vec<i64> {
    let mut out = vec![player_tag(sb.SidebarPlayerPtr)];
    for col in sb.Column.iter() {
        out.push(col.IsBuilding as i64);
        out.push(col.BuildableCount as i64);
        for b in col.Buildables.iter() {
            out.push(b.BuildableID as i64);
            out.push(b.BuildableType as i64);
            out.push(b.Factory as i64);
            out.push(b.BuildableViaCapture as i64);
        }
    }
    out
}

/// Recorder snapshot: speak/event/manual-place counts, Straw/Pipe counts,
/// factory abandon counts, and the two scenario globals.
pub fn stub_snapshot() -> Vec<i64> {
    unsafe {
        let mut v = vec![
            Stub_Speak_Count_41() as i64,
            Stub_Speak_Last_42() as i64,
            Stub_Event_Count_43() as i64,
            Stub_Event_Last_Type_44() as i64,
            Stub_Event_Last_ID_45() as i64,
            Stub_Event_Last_Param_46() as i64,
            Stub_Manual_Place_Count_47() as i64,
            Stub_Pipe_Put_Count_48() as i64,
            Stub_Pipe_Last_Len_49() as i64,
            Stub_Straw_Get_Count_50() as i64,
            Stub_Straw_Last_Len_51() as i64,
        ];
        let pool = FactoryPool_16_get_mut();
        for i in 0..4 {
            v.push(pool[i].AbandonCount as i64);
        }
        v.push(StubFactory_11_get_mut().AbandonCount as i64);
        v.push(*Debug_Map_0_get_mut() as i64);
        v.push(*ScenarioInit_1_get_mut() as i64);
        v.push((!StubContext_17_get().is_null()) as i64);
        v
    }
}

/// Reset every recorder and the two scenario globals.
pub fn reset_recorders() {
    unsafe {
        Stub_Reset_Recorders_40();
        *Debug_Map_0_get_mut() = false;
        *ScenarioInit_1_get_mut() = false;
    }
}

/// Set `Debug_Map` (editor mode gate in Add/AI/Recalc).
pub fn set_debug_map(v: bool) {
    unsafe { *Debug_Map_0_get_mut() = v }
}

/// Set `ScenarioInit` (speech gate in StripClass::Add).
pub fn set_scenario_init(v: bool) {
    unsafe { *ScenarioInit_1_get_mut() = v }
}

/// Configure the `Fetch_Techno_Type` recorder slot.
pub fn set_tech(present: bool, can_build: bool, remap: i32, cost: i32, cameo: usize) {
    unsafe {
        Stub_Set_Tech_Present_31(present as i32);
        Stub_Set_Tech_Can_Build_32(can_build as i32);
        Stub_Set_Tech_Remap_33(remap);
        Stub_Set_Tech_Cost_34(cost);
        Stub_Set_Tech_Cameo_35(cameo as *const std::ffi::c_void);
    }
}

/// Configure the `HouseClass::Fetch_Factory` recorder slot presence.
pub fn set_factory_present(v: bool) {
    unsafe { Stub_Set_Factory_Present_36(v as i32) }
}

/// Configure `HouseClass::Is_Hack_Prevented`.
pub fn set_hack_prevented(v: bool) {
    unsafe { Stub_Set_Hack_Prevented_37(v as i32) }
}

/// Configure the pending-object builder presence (`TechnoClass::Who_Can_Build_Me`).
pub fn set_builder_present(v: bool) {
    unsafe { Stub_Set_Builder_Present_38(v as i32) }
}

/// Set the `Get_Current_Context_Sidebar` recorder pointer.
pub fn set_context_sidebar(sb: *mut SidebarGlyphxClass) {
    unsafe { Stub_Set_Context_Sidebar_39(sb) }
}

/// Write the `Fetch_Factory` recorder factory's fields.
pub fn set_stub_factory(
    changed: bool,
    blocked: bool,
    completed: bool,
    building: bool,
    object_rtti: i32,
    special: bool,
    stage: i32,
) {
    unsafe {
        let f = StubFactory_11_get_mut();
        f.Changed = changed;
        f.Blocked = blocked;
        f.Completed = completed;
        f.Building = building;
        f.ObjectRTTI = object_rtti;
        f.SpecialItem = special;
        f.Stage = stage;
    }
}

/// Write one `Factories.Raw_Ptr(id)` pool slot's fields.
pub fn set_factory_pool(
    id: usize,
    changed: bool,
    blocked: bool,
    completed: bool,
    building: bool,
    object_rtti: i32,
    stage: i32,
) {
    unsafe {
        let f = &mut FactoryPool_16_get_mut()[id];
        f.Changed = changed;
        f.Blocked = blocked;
        f.Completed = completed;
        f.Building = building;
        f.ObjectRTTI = object_rtti;
        f.Stage = stage;
    }
}

/// A fresh recorder house (zeroed; `Class` null until set).
pub fn new_house() -> Box<HouseClass> {
    Box::new(HouseClass::default())
}

/// Point `house.Class` at a fresh `HouseTypeStub{ House = value }`.
pub fn set_house_class_house(house: *mut HouseClass, value: i32) {
    unsafe {
        let t = Box::new(HouseTypeStub {
            House: value as HousesType,
        });
        (*house).Class = Box::leak(t);
    }
}

/// Set one `SuperWeapon[idx]` recorder slot.
pub fn set_house_super(house: *mut HouseClass, idx: usize, present: bool, ready: bool, stage: i32) {
    unsafe {
        let s = &mut (*house).SuperWeapon[idx];
        s.Present = present;
        s.Ready = ready;
        s.Stage = stage;
    }
}

/// Set ActLike/BScan/CostBias recorder fields.
pub fn set_house_fields(house: *mut HouseClass, act_like: i32, bscan: bool, cost_bias: i32) {
    unsafe {
        (*house).ActLike = act_like;
        (*house).BScan = bscan;
        (*house).CostBias = cost_bias;
    }
}

// ---------------- C ABI ----------------

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_new() -> *mut SidebarGlyphxClass {
    Box::into_raw(new_sidebar())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_free(sb: *mut SidebarGlyphxClass) {
    if !sb.is_null() {
        drop(Box::from_raw(sb));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_init_clear(
    sb: *mut SidebarGlyphxClass,
    house: *mut HouseClass,
) {
    SidebarGlyphxClass::Init_Clear(sb, house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_init_io(sb: *mut SidebarGlyphxClass) {
    SidebarGlyphxClass::Init_IO(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_add(
    sb: *mut SidebarGlyphxClass,
    type_: u32,
    id: i32,
    via: i32,
) -> i32 {
    SidebarGlyphxClass::Add(sb, type_, id, via != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_ai(
    sb: *mut SidebarGlyphxClass,
    input: *mut i32,
    x: i32,
    y: i32,
) {
    SidebarGlyphxClass::AI(sb, input as *mut KeyNumType, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_recalc(sb: *mut SidebarGlyphxClass) {
    SidebarGlyphxClass::Recalc(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_factory_link(
    sb: *mut SidebarGlyphxClass,
    factory: i32,
    type_: u32,
    id: i32,
) -> i32 {
    SidebarGlyphxClass::Factory_Link(sb, factory, type_, id) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_abandon_production(
    sb: *mut SidebarGlyphxClass,
    type_: u32,
    factory: i32,
) -> i32 {
    SidebarGlyphxClass::Abandon_Production(sb, type_, factory) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_code_pointers(sb: *mut SidebarGlyphxClass) {
    SidebarGlyphxClass::Code_Pointers(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_decode_pointers(sb: *mut SidebarGlyphxClass) {
    SidebarGlyphxClass::Decode_Pointers(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_save(
    sb: *mut SidebarGlyphxClass,
    pipe: *mut Pipe,
) -> i32 {
    SidebarGlyphxClass::Save(sb, pipe) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_load(
    sb: *mut SidebarGlyphxClass,
    straw: *mut Straw,
) -> i32 {
    SidebarGlyphxClass::Load(sb, straw) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_player_tag(sb: *const SidebarGlyphxClass) -> i64 {
    player_tag((*sb).SidebarPlayerPtr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_snapshot(
    sb: *const SidebarGlyphxClass,
    out: *mut i64,
    len: i32,
) -> i32 {
    let snap = snapshot(&*sb);
    let n = std::cmp::min(snap.len() as i32, len);
    for i in 0..n as usize {
        *out.add(i) = snap[i];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_new() -> *mut HouseClass {
    Box::into_raw(new_house())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_free(house: *mut HouseClass) {
    if !house.is_null() {
        drop(Box::from_raw(house));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_set_class_house(
    house: *mut HouseClass,
    value: i32,
) {
    set_house_class_house(house, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_set_super(
    house: *mut HouseClass,
    idx: i32,
    present: i32,
    ready: i32,
    stage: i32,
) {
    set_house_super(house, idx as usize, present != 0, ready != 0, stage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_set_fields(
    house: *mut HouseClass,
    act_like: i32,
    bscan: i32,
    cost_bias: i32,
) {
    set_house_fields(house, act_like, bscan != 0, cost_bias)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_as_pointer(value: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(value as HousesType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_house_class_house(house: *const HouseClass) -> i32 {
    let cls = (*house).Class;
    if cls.is_null() {
        return -99;
    }
    (*cls).House as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_straw_new() -> *mut Straw {
    Box::into_raw(Box::new(Straw {}))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_straw_free(s: *mut Straw) {
    if !s.is_null() {
        drop(Box::from_raw(s));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_pipe_new() -> *mut Pipe {
    Box::into_raw(Box::new(Pipe {}))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_pipe_free(p: *mut Pipe) {
    if !p.is_null() {
        drop(Box::from_raw(p));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_set_debug_map(v: i32) {
    set_debug_map(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_set_scenario_init(v: i32) {
    set_scenario_init(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_reset() {
    reset_recorders()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_set_tech(
    present: i32,
    can: i32,
    remap: i32,
    cost: i32,
    cameo: usize,
) {
    set_tech(present != 0, can != 0, remap, cost, cameo)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_set_factory_present(v: i32) {
    set_factory_present(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_set_hack(v: i32) {
    set_hack_prevented(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_set_builder(v: i32) {
    set_builder_present(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_set_context(sb: *mut SidebarGlyphxClass) {
    set_context_sidebar(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_factory_set(
    changed: i32,
    blocked: i32,
    completed: i32,
    building: i32,
    object_rtti: i32,
    special: i32,
    stage: i32,
) {
    set_stub_factory(
        changed != 0,
        blocked != 0,
        completed != 0,
        building != 0,
        object_rtti,
        special != 0,
        stage,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_factory_pool_set(
    id: i32,
    changed: i32,
    blocked: i32,
    completed: i32,
    building: i32,
    object_rtti: i32,
    stage: i32,
) {
    set_factory_pool(
        id as usize,
        changed != 0,
        blocked != 0,
        completed != 0,
        building != 0,
        object_rtti,
        stage,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let snap = stub_snapshot();
    let n = std::cmp::min(snap.len() as i32, len);
    for i in 0..n as usize {
        *out.add(i) = snap[i];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_init_clear(house: *mut HouseClass) {
    Sidebar_Glyphx_Init_Clear_52(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_init_io(house: *mut HouseClass) {
    Sidebar_Glyphx_Init_IO_53(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_add(
    house: *mut HouseClass,
    type_: u32,
    id: i32,
    via: i32,
) -> i32 {
    Sidebar_Glyphx_Add_55(type_, id, house, via != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_abandon(
    house: *mut HouseClass,
    type_: u32,
    factory: i32,
) -> i32 {
    Sidebar_Glyphx_Abandon_Production_54(type_, factory, house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_factory_link(
    house: *mut HouseClass,
    factory: i32,
    type_: u32,
    id: i32,
) -> i32 {
    Sidebar_Glyphx_Factory_Link_58(factory, type_, id, house) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_ai(house: *mut HouseClass, input: *mut i32) {
    Sidebar_Glyphx_AI_57(house, input as *mut KeyNumType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_recalc(house: *mut HouseClass) {
    Sidebar_Glyphx_Recalc_56(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_save(
    pipe: *mut Pipe,
    sb: *mut SidebarGlyphxClass,
) -> i32 {
    Sidebar_Glyphx_Save_59(pipe, sb) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_load(
    straw: *mut Straw,
    sb: *mut SidebarGlyphxClass,
) -> i32 {
    Sidebar_Glyphx_Load_60(straw, sb) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_code_pointers(sb: *mut SidebarGlyphxClass) {
    Sidebar_Glyphx_Code_Pointers_61(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebarglyphx_glyphx_decode_pointers(sb: *mut SidebarGlyphxClass) {
    Sidebar_Glyphx_Decode_Pointers_62(sb)
}
