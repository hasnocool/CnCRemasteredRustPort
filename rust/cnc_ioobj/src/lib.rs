//! Pointer coding for save/load from `REDALERT/IOOBJ.CPP`, translated.
//!
//! The `Code_Pointers`/`Decode_Pointers` family across the object
//! hierarchy plus `LayerClass::Load`/`Save`, over the `ioobjstub.h`
//! closure: an id registry (`As_Target` returns the stub `Id`;
//! `As_Techno`/`As_Object`/`As_TechnoType`/`HouseClass::As_Pointer`
//! resolve through it) and byte-cursor `Straw`/`Pipe` types.
//! `tools/patch_ioobj_output.py` flattens the dropped base classes
//! back to the shipped layouts and casts the base calls (including
//! the 24-byte second-base adjustment for `CargoClass`).
//!
//! Kinds for the C ABI: 0 object, 1 techno, 2 foot, 3 bullet,
//! 4 radio, 5 team, 6 teamtype, 7 triggertype, 8 factory, 9 house,
//! 10 score, 11 layer.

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
pub const KIND_TECHNO: u32 = 1;
pub const KIND_FOOT: u32 = 2;
pub const KIND_BULLET: u32 = 3;
pub const KIND_RADIO: u32 = 4;
pub const KIND_TEAM: u32 = 5;
pub const KIND_TEAMTYPE: u32 = 6;
pub const KIND_TRIGGERTYPE: u32 = 7;
pub const KIND_FACTORY: u32 = 8;
pub const KIND_HOUSE: u32 = 9;
pub const KIND_SCORE: u32 = 10;
pub const KIND_LAYER: u32 = 11;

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
pub unsafe extern "C" fn cnc_ioobj_new(kind: u32, id: i32) -> *mut c_void {
    match kind {
        KIND_OBJECT => {
            let p = alloc::<g::ObjectClass>();
            (*p).Id = id;
            g::CNC_IOObj_RegisterObject_7(p);
            p as *mut c_void
        }
        KIND_TECHNO => {
            let p = alloc::<g::TechnoClass>();
            (*p).Id = id;
            g::CNC_IOObj_RegisterTechno_8(p);
            p as *mut c_void
        }
        KIND_FOOT => {
            let p = alloc::<g::FootClass>();
            (*p).Id = id;
            g::CNC_IOObj_RegisterFoot_9(p);
            p as *mut c_void
        }
        KIND_BULLET => {
            let p = alloc::<g::BulletClass>();
            (*p).Id = id;
            g::CNC_IOObj_RegisterObject_7(p as *mut g::ObjectClass);
            p as *mut c_void
        }
        KIND_RADIO => {
            let p = alloc::<g::RadioClass>();
            (*p).Id = id;
            g::CNC_IOObj_RegisterObject_7(p as *mut g::ObjectClass);
            g::CNC_IOObj_RegisterTechno_8(p as *mut g::TechnoClass);
            p as *mut c_void
        }
        KIND_TEAM => alloc::<g::TeamClass>() as *mut c_void,
        KIND_TEAMTYPE => alloc::<g::TeamTypeClass>() as *mut c_void,
        KIND_TRIGGERTYPE => alloc::<g::TriggerTypeClass>() as *mut c_void,
        KIND_FACTORY => alloc::<g::FactoryClass>() as *mut c_void,
        KIND_HOUSE => alloc::<g::HouseClass>() as *mut c_void,
        KIND_SCORE => alloc::<g::ScoreClass>() as *mut c_void,
        KIND_LAYER => alloc::<g::LayerClass>() as *mut c_void,
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_new_housetype(house: i32) -> *mut c_void {
    let p = alloc::<g::HouseTypeClass>();
    (*p).House = house;
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_new_house_registered(index: i32) -> *mut c_void {
    let p = alloc::<g::HouseClass>();
    g::CNC_IOObj_RegisterHouse_11(index, p);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_destroy(kind: u32, ptr: *mut c_void) {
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
        KIND_TECHNO => drop_typed!(g::TechnoClass),
        KIND_FOOT => drop_typed!(g::FootClass),
        KIND_BULLET => drop_typed!(g::BulletClass),
        KIND_RADIO => drop_typed!(g::RadioClass),
        KIND_TEAM => drop_typed!(g::TeamClass),
        KIND_TEAMTYPE => drop_typed!(g::TeamTypeClass),
        KIND_TRIGGERTYPE => drop_typed!(g::TriggerTypeClass),
        KIND_FACTORY => drop_typed!(g::FactoryClass),
        KIND_HOUSE => drop_typed!(g::HouseClass),
        KIND_SCORE => drop_typed!(g::ScoreClass),
        KIND_LAYER => drop_typed!(g::LayerClass),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_destroy_housetype(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut g::HouseTypeClass));
    }
}

// ---------------------------------------------------------------- setters

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_next(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::ObjectClass)).Next = target as *mut g::ObjectClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_radio(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::RadioClass)).Radio = target as *mut g::RadioClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_cargo_hold(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::TechnoClass)).CargoHold = target as *mut g::FootClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_payback(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::BulletClass)).Payback = target as *mut g::TechnoClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_foot_member(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::FootClass)).Member = target as *mut g::FootClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_foot_active(ptr: *mut c_void, active: i32) {
    if !ptr.is_null() {
        (*(ptr as *mut g::FootClass)).IsActive = active != 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_team_member(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::TeamClass)).Member = target as *mut g::FootClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_factory_object(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::FactoryClass)).Object = target as *mut g::TechnoClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_factory_house(ptr: *mut c_void, house: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::FactoryClass)).House = house as *mut g::HouseClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_teamtype_count(ptr: *mut c_void, count: i32) {
    if !ptr.is_null() {
        (*(ptr as *mut g::TeamTypeClass)).ClassCount = count;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_teamtype_member(
    ptr: *mut c_void,
    index: i32,
    class: *mut c_void,
    quantity: i32,
) {
    if !ptr.is_null() && index >= 0 && index < 5 {
        let t = &mut (*(ptr as *mut g::TeamTypeClass)).Members[index as usize];
        t.Class = class as *mut g::TechnoTypeClass;
        t.Quantity = quantity;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_new_technotype(id: i32) -> *mut c_void {
    let p = alloc::<g::TechnoTypeClass>();
    (*p).Id = id;
    g::CNC_IOObj_RegisterTechnoType_10(p);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_destroy_technotype(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut g::TechnoTypeClass));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_house_class(ptr: *mut c_void, class: *mut c_void) {
    if !ptr.is_null() {
        (*(ptr as *mut g::HouseClass)).Class = class as *mut g::HouseTypeClass;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_set_house_fields(
    ptr: *mut c_void,
    remap: i32,
    actlike: i32,
    credits: i32,
) {
    if !ptr.is_null() {
        let h = &mut *(ptr as *mut g::HouseClass);
        h.RemapColor = remap;
        h.ActLike = actlike;
        h.Credits = credits;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_layer_add(ptr: *mut c_void, obj: *mut c_void) {
    if !ptr.is_null() {
        g::LayerClass::Add(ptr as *mut g::LayerClass, obj as *mut g::ObjectClass);
    }
}

// ---------------------------------------------------------------- straw/pipe

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_straw_new(data: *const u8, len: i32) -> *mut c_void {
    let p = alloc::<g::Straw>();
    g::Straw::construct_1(p, data, len);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_straw_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut g::Straw));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_straw_pos(ptr: *mut c_void) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    (*(ptr as *mut g::Straw)).Pos
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_pipe_new(cap: i32) -> *mut c_void {
    let mut buf: Vec<u8> = Vec::with_capacity(cap.max(0) as usize);
    buf.resize(cap.max(0) as usize, 0);
    let data = buf.as_mut_ptr();
    std::mem::forget(buf);
    let p = alloc::<g::Pipe>();
    g::Pipe::construct_1(p, data, cap);
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_pipe_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        let pipe = ptr as *mut g::Pipe;
        let cap = (*pipe).Cap.max(0) as usize;
        if !(*pipe).Data.is_null() {
            let _ = Vec::from_raw_parts((*pipe).Data, cap, cap);
        }
        drop(Box::from_raw(pipe));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_pipe_len(ptr: *mut c_void) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    (*(ptr as *mut g::Pipe)).Len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_pipe_copy(ptr: *mut c_void, out: *mut u8, cap: i32) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let pipe = &*(ptr as *mut g::Pipe);
    if !out.is_null() && cap > 0 && !pipe.Data.is_null() {
        let n = std::cmp::min(pipe.Len.max(0) as usize, cap as usize);
        std::ptr::copy_nonoverlapping(pipe.Data, out, n);
    }
    pipe.Len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_layer_load(ptr: *mut c_void, straw: *mut c_void) -> i32 {
    if ptr.is_null() || straw.is_null() {
        return 0;
    }
    g::LayerClass::Load(ptr as *mut g::LayerClass, straw as *mut g::Straw) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_layer_save(ptr: *mut c_void, pipe: *mut c_void) -> i32 {
    if ptr.is_null() || pipe.is_null() {
        return 0;
    }
    g::LayerClass::Save(ptr as *const g::LayerClass, pipe as *mut g::Pipe) as i32
}

// ---------------------------------------------------------------- code/decode

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_code(kind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    match kind {
        KIND_OBJECT => g::ObjectClass::Code_Pointers(ptr as *mut g::ObjectClass),
        KIND_TECHNO => g::TechnoClass::Code_Pointers(ptr as *mut g::TechnoClass),
        KIND_FOOT => g::FootClass::Code_Pointers(ptr as *mut g::FootClass),
        KIND_BULLET => g::BulletClass::Code_Pointers(ptr as *mut g::BulletClass),
        KIND_RADIO => g::RadioClass::Code_Pointers(ptr as *mut g::RadioClass),
        KIND_TEAM => g::TeamClass::Code_Pointers(ptr as *mut g::TeamClass),
        KIND_TEAMTYPE => g::TeamTypeClass::Code_Pointers(ptr as *mut g::TeamTypeClass),
        KIND_TRIGGERTYPE => g::TriggerTypeClass::Code_Pointers(ptr as *mut g::TriggerTypeClass),
        KIND_FACTORY => g::FactoryClass::Code_Pointers(ptr as *mut g::FactoryClass),
        KIND_HOUSE => g::HouseClass::Code_Pointers(ptr as *mut g::HouseClass),
        KIND_SCORE => g::ScoreClass::Code_Pointers(ptr as *mut g::ScoreClass),
        KIND_LAYER => g::LayerClass::Code_Pointers(ptr as *mut g::LayerClass),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_decode(kind: u32, ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    match kind {
        KIND_OBJECT => g::ObjectClass::Decode_Pointers(ptr as *mut g::ObjectClass),
        KIND_TECHNO => g::TechnoClass::Decode_Pointers(ptr as *mut g::TechnoClass),
        KIND_FOOT => g::FootClass::Decode_Pointers(ptr as *mut g::FootClass),
        KIND_BULLET => g::BulletClass::Decode_Pointers(ptr as *mut g::BulletClass),
        KIND_RADIO => g::RadioClass::Decode_Pointers(ptr as *mut g::RadioClass),
        KIND_TEAM => g::TeamClass::Decode_Pointers(ptr as *mut g::TeamClass),
        KIND_TEAMTYPE => g::TeamTypeClass::Decode_Pointers(ptr as *mut g::TeamTypeClass),
        KIND_TRIGGERTYPE => g::TriggerTypeClass::Decode_Pointers(ptr as *mut g::TriggerTypeClass),
        KIND_FACTORY => g::FactoryClass::Decode_Pointers(ptr as *mut g::FactoryClass),
        KIND_HOUSE => g::HouseClass::Decode_Pointers(ptr as *mut g::HouseClass),
        KIND_SCORE => g::ScoreClass::Decode_Pointers(ptr as *mut g::ScoreClass),
        KIND_LAYER => g::LayerClass::Decode_Pointers(ptr as *mut g::LayerClass),
        _ => {}
    }
}

// ---------------------------------------------------------------- snapshots

#[no_mangle]
pub unsafe extern "C" fn cnc_ioobj_snapshot(
    kind: u32,
    ptr: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let cells: Vec<i64> = match kind {
        KIND_OBJECT => {
            let p = &*(ptr as *const g::ObjectClass);
            vec![p.Id as i64, target_of(p.Next as *const c_void)]
        }
        KIND_TECHNO => {
            let p = &*(ptr as *const g::TechnoClass);
            vec![
                p.Id as i64,
                target_of(p.Next as *const c_void),
                target_of(p.Radio as *const c_void),
                target_of(p.CargoHold as *const c_void),
            ]
        }
        KIND_FOOT => {
            let p = &*(ptr as *const g::FootClass);
            vec![
                p.Id as i64,
                target_of(p.Next as *const c_void),
                target_of(p.Radio as *const c_void),
                target_of(p.CargoHold as *const c_void),
                target_of(p.Member as *const c_void),
                p.IsActive as i64,
            ]
        }
        KIND_BULLET => {
            let p = &*(ptr as *const g::BulletClass);
            vec![
                p.Id as i64,
                target_of(p.Next as *const c_void),
                target_of(p.Payback as *const c_void),
            ]
        }
        KIND_RADIO => {
            let p = &*(ptr as *const g::RadioClass);
            vec![
                p.Id as i64,
                target_of(p.Next as *const c_void),
                target_of(p.Radio as *const c_void),
            ]
        }
        KIND_TEAM => {
            let p = &*(ptr as *const g::TeamClass);
            vec![target_of(p.Member as *const c_void)]
        }
        KIND_TEAMTYPE => {
            let p = &*(ptr as *const g::TeamTypeClass);
            let mut v = vec![p.ClassCount as i64];
            for m in p.Members.iter() {
                v.push(target_of(m.Class as *const c_void));
                v.push(m.Quantity as i64);
            }
            v
        }
        KIND_TRIGGERTYPE => {
            let p = &*(ptr as *const g::TriggerTypeClass);
            vec![
                p.Action1.CodeCalls as i64,
                p.Action1.DecodeCalls as i64,
                p.Action2.CodeCalls as i64,
                p.Action2.DecodeCalls as i64,
            ]
        }
        KIND_FACTORY => {
            let p = &*(ptr as *const g::FactoryClass);
            vec![
                target_of(p.Object as *const c_void),
                g::CNC_IOObj_HouseIndex_12(p.House) as i64,
            ]
        }
        KIND_HOUSE => {
            let p = &*(ptr as *const g::HouseClass);
            let class_house = if p.Class.is_null() {
                -1
            } else {
                (*p.Class).House as i64
            };
            vec![
                p.RemapColor as i64,
                p.ActLike as i64,
                p.Credits as i64,
                p.InitCalls as i64,
                class_house,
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
