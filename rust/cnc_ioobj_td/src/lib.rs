//! Pointer coding for save/load from `TIBERIANDAWN/IOOBJ.CPP`,
//! translated.
//!
//! The `Code_Pointers`/`Decode_Pointers` family across the TD object
//! hierarchy plus the per-class `Load`/`Save` (FileClass) functions
//! and `LayerClass::Load`/`Save`, over the `ioobjstub.h` closure: an
//! id registry (`As_Target` returns the stub `Id`;
//! `As_Techno`/`As_Object`/`As_TeamType`/`HouseClass::As_Pointer`
//! resolve through it) and a byte-cursor `FileClass`.
//! `tools/patch_ioobj_td_output.py` flattens the dropped base
//! classes back to the shipped stub layouts and casts the base
//! calls (including the 32-byte second-base adjustment for
//! `CargoClass`).
//!
//! Measured with `tools/measure_units.py --defines shipped`: 585
//! own live lines.
//!
//! Kinds for the C ABI: 0 object, 1 mission, 2 radio, 3 cargo,
//! 4 techno, 5 foot, 6 drive, 7 turret, 8 tarcom, 9 unit,
//! 10 infantry, 11 aircraft, 12 building, 13 bullet, 14 anim,
//! 15 overlay, 16 smudge, 17 template, 18 terrain, 19 factory,
//! 20 team, 21 teamtype, 22 trigger, 23 house, 24 score, 25 layer.
//! Type kinds for `new_type`: 0 technotype, 1 aircrafttype,
//! 2 animtype, 3 buildingtype, 4 bullettype, 5 infantrytype,
//! 6 overlaytype, 7 smudgetype, 8 templatetype, 9 terraintype,
//! 10 unittype.
//! Field ids for the uniform setters: 0 Id, 1 Next, 2 Trigger,
//! 3 Radio, 4 CargoHold, 5 House, 6 Team, 7 Member, 8 Class,
//! 9 Factory, 10 Payback, 11 Object, 12 VirtualAnim,
//! 13 TiberiumUnloadRefinery, 14 ClassCount, 15 HouseVal,
//! 16 IsActive, 17 ActLike, 18 RemapColor, 19 Credits.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::c_void;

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
pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

use generated as g;
pub use generated::*;

pub const KIND_OBJECT: u32 = 0;
pub const KIND_MISSION: u32 = 1;
pub const KIND_RADIO: u32 = 2;
pub const KIND_CARGO: u32 = 3;
pub const KIND_TECHNO: u32 = 4;
pub const KIND_FOOT: u32 = 5;
pub const KIND_DRIVE: u32 = 6;
pub const KIND_TURRET: u32 = 7;
pub const KIND_TARCOM: u32 = 8;
pub const KIND_UNIT: u32 = 9;
pub const KIND_INFANTRY: u32 = 10;
pub const KIND_AIRCRAFT: u32 = 11;
pub const KIND_BUILDING: u32 = 12;
pub const KIND_BULLET: u32 = 13;
pub const KIND_ANIM: u32 = 14;
pub const KIND_OVERLAY: u32 = 15;
pub const KIND_SMUDGE: u32 = 16;
pub const KIND_TEMPLATE: u32 = 17;
pub const KIND_TERRAIN: u32 = 18;
pub const KIND_FACTORY: u32 = 19;
pub const KIND_TEAM: u32 = 20;
pub const KIND_TEAMTYPE: u32 = 21;
pub const KIND_TRIGGER: u32 = 22;
pub const KIND_HOUSE: u32 = 23;
pub const KIND_SCORE: u32 = 24;
pub const KIND_LAYER: u32 = 25;

fn alloc<T: Default>() -> *mut T {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<T>() }))
}

/// Encode a stub pointer field as its TARGET id: null is TARGET_NONE,
/// a small value is an already-coded target, anything else reads the
/// `Id` at offset 0 (every registered kind starts with it).
fn target_of(ptr: *const c_void) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let v = ptr as usize;
    if v < 0x10000 {
        return v as i64;
    }
    unsafe { (*(ptr as *const i32)) as i64 }
}

fn house_tag(ptr: *const g::HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    let v = ptr as usize;
    if v < 0x10000 {
        return v as i64;
    }
    unsafe { g::CNC_IOObj_HouseIndex_58(ptr as *mut g::HouseClass) as i64 }
}

fn factory_tag(ptr: *const g::FactoryClass) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let v = ptr as usize;
    if v < 0x10000 {
        return v as i64;
    }
    unsafe {
        g::FactoryListClass::ID(g::Factories_0_get_mut(), ptr as *mut g::FactoryClass) as i64 + 1
    }
}

fn write_snapshot(cells: &[i64], out: *mut i64, len: i32) -> i32 {
    let needed = cells.len() as i32;
    if !out.is_null() && len > 0 {
        let n = std::cmp::min(cells.len(), len as usize);
        unsafe { std::ptr::copy_nonoverlapping(cells.as_ptr(), out, n) };
    }
    needed
}

// ---------------------------------------------------------------- create

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_new(kind: u32, id: i32) -> *mut c_void {
    macro_rules! mk {
        ($t:ty, $reg:expr) => {{
            let p = alloc::<$t>();
            (*p).Id = id;
            $reg(p);
            p as *mut c_void
        }};
    }
    match kind {
        KIND_OBJECT => mk!(g::ObjectClass, |p: *mut g::ObjectClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p)
        }),
        KIND_MISSION => mk!(g::MissionClass, |p: *mut g::MissionClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_RADIO => mk!(g::RadioClass, |p: *mut g::RadioClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass);
            g::CNC_IOObj_RegisterTechno_46(p as *mut g::TechnoClass)
        }),
        KIND_CARGO => alloc::<g::CargoClass>() as *mut c_void,
        KIND_TECHNO => mk!(g::TechnoClass, |p: *mut g::TechnoClass| unsafe {
            g::CNC_IOObj_RegisterTechno_46(p)
        }),
        KIND_FOOT => mk!(g::FootClass, |p: *mut g::FootClass| unsafe {
            g::CNC_IOObj_RegisterFoot_47(p)
        }),
        KIND_DRIVE => mk!(g::DriveClass, |p: *mut g::DriveClass| unsafe {
            g::CNC_IOObj_RegisterFoot_47(p as *mut g::FootClass)
        }),
        KIND_TURRET => mk!(g::TurretClass, |p: *mut g::TurretClass| unsafe {
            g::CNC_IOObj_RegisterFoot_47(p as *mut g::FootClass)
        }),
        KIND_TARCOM => mk!(g::TarComClass, |p: *mut g::TarComClass| unsafe {
            g::CNC_IOObj_RegisterFoot_47(p as *mut g::FootClass)
        }),
        KIND_UNIT => mk!(g::UnitClass, |p: *mut g::UnitClass| unsafe {
            g::CNC_IOObj_RegisterUnit_49(p as *mut g::FootClass)
        }),
        KIND_INFANTRY => mk!(g::InfantryClass, |p: *mut g::InfantryClass| unsafe {
            g::CNC_IOObj_RegisterInfantry_48(p as *mut g::FootClass)
        }),
        KIND_AIRCRAFT => mk!(g::AircraftClass, |p: *mut g::AircraftClass| unsafe {
            g::CNC_IOObj_RegisterAircraft_50(p as *mut g::FootClass)
        }),
        KIND_BUILDING => mk!(g::BuildingClass, |p: *mut g::BuildingClass| unsafe {
            g::CNC_IOObj_RegisterBuilding_51(p)
        }),
        KIND_BULLET => mk!(g::BulletClass, |p: *mut g::BulletClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_ANIM => mk!(g::AnimClass, |p: *mut g::AnimClass| unsafe {
            g::CNC_IOObj_RegisterAnim_52(p)
        }),
        KIND_OVERLAY => mk!(g::OverlayClass, |p: *mut g::OverlayClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_SMUDGE => mk!(g::SmudgeClass, |p: *mut g::SmudgeClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_TEMPLATE => mk!(g::TemplateClass, |p: *mut g::TemplateClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_TERRAIN => mk!(g::TerrainClass, |p: *mut g::TerrainClass| unsafe {
            g::CNC_IOObj_RegisterObject_45(p as *mut g::ObjectClass)
        }),
        KIND_FACTORY => alloc::<g::FactoryClass>() as *mut c_void,
        KIND_TEAM => mk!(g::TeamClass, |p: *mut g::TeamClass| unsafe {
            g::CNC_IOObj_RegisterTeam_53(p)
        }),
        KIND_TEAMTYPE => mk!(g::TeamTypeClass, |p: *mut g::TeamTypeClass| unsafe {
            g::CNC_IOObj_RegisterTeamType_54(p)
        }),
        KIND_TRIGGER => mk!(g::TriggerClass, |p: *mut g::TriggerClass| unsafe {
            g::CNC_IOObj_RegisterTrigger_55(p)
        }),
        KIND_HOUSE => alloc::<g::HouseClass>() as *mut c_void,
        KIND_SCORE => alloc::<g::ScoreClass>() as *mut c_void,
        KIND_LAYER => alloc::<g::LayerClass>() as *mut c_void,
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_new_type(typekind: u32, id: i32) -> *mut c_void {
    macro_rules! mkty {
        ($t:ty) => {{
            let p = alloc::<$t>();
            (*p).Id = id;
            (*p).Type = id;
            p as *mut c_void
        }};
    }
    match typekind {
        0 => {
            let p = alloc::<g::TechnoTypeClass>();
            (*p).Id = id;
            (*p).Type = id;
            g::CNC_IOObj_RegisterTechnoType_56(p);
            p as *mut c_void
        }
        1 => mkty!(g::AircraftTypeClass),
        2 => mkty!(g::AnimTypeClass),
        3 => mkty!(g::BuildingTypeClass),
        4 => mkty!(g::BulletTypeClass),
        5 => mkty!(g::InfantryTypeClass),
        6 => mkty!(g::OverlayTypeClass),
        7 => mkty!(g::SmudgeTypeClass),
        8 => mkty!(g::TemplateTypeClass),
        9 => mkty!(g::TerrainTypeClass),
        10 => mkty!(g::UnitTypeClass),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_destroy_type(typekind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    macro_rules! drop_typed {
        ($t:ty) => {
            drop(Box::from_raw(ptr as *mut $t))
        };
    }
    match typekind {
        0 => drop_typed!(g::TechnoTypeClass),
        1 => drop_typed!(g::AircraftTypeClass),
        2 => drop_typed!(g::AnimTypeClass),
        3 => drop_typed!(g::BuildingTypeClass),
        4 => drop_typed!(g::BulletTypeClass),
        5 => drop_typed!(g::InfantryTypeClass),
        6 => drop_typed!(g::OverlayTypeClass),
        7 => drop_typed!(g::SmudgeTypeClass),
        8 => drop_typed!(g::TemplateTypeClass),
        9 => drop_typed!(g::TerrainTypeClass),
        10 => drop_typed!(g::UnitTypeClass),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_new_housetype(house: i32) -> *mut c_void {
    let p = alloc::<g::HouseTypeClass>();
    (*p).House = house;
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_destroy_housetype(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut g::HouseTypeClass));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_new_house_registered(index: i32) -> *mut c_void {
    let p = alloc::<g::HouseClass>();
    g::CNC_IOObj_RegisterHouse_57(index, p);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_destroy(kind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    macro_rules! drop_typed {
        ($t:ty) => {
            drop(Box::from_raw(ptr as *mut $t))
        };
    }
    match kind {
        KIND_OBJECT => drop_typed!(g::ObjectClass),
        KIND_MISSION => drop_typed!(g::MissionClass),
        KIND_RADIO => drop_typed!(g::RadioClass),
        KIND_CARGO => drop_typed!(g::CargoClass),
        KIND_TECHNO => drop_typed!(g::TechnoClass),
        KIND_FOOT => drop_typed!(g::FootClass),
        KIND_DRIVE => drop_typed!(g::DriveClass),
        KIND_TURRET => drop_typed!(g::TurretClass),
        KIND_TARCOM => drop_typed!(g::TarComClass),
        KIND_UNIT => drop_typed!(g::UnitClass),
        KIND_INFANTRY => drop_typed!(g::InfantryClass),
        KIND_AIRCRAFT => drop_typed!(g::AircraftClass),
        KIND_BUILDING => drop_typed!(g::BuildingClass),
        KIND_BULLET => drop_typed!(g::BulletClass),
        KIND_ANIM => drop_typed!(g::AnimClass),
        KIND_OVERLAY => drop_typed!(g::OverlayClass),
        KIND_SMUDGE => drop_typed!(g::SmudgeClass),
        KIND_TEMPLATE => drop_typed!(g::TemplateClass),
        KIND_TERRAIN => drop_typed!(g::TerrainClass),
        KIND_FACTORY => drop_typed!(g::FactoryClass),
        KIND_TEAM => drop_typed!(g::TeamClass),
        KIND_TEAMTYPE => drop_typed!(g::TeamTypeClass),
        KIND_TRIGGER => drop_typed!(g::TriggerClass),
        KIND_HOUSE => drop_typed!(g::HouseClass),
        KIND_SCORE => drop_typed!(g::ScoreClass),
        KIND_LAYER => drop_typed!(g::LayerClass),
        _ => {}
    }
}

// ---------------------------------------------------------------- setters

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_set_ptr(
    kind: u32,
    ptr: *mut c_void,
    field: i32,
    target: *mut c_void,
) {
    if ptr.is_null() {
        return;
    }
    macro_rules! setf {
        ($t:ty, $f:ident) => {
            (*(ptr as *mut $t)).$f = target as _
        };
    }
    match (kind, field) {
        (_, 1) => setf!(g::ObjectClass, Next),
        (_, 2) => setf!(g::ObjectClass, Trigger),
        (_, 3) => setf!(g::RadioClass, Radio),
        (_, 4) => setf!(g::TechnoClass, CargoHold),
        (_, 5) => match kind {
            KIND_FACTORY => setf!(g::FactoryClass, House),
            KIND_TEAM => setf!(g::TeamClass, House),
            // Only the Techno chain carries House (offset 40 in the
            // flattened layout). Writing it for other kinds corrupts
            // e.g. Anim.VirtualAnim@40 or overflows smaller layouts
            // (Bullet/Overlay/...), matching the C++ harness, which
            // sets House only on Foot/Techno-chain objects.
            KIND_TECHNO | KIND_FOOT | KIND_DRIVE | KIND_TURRET | KIND_TARCOM | KIND_UNIT
            | KIND_INFANTRY | KIND_AIRCRAFT | KIND_BUILDING => {
                setf!(g::TechnoClass, House)
            }
            _ => {}
        },
        (_, 6) => match kind {
            KIND_TRIGGER => setf!(g::TriggerClass, Team),
            _ => setf!(g::FootClass, Team),
        },
        (_, 7) => match kind {
            KIND_TEAM => setf!(g::TeamClass, Member),
            _ => setf!(g::FootClass, Member),
        },
        (_, 8) => match kind {
            KIND_DRIVE | KIND_TURRET | KIND_TARCOM | KIND_UNIT => {
                setf!(g::DriveClass, Class)
            }
            KIND_INFANTRY => setf!(g::InfantryClass, Class),
            KIND_AIRCRAFT => setf!(g::AircraftClass, Class),
            KIND_BUILDING => setf!(g::BuildingClass, Class),
            KIND_BULLET => setf!(g::BulletClass, Class),
            KIND_ANIM => setf!(g::AnimClass, Class),
            KIND_OVERLAY => setf!(g::OverlayClass, Class),
            KIND_SMUDGE => setf!(g::SmudgeClass, Class),
            KIND_TEMPLATE => setf!(g::TemplateClass, Class),
            KIND_TERRAIN => setf!(g::TerrainClass, Class),
            KIND_TEAM => setf!(g::TeamClass, Class),
            KIND_HOUSE => setf!(g::HouseClass, Class),
            _ => {}
        },
        (_, 9) => setf!(g::BuildingClass, Factory),
        (_, 10) => setf!(g::BulletClass, Payback),
        (_, 11) => match kind {
            KIND_FACTORY => setf!(g::FactoryClass, Object),
            KIND_ANIM => setf!(g::AnimClass, Object),
            _ => {}
        },
        (_, 12) => setf!(g::AnimClass, VirtualAnim),
        (_, 13) => setf!(g::UnitClass, TiberiumUnloadRefinery),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_set_teamtype_class(
    ptr: *mut c_void,
    index: i32,
    class: *mut c_void,
) {
    if !ptr.is_null() && index >= 0 && index < 5 {
        (*(ptr as *mut g::TeamTypeClass)).Class[index as usize] = class as *mut g::TechnoTypeClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_set_int(kind: u32, ptr: *mut c_void, field: i32, value: i32) {
    if ptr.is_null() {
        return;
    }
    match field {
        0 => match kind {
            KIND_TEAM => (*(ptr as *mut g::TeamClass)).Id = value,
            KIND_TEAMTYPE => (*(ptr as *mut g::TeamTypeClass)).Id = value,
            KIND_TRIGGER => (*(ptr as *mut g::TriggerClass)).Id = value,
            _ => (*(ptr as *mut g::ObjectClass)).Id = value,
        },
        14 => (*(ptr as *mut g::TeamTypeClass)).ClassCount = value,
        15 => match kind {
            KIND_TRIGGER => (*(ptr as *mut g::TriggerClass)).House = value,
            _ => (*(ptr as *mut g::HouseTypeClass)).House = value,
        },
        16 => (*(ptr as *mut g::FootClass)).IsActive = value != 0,
        17 => (*(ptr as *mut g::HouseClass)).ActLike = value,
        18 => (*(ptr as *mut g::HouseClass)).RemapColor = value,
        19 => (*(ptr as *mut g::HouseClass)).Credits = value,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_factory_pool_set(id: i32, ptr: *mut c_void) {
    if id >= 0 && id < 64 {
        g::Factories_0_get_mut().Pool[id as usize] = ptr as *mut g::FactoryClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_layer_add(ptr: *mut c_void, obj: *mut c_void) {
    if !ptr.is_null() {
        g::LayerClass::Add(ptr as *mut g::LayerClass, obj as *mut g::ObjectClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_reset_registry() {
    g::CNC_IOObj_ResetRegistry_59();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_checkptr_count() -> i32 {
    g::CNC_IOObj_CheckPtrCount_19()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_trigger_count(house: i32) -> i32 {
    g::CNC_IOObj_TriggerCount_60(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_trigger_at(house: i32, index: i32) -> *mut c_void {
    g::CNC_IOObj_TriggerAt_61(house, index) as *mut c_void
}

// ---------------------------------------------------------------- file

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_new(data: *const u8, len: i32) -> *mut c_void {
    let p = alloc::<g::FileClass>();
    g::FileClass::construct_1(p, data as *mut u8, len);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_new_cap(cap: i32) -> *mut c_void {
    let mut buf: Vec<u8> = Vec::with_capacity(cap.max(0) as usize);
    buf.resize(cap.max(0) as usize, 0);
    let data = buf.as_mut_ptr();
    std::mem::forget(buf);
    let p = alloc::<g::FileClass>();
    g::FileClass::construct_1(p, data, cap);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        let f = ptr as *mut g::FileClass;
        let cap = (*f).Cap.max(0) as usize;
        if !(*f).Data.is_null() && cap > 0 {
            let _ = Vec::from_raw_parts((*f).Data, cap, cap);
        }
        drop(Box::from_raw(f));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_pos(ptr: *mut c_void) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    (*(ptr as *mut g::FileClass)).Pos
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_len(ptr: *mut c_void) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    (*(ptr as *mut g::FileClass)).Len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_file_copy(ptr: *mut c_void, out: *mut u8, cap: i32) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let f = &*(ptr as *const g::FileClass);
    if !out.is_null() && cap > 0 && !f.Data.is_null() {
        let n = std::cmp::min(f.Len.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(f.Data, out, n);
    }
    f.Len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_load(kind: u32, ptr: *mut c_void, file: *mut c_void) -> i32 {
    if ptr.is_null() || file.is_null() {
        return 0;
    }
    let f = file as *mut g::FileClass;
    let r = match kind {
        KIND_TEAMTYPE => g::TeamTypeClass::Load(ptr as *mut g::TeamTypeClass, f),
        KIND_TEAM => g::TeamClass::Load(ptr as *mut g::TeamClass, f),
        KIND_TRIGGER => g::TriggerClass::Load(ptr as *mut g::TriggerClass, f),
        KIND_AIRCRAFT => g::AircraftClass::Load(ptr as *mut g::AircraftClass, f),
        KIND_ANIM => g::AnimClass::Load(ptr as *mut g::AnimClass, f),
        KIND_BUILDING => g::BuildingClass::Load(ptr as *mut g::BuildingClass, f),
        KIND_BULLET => g::BulletClass::Load(ptr as *mut g::BulletClass, f),
        KIND_INFANTRY => g::InfantryClass::Load(ptr as *mut g::InfantryClass, f),
        KIND_OVERLAY => g::OverlayClass::Load(ptr as *mut g::OverlayClass, f),
        KIND_SMUDGE => g::SmudgeClass::Load(ptr as *mut g::SmudgeClass, f),
        KIND_TEMPLATE => g::TemplateClass::Load(ptr as *mut g::TemplateClass, f),
        KIND_TERRAIN => g::TerrainClass::Load(ptr as *mut g::TerrainClass, f),
        KIND_UNIT => g::UnitClass::Load(ptr as *mut g::UnitClass, f),
        KIND_FACTORY => g::FactoryClass::Load(ptr as *mut g::FactoryClass, f),
        KIND_LAYER => g::LayerClass::Load(ptr as *mut g::LayerClass, f),
        KIND_HOUSE => g::HouseClass::Load(ptr as *mut g::HouseClass, f),
        KIND_SCORE => g::ScoreClass::Load(ptr as *mut g::ScoreClass, f),
        _ => return 0,
    };
    r as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_save(kind: u32, ptr: *mut c_void, file: *mut c_void) -> i32 {
    if ptr.is_null() || file.is_null() {
        return 0;
    }
    let f = file as *mut g::FileClass;
    let r = match kind {
        KIND_TEAMTYPE => g::TeamTypeClass::Save(ptr as *mut g::TeamTypeClass, f),
        KIND_TEAM => g::TeamClass::Save(ptr as *mut g::TeamClass, f),
        KIND_TRIGGER => g::TriggerClass::Save(ptr as *mut g::TriggerClass, f),
        KIND_AIRCRAFT => g::AircraftClass::Save(ptr as *mut g::AircraftClass, f),
        KIND_ANIM => g::AnimClass::Save(ptr as *mut g::AnimClass, f),
        KIND_BUILDING => g::BuildingClass::Save(ptr as *mut g::BuildingClass, f),
        KIND_BULLET => g::BulletClass::Save(ptr as *mut g::BulletClass, f),
        KIND_INFANTRY => g::InfantryClass::Save(ptr as *mut g::InfantryClass, f),
        KIND_OVERLAY => g::OverlayClass::Save(ptr as *mut g::OverlayClass, f),
        KIND_SMUDGE => g::SmudgeClass::Save(ptr as *mut g::SmudgeClass, f),
        KIND_TEMPLATE => g::TemplateClass::Save(ptr as *mut g::TemplateClass, f),
        KIND_TERRAIN => g::TerrainClass::Save(ptr as *mut g::TerrainClass, f),
        KIND_UNIT => g::UnitClass::Save(ptr as *mut g::UnitClass, f),
        KIND_FACTORY => g::FactoryClass::Save(ptr as *mut g::FactoryClass, f),
        KIND_LAYER => g::LayerClass::Save(ptr as *mut g::LayerClass, f),
        KIND_HOUSE => g::HouseClass::Save(ptr as *mut g::HouseClass, f),
        KIND_SCORE => g::ScoreClass::Save(ptr as *mut g::ScoreClass, f),
        _ => return 0,
    };
    r as i32
}

// ---------------------------------------------------------------- code/decode

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_code(kind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    match kind {
        KIND_OBJECT => g::ObjectClass::Code_Pointers(ptr as *mut g::ObjectClass),
        KIND_MISSION => g::MissionClass::Code_Pointers(ptr as *mut g::MissionClass),
        KIND_RADIO => g::RadioClass::Code_Pointers(ptr as *mut g::RadioClass),
        KIND_CARGO => g::CargoClass::Code_Pointers(ptr as *mut g::CargoClass),
        KIND_TECHNO => g::TechnoClass::Code_Pointers(ptr as *mut g::TechnoClass),
        KIND_FOOT => g::FootClass::Code_Pointers(ptr as *mut g::FootClass),
        KIND_DRIVE => g::DriveClass::Code_Pointers(ptr as *mut g::DriveClass),
        KIND_TURRET => g::TurretClass::Code_Pointers(ptr as *mut g::TurretClass),
        KIND_TARCOM => g::TarComClass::Code_Pointers(ptr as *mut g::TarComClass),
        KIND_UNIT => g::UnitClass::Code_Pointers(ptr as *mut g::UnitClass),
        KIND_INFANTRY => g::InfantryClass::Code_Pointers(ptr as *mut g::InfantryClass),
        KIND_AIRCRAFT => g::AircraftClass::Code_Pointers(ptr as *mut g::AircraftClass),
        KIND_BUILDING => g::BuildingClass::Code_Pointers(ptr as *mut g::BuildingClass),
        KIND_BULLET => g::BulletClass::Code_Pointers(ptr as *mut g::BulletClass),
        KIND_ANIM => g::AnimClass::Code_Pointers(ptr as *mut g::AnimClass),
        KIND_OVERLAY => g::OverlayClass::Code_Pointers(ptr as *mut g::OverlayClass),
        KIND_SMUDGE => g::SmudgeClass::Code_Pointers(ptr as *mut g::SmudgeClass),
        KIND_TEMPLATE => g::TemplateClass::Code_Pointers(ptr as *mut g::TemplateClass),
        KIND_TERRAIN => g::TerrainClass::Code_Pointers(ptr as *mut g::TerrainClass),
        KIND_FACTORY => g::FactoryClass::Code_Pointers(ptr as *mut g::FactoryClass),
        KIND_TEAM => g::TeamClass::Code_Pointers(ptr as *mut g::TeamClass),
        KIND_TEAMTYPE => g::TeamTypeClass::Code_Pointers(ptr as *mut g::TeamTypeClass),
        KIND_TRIGGER => g::TriggerClass::Code_Pointers(ptr as *mut g::TriggerClass),
        KIND_HOUSE => g::HouseClass::Code_Pointers(ptr as *mut g::HouseClass),
        KIND_SCORE => g::ScoreClass::Code_Pointers(ptr as *mut g::ScoreClass),
        KIND_LAYER => g::LayerClass::Code_Pointers(ptr as *mut g::LayerClass),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_decode(kind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    match kind {
        KIND_OBJECT => g::ObjectClass::Decode_Pointers(ptr as *mut g::ObjectClass),
        KIND_MISSION => g::MissionClass::Decode_Pointers(ptr as *mut g::MissionClass),
        KIND_RADIO => g::RadioClass::Decode_Pointers(ptr as *mut g::RadioClass),
        KIND_CARGO => g::CargoClass::Decode_Pointers(ptr as *mut g::CargoClass),
        KIND_TECHNO => g::TechnoClass::Decode_Pointers(ptr as *mut g::TechnoClass),
        KIND_FOOT => g::FootClass::Decode_Pointers(ptr as *mut g::FootClass),
        KIND_DRIVE => g::DriveClass::Decode_Pointers(ptr as *mut g::DriveClass),
        KIND_TURRET => g::TurretClass::Decode_Pointers(ptr as *mut g::TurretClass),
        KIND_TARCOM => g::TarComClass::Decode_Pointers(ptr as *mut g::TarComClass),
        KIND_UNIT => g::UnitClass::Decode_Pointers(ptr as *mut g::UnitClass),
        KIND_INFANTRY => g::InfantryClass::Decode_Pointers(ptr as *mut g::InfantryClass),
        KIND_AIRCRAFT => g::AircraftClass::Decode_Pointers(ptr as *mut g::AircraftClass),
        KIND_BUILDING => g::BuildingClass::Decode_Pointers(ptr as *mut g::BuildingClass),
        KIND_BULLET => g::BulletClass::Decode_Pointers(ptr as *mut g::BulletClass),
        KIND_ANIM => g::AnimClass::Decode_Pointers(ptr as *mut g::AnimClass),
        KIND_OVERLAY => g::OverlayClass::Decode_Pointers(ptr as *mut g::OverlayClass),
        KIND_SMUDGE => g::SmudgeClass::Decode_Pointers(ptr as *mut g::SmudgeClass),
        KIND_TEMPLATE => g::TemplateClass::Decode_Pointers(ptr as *mut g::TemplateClass),
        KIND_TERRAIN => g::TerrainClass::Decode_Pointers(ptr as *mut g::TerrainClass),
        KIND_FACTORY => g::FactoryClass::Decode_Pointers(ptr as *mut g::FactoryClass),
        KIND_TEAM => g::TeamClass::Decode_Pointers(ptr as *mut g::TeamClass),
        KIND_TEAMTYPE => g::TeamTypeClass::Decode_Pointers(ptr as *mut g::TeamTypeClass),
        KIND_TRIGGER => g::TriggerClass::Decode_Pointers(ptr as *mut g::TriggerClass),
        KIND_HOUSE => g::HouseClass::Decode_Pointers(ptr as *mut g::HouseClass),
        KIND_SCORE => g::ScoreClass::Decode_Pointers(ptr as *mut g::ScoreClass),
        KIND_LAYER => g::LayerClass::Decode_Pointers(ptr as *mut g::LayerClass),
        _ => {}
    }
}

// ---------------------------------------------------------------- snapshots

fn obj_cells(p: &g::ObjectClass) -> Vec<i64> {
    vec![
        p.Id as i64,
        target_of(p.Next as *const c_void),
        target_of(p.Trigger as *const c_void),
    ]
}

fn techno_cells(p: &g::TechnoClass) -> Vec<i64> {
    let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
    v.push(target_of(p.Radio as *const c_void));
    v.push(target_of(p.CargoHold as *const c_void));
    v.push(house_tag(p.House));
    v
}

fn foot_cells(p: &g::FootClass) -> Vec<i64> {
    let mut v = techno_cells(unsafe { &*((p as *const _) as *const g::TechnoClass) });
    v.push(target_of(p.Team as *const c_void));
    v.push(target_of(p.Member as *const c_void));
    v.push(p.IsActive as i64);
    v
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_td_snapshot(
    kind: u32,
    ptr: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let cells: Vec<i64> = match kind {
        KIND_OBJECT => obj_cells(&*(ptr as *const g::ObjectClass)),
        KIND_MISSION => obj_cells(&*(ptr as *const g::ObjectClass)),
        KIND_RADIO => {
            let p = &*(ptr as *const g::RadioClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Radio as *const c_void));
            v
        }
        KIND_CARGO => {
            let p = &*(ptr as *const g::CargoClass);
            vec![target_of(p.CargoHold as *const c_void)]
        }
        KIND_TECHNO => techno_cells(&*(ptr as *const g::TechnoClass)),
        KIND_FOOT => foot_cells(&*(ptr as *const g::FootClass)),
        KIND_DRIVE | KIND_TURRET | KIND_TARCOM => {
            let p = &*(ptr as *const g::DriveClass);
            let mut v = foot_cells(unsafe { &*((p as *const _) as *const g::FootClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_UNIT => {
            let p = &*(ptr as *const g::UnitClass);
            let mut v = foot_cells(unsafe { &*((p as *const _) as *const g::FootClass) });
            v.push(target_of(p.Class as *const c_void));
            v.push(target_of(p.TiberiumUnloadRefinery as *const c_void));
            v
        }
        KIND_INFANTRY => {
            let p = &*(ptr as *const g::InfantryClass);
            let mut v = foot_cells(unsafe { &*((p as *const _) as *const g::FootClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_AIRCRAFT => {
            let p = &*(ptr as *const g::AircraftClass);
            let mut v = foot_cells(unsafe { &*((p as *const _) as *const g::FootClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_BUILDING => {
            let p = &*(ptr as *const g::BuildingClass);
            let mut v = techno_cells(unsafe { &*((p as *const _) as *const g::TechnoClass) });
            v.push(target_of(p.Class as *const c_void));
            v.push(factory_tag(p.Factory));
            v
        }
        KIND_BULLET => {
            let p = &*(ptr as *const g::BulletClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v.push(target_of(p.Payback as *const c_void));
            v
        }
        KIND_ANIM => {
            let p = &*(ptr as *const g::AnimClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v.push(target_of(p.Object as *const c_void));
            v.push(target_of(p.VirtualAnim as *const c_void));
            v
        }
        KIND_OVERLAY => {
            let p = &*(ptr as *const g::OverlayClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_SMUDGE => {
            let p = &*(ptr as *const g::SmudgeClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_TEMPLATE => {
            let p = &*(ptr as *const g::TemplateClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_TERRAIN => {
            let p = &*(ptr as *const g::TerrainClass);
            let mut v = obj_cells(unsafe { &*((p as *const _) as *const g::ObjectClass) });
            v.push(target_of(p.Class as *const c_void));
            v
        }
        KIND_FACTORY => {
            let p = &*(ptr as *const g::FactoryClass);
            vec![target_of(p.Object as *const c_void), house_tag(p.House)]
        }
        KIND_TEAM => {
            let p = &*(ptr as *const g::TeamClass);
            vec![
                p.Id as i64,
                target_of(p.Class as *const c_void),
                house_tag(p.House),
                target_of(p.Member as *const c_void),
            ]
        }
        KIND_TEAMTYPE => {
            let p = &*(ptr as *const g::TeamTypeClass);
            let mut v = vec![p.Id as i64, p.ClassCount as i64];
            for c in p.Class.iter() {
                v.push(target_of(*c as *const c_void));
            }
            v
        }
        KIND_TRIGGER => {
            let p = &*(ptr as *const g::TriggerClass);
            vec![
                p.Id as i64,
                target_of(p.Team as *const c_void),
                p.House as i64,
            ]
        }
        KIND_HOUSE => {
            let p = &*(ptr as *const g::HouseClass);
            let class_house = if p.Class.is_null() {
                -1
            } else if (p.Class as usize) < 0x10000 {
                p.Class as i64
            } else {
                (*p.Class).House as i64
            };
            vec![
                class_house,
                p.ActLike as i64,
                p.RemapColor as i64,
                p.Credits as i64,
                p.InitCalls as i64,
            ]
        }
        KIND_SCORE => {
            let p = &*(ptr as *const g::ScoreClass);
            vec![p.RealTime.StopCalls as i64, p.RealTime.StartCalls as i64]
        }
        KIND_LAYER => {
            let p = &*(ptr as *const g::LayerClass);
            let mut v = vec![p.ItemCount as i64];
            for i in 0..p.ItemCount.max(0) {
                v.push(target_of(p.Items[i as usize] as *const c_void));
            }
            v
        }
        _ => Vec::new(),
    };
    write_snapshot(&cells, out, len)
}
