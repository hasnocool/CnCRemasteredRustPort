//! `AbstractClass` and `AbstractTypeClass` from `TIBERIANDAWN/ABSTRACT.CPP` /
//! `ABSTRACT.H` and `TYPE.H` -- the Tiberian Dawn copy.
//!
//! `ABSTRACT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **27 own live lines** -- its own bodies
//! are `AbstractClass::Distance(TARGET)`, the `AbstractTypeClass` constructor,
//! four one-line virtuals and `AbstractClass::Delete_This`.
//!
//! **The constants are the whole risk.** `RTTI_ABSTRACTTYPE` is the eleventh
//! `RTTIType` enumerator, so **10**; the building radius multiplier is
//! `0x100/4` = **64**; the building type's `Width`/`Height` are the shipped
//! nine-entry tables (`BDATA.CPP:4702-4717`, `BDATA.CPP:4733-4748`). The
//! `Distance(COORDINATE, COORDINATE)` body has no live C++ definition in the
//! tree -- `FUNCTION.H`'s MASM `#pragma aux` is inside `#if (0)` -- so the
//! `#ifdef NEVER` fallback beside it is the only shipped body, and that is what
//! `abstractstub.h` carries. The harness pins the resulting distances on both
//! sides.
//!
//! `Delete_This` is the shipped vtable-restore hack. The object is not
//! allocated with `new`, so the pre-pass spells `delete this` as the closure
//! hook `CNC_Abstract_Destruct`, which records the call and overwrites the
//! first word with a sentinel; the module's own read and restore stay verbatim,
//! and that the first word is unchanged afterwards is what the tests pin.
//!
//! `As_Building`/`As_Coord` are fixture lookups here: `TARGET.CPP`'s bodies
//! walk the game's object arrays, which is not this unit's arithmetic. The
//! harness registers targets and both halves read the same register, with the
//! shipped `check_active` rule kept.

pub use cnc_support::{libcshim, postfix};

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

/// `RTTI_ABSTRACTTYPE`, the eleventh `RTTIType` enumerator (`DEFINES.H:193-220`).
pub const RTTI_ABSTRACTTYPE: u8 = 10;

/// `MOVE_OK`, the first `MoveType` enumerator (`DEFINES.H:332-341`).
pub const MOVE_OK: u8 = 0;

/// `HOUSE_NONE`, the base owner (`DEFINES.H:655-670`).
pub const HOUSE_NONE: i8 = -1;

/// The nine `BSIZE_COUNT` building sizes (`DEFINES.H:2015-2030`).
pub const BSIZE_COUNT: i32 = 9;

/// `AbstractClass`: the coordinate, the two shipped flags, the save/load pad,
/// and the two bodies the file defines.
pub struct Abstract {
    raw: generated::AbstractClass,
}

impl Abstract {
    /// `AbstractClass(void) {Coord = 0L;}` (`ABSTRACT.H:63`). The flags are
    /// zeroed for a deterministic fixture; the shipped constructor only writes
    /// `Coord`.
    pub fn new(coord: u32) -> Self {
        let mut raw: generated::AbstractClass = unsafe { std::mem::zeroed() };
        raw.Coord = coord;
        Self { raw }
    }

    pub fn coord(&self) -> u32 {
        self.raw.Coord
    }

    pub fn set_coord(&mut self, coord: u32) {
        self.raw.Coord = coord;
    }

    pub fn is_active(&self) -> bool {
        self.raw.IsActive != 0
    }

    pub fn is_recently_created(&self) -> bool {
        self.raw.IsRecentlyCreated != 0
    }

    /// `ABSTRACT.H:121`: set `IsActive` and `IsRecentlyCreated` together.
    pub fn set_active(&mut self) {
        unsafe { generated::AbstractClass::Set_Active(&mut self.raw) }
    }

    /// `ABSTRACT.H:101`: the distance to another coordinate (leptons).
    pub fn distance_coord(&self, coord: u32) -> i32 {
        unsafe { generated::AbstractClass::Distance_11(&self.raw, coord) }
    }

    /// `ABSTRACT.H:102`: the distance to a cell.
    pub fn distance_cell(&self, cell: i16) -> i32 {
        unsafe { generated::AbstractClass::Distance_12(&self.raw, cell) }
    }

    /// `ABSTRACT.H:103`: the distance to another object's target coordinate.
    pub fn distance_object(&self, other: &Abstract) -> i32 {
        unsafe { generated::AbstractClass::Distance_13(&self.raw, &other.raw) }
    }

    /// `ABSTRACT.CPP:55-77`: the distance to a target, adjusted by an active
    /// building's average radius.
    pub fn distance_target(&self, target: u16) -> i32 {
        unsafe { generated::cnc_distance_target(&self.raw, target) }
    }

    pub fn center_coord(&self) -> u32 {
        unsafe { self.raw.Center_Coord() }
    }

    pub fn target_coord(&self) -> u32 {
        unsafe { self.raw.Target_Coord() }
    }

    pub fn owner(&self) -> i8 {
        unsafe { self.raw.Owner() }
    }

    pub fn can_enter_cell(&self, cell: i16) -> u8 {
        unsafe { self.raw.Can_Enter_Cell(cell, -1) }
    }

    pub fn ai(&mut self) {
        unsafe { self.raw.AI() }
    }

    /// `ABSTRACT.CPP:109-131`: the shipped vtable-restore hack. The first word
    /// is read, the closure destructor runs, and the word is written back.
    pub fn delete_this(&mut self) {
        unsafe { generated::cnc_destroy_this(&mut self.raw) }
    }

    /// The object's first 32-bit word -- the vtable pointer in the shipped
    /// build, `Coord` in this flattened layout. The restore is what matters.
    pub fn first_word(&self) -> u32 {
        unsafe { *((&self.raw as *const generated::AbstractClass) as *const u32) }
    }
}

impl Default for Abstract {
    fn default() -> Self {
        Self::new(0)
    }
}

/// `AbstractTypeClass`: the INI name and the language name number, plus the
/// four one-line virtuals the file defines.
pub struct AbstractType {
    raw: generated::AbstractTypeClass,
}

impl AbstractType {
    /// `ABSTRACT.CPP:96-101`: `Name = name`, nine INI bytes copied, and the
    /// ninth byte forced to NUL.
    pub fn new(name: i32, ini: &[u8]) -> Self {
        let mut raw: generated::AbstractTypeClass = unsafe { std::mem::zeroed() };
        let mut buffer = ini.to_vec();
        buffer.push(0);
        unsafe {
            generated::AbstractTypeClass::construct_1(
                &mut raw,
                name,
                buffer.as_ptr() as *const std::ffi::c_char,
            )
        };
        Self { raw }
    }

    pub fn name(&self) -> i32 {
        self.raw.Name
    }

    pub fn ini_name(&self) -> [u8; 9] {
        let mut out = [0u8; 9];
        for (i, b) in self.raw.IniName.iter().enumerate() {
            out[i] = *b as u8;
        }
        out
    }

    /// `TYPE.H:255-260`'s inline `Set_Name`.
    pub fn set_name(&mut self, buf: &[u8]) {
        let mut buffer = buf.to_vec();
        buffer.push(0);
        // The shipped inline is `const` but writes `IniName` through a cast; the
        // raw pointer comes from `&mut` here so no shared alias is live.
        let this = &mut self.raw as *mut generated::AbstractTypeClass
            as *const generated::AbstractTypeClass;
        unsafe {
            generated::AbstractTypeClass::Set_Name(this, buffer.as_ptr() as *const std::ffi::c_char)
        }
    }

    pub fn what_am_i(&self) -> u8 {
        unsafe { self.raw.What_Am_I() }
    }

    pub fn coord_fixup(&self, coord: u32) -> u32 {
        unsafe { self.raw.Coord_Fixup(coord) }
    }

    pub fn full_name(&self) -> i32 {
        unsafe { self.raw.Full_Name() }
    }

    pub fn get_ownable(&self) -> u16 {
        unsafe { self.raw.Get_Ownable() }
    }
}

impl Default for AbstractType {
    fn default() -> Self {
        Self::new(0, b"")
    }
}

// ---------------------------------------------------------------------------
// The closure fixture register. `As_Building`/`As_Coord` read it; the harness
// registers targets on both sides with the same calls.
// ---------------------------------------------------------------------------

pub fn world_reset() {
    unsafe { generated::cnc_world_reset() }
}

pub fn set_coord_target(slot: usize, target: u16, coord: u32) {
    unsafe { generated::cnc_set_coord_target(slot as i32, target, coord) }
}

pub fn set_building_target(slot: usize, target: u16, active: bool, size: i32, coord: u32) {
    unsafe { generated::cnc_set_building_target(slot as i32, target, active as i32, size, coord) }
}

pub fn destruct_calls() -> i32 {
    unsafe { generated::cnc_destruct_calls() }
}

pub fn destruct_reset() {
    unsafe { generated::cnc_destruct_reset() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_abstract_td_create(coord: u32) -> *mut Abstract {
    Box::into_raw(Box::new(Abstract::new(coord)))
}

/// # Safety
/// `object` must come from `cnc_abstract_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_destroy(object: *mut Abstract) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_distance_coord(object: *mut Abstract, coord: u32) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).distance_coord(coord)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_distance_cell(object: *mut Abstract, cell: i16) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).distance_cell(cell)
}

/// # Safety
/// Both pointers must come from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_distance_object(
    object: *mut Abstract,
    other: *mut Abstract,
) -> i32 {
    if object.is_null() || other.is_null() {
        return 0;
    }
    (*object).distance_object(&*other)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_distance_target(
    object: *mut Abstract,
    target: u16,
) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).distance_target(target)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_get_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_set_coord(object: *mut Abstract, coord: u32) {
    if !object.is_null() {
        (*object).set_coord(coord);
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_center_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).center_coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_target_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).target_coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_owner(object: *mut Abstract) -> i8 {
    if object.is_null() {
        return 0;
    }
    (*object).owner()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_can_enter_cell(object: *mut Abstract, cell: i16) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).can_enter_cell(cell)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_ai(object: *mut Abstract) {
    if !object.is_null() {
        (*object).ai();
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_set_active(object: *mut Abstract) {
    if !object.is_null() {
        (*object).set_active();
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_is_active(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).is_active() as i32
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_is_recently_created(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).is_recently_created() as i32
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_delete_this(object: *mut Abstract) {
    if !object.is_null() {
        (*object).delete_this();
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_first_word(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).first_word()
}

/// # Safety
/// `ini` must be a NUL-terminated C string, or null for the empty name.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_create(
    name: i32,
    ini: *const std::ffi::c_char,
) -> *mut AbstractType {
    let bytes: Vec<u8> = if ini.is_null() {
        Vec::new()
    } else {
        let mut len = 0usize;
        while *ini.add(len) != 0 {
            len += 1;
        }
        std::slice::from_raw_parts(ini as *const u8, len).to_vec()
    };
    Box::into_raw(Box::new(AbstractType::new(name, &bytes)))
}

/// # Safety
/// `object` must come from `cnc_abstract_td_type_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_destroy(object: *mut AbstractType) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_name(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).name()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`; `out`
/// must have room for nine bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_ini_name(object: *mut AbstractType, out: *mut u8) {
    if object.is_null() || out.is_null() {
        return;
    }
    let bytes = (*object).ini_name();
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, 9);
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`; `buf`
/// must be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_set_name(
    object: *mut AbstractType,
    buf: *const std::ffi::c_char,
) {
    if object.is_null() || buf.is_null() {
        return;
    }
    let mut len = 0usize;
    while *buf.add(len) != 0 {
        len += 1;
    }
    let bytes = std::slice::from_raw_parts(buf as *const u8, len);
    (*object).set_name(bytes);
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_what_am_i(object: *mut AbstractType) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).what_am_i()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_coord_fixup(
    object: *mut AbstractType,
    coord: u32,
) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).coord_fixup(coord)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_full_name(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).full_name()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_td_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_td_type_get_ownable(object: *mut AbstractType) -> u16 {
    if object.is_null() {
        return 0;
    }
    (*object).get_ownable()
}

#[no_mangle]
pub extern "C" fn cnc_abstract_td_world_reset() {
    world_reset();
}

#[no_mangle]
pub extern "C" fn cnc_abstract_td_set_coord_target(slot: i32, target: u16, coord: u32) {
    set_coord_target(slot as usize, target, coord);
}

#[no_mangle]
pub extern "C" fn cnc_abstract_td_set_building_target(
    slot: i32,
    target: u16,
    active: i32,
    size: i32,
    coord: u32,
) {
    set_building_target(slot as usize, target, active != 0, size, coord);
}

#[no_mangle]
pub extern "C" fn cnc_abstract_td_destruct_calls() -> i32 {
    destruct_calls()
}

#[no_mangle]
pub extern "C" fn cnc_abstract_td_destruct_reset() {
    destruct_reset();
}
