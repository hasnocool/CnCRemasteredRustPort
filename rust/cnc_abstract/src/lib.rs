//! `AbstractClass` and `AbstractTypeClass` from `REDALERT/ABSTRACT.CPP` /
//! `ABSTRACT.H` and `TYPE.H` -- the Red Alert copy.
//!
//! `ABSTRACT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **30 own live lines** -- its own bodies
//! are `AbstractClass::Distance(TARGET)`, the `AbstractTypeClass` constructor,
//! `Coord_Fixup`, `Full_Name` and `Get_Ownable`.
//!
//! **The constants are the whole risk.** Red Alert has no
//! `RTTI_ABSTRACTTYPE`; `What_Am_I` answers the stored `RTTI` member.
//! `Get_Ownable` is `HOUSEF_ALLIES | HOUSEF_SOVIET | HOUSEF_OTHERS`, which is
//! every house bit 0..19, so **0xFFFFF**. The building radius multiplier is
//! `0x100/4` = **64**; the building type's `Width`/`Height` are the shipped
//! nine-entry tables (`BDATA.CPP:3528-3542`, `BDATA.CPP:3560-3571`) and
//! `Height` takes the shipped `bib=false` default. `Distance` is the shipped
//! `COORD.CPP:121-133` body: unsigned lepton accessors, signed differences,
//! then `max + min/2` with unsigned halving.
//!
//! `As_Building`/`As_Coord` are fixture lookups here: the shipped bodies walk
//! the game's object arrays, which is not this unit's arithmetic. The harness
//! registers targets and both halves read the same register, with the shipped
//! `check_active` rule kept.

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

// The de-virtualised layout is deliberate: see docs/testing/TEST_WAIVERS.md.
// The shipped classes are polymorphic (the vptr implied by the virtual
// destructor at `ABSTRACT.H:91`, the `IsActive`/`IsRecentlyCreated` `:1`
// bitfields at `ABSTRACT.H:77,84`), but nothing in this closure dispatches
// through the vtable and no consumer overlays C++ memory onto the Rust side --
// the differential harness reads every answer through `extern "C"` accessors
// on opaque pointers. These asserts pin the repr(C) offsets the translation
// keeps; the compiled C++ offsets are pinned by static_asserts in
// `cpp/harness/abstract_diff.cpp`.
const _: () = {
    assert!(std::mem::size_of::<generated::AbstractClass>() == 24);
    assert!(std::mem::offset_of!(generated::AbstractClass, RTTI) == 0);
    assert!(std::mem::offset_of!(generated::AbstractClass, ID) == 4);
    assert!(std::mem::offset_of!(generated::AbstractClass, Coord) == 8);
    assert!(std::mem::offset_of!(generated::AbstractClass, Height) == 12);
    assert!(std::mem::offset_of!(generated::AbstractClass, IsActive) == 16);
    assert!(std::mem::offset_of!(generated::AbstractClass, IsRecentlyCreated) == 20);
    assert!(std::mem::size_of::<generated::AbstractTypeClass>() == 36);
    assert!(std::mem::offset_of!(generated::AbstractTypeClass, RTTI) == 0);
    assert!(std::mem::offset_of!(generated::AbstractTypeClass, ID) == 4);
    assert!(std::mem::offset_of!(generated::AbstractTypeClass, IniName) == 8);
    assert!(std::mem::offset_of!(generated::AbstractTypeClass, FullName) == 32);
};

/// `RTTI_UNITTYPE`, the thirtieth `RTTIType` enumerator (`DEFINES.H:421-455`).
pub const RTTI_UNITTYPE: u8 = 29;

/// `RTTI_UNIT`, the twenty-ninth `RTTIType` enumerator.
pub const RTTI_UNIT: u8 = 28;

/// `MOVE_OK`, the first `MoveType` enumerator (`DEFINES.H:844-853`).
pub const MOVE_OK: u8 = 0;

/// `HOUSE_NONE`, the base owner (`DEFINES.H:1163-1194`).
pub const HOUSE_NONE: i8 = -1;

/// `DIR_MAX` is Red Alert's 255 (`FACE.H:39-51`).
pub const DIR_MAX: u8 = 255;

/// The nine `BSIZE_COUNT` building sizes (`DEFINES.H:2976-2990`).
pub const BSIZE_COUNT: i32 = 9;

/// `HOUSEF_ALLIES | HOUSEF_SOVIET | HOUSEF_OTHERS` = every house bit 0..19.
pub const HOUSEF_ALL: i32 = 0xFFFFF;

/// `AbstractClass`: the RTTI/ID pair, the coordinate, the height and the two
/// shipped flags.
pub struct Abstract {
    raw: generated::AbstractClass,
}

impl Abstract {
    /// `ABSTRACT.H:89`: `RTTI`/`ID` stored, `Coord = 0xFFFFFFFF`,
    /// `Height = 0`.
    pub fn new(rtti: u8, id: i32) -> Self {
        let mut raw: generated::AbstractClass = unsafe { std::mem::zeroed() };
        unsafe { generated::AbstractClass::construct_2(&mut raw, rtti, id) };
        Self { raw }
    }

    /// The shipped constructor plus an explicit coordinate, for fixtures that
    /// need a known position.
    pub fn new_at(rtti: u8, id: i32, coord: u32) -> Self {
        let mut object = Self::new(rtti, id);
        object.set_coord(coord);
        object
    }

    pub fn rtti(&self) -> u8 {
        self.raw.RTTI
    }

    pub fn id(&self) -> i32 {
        self.raw.ID
    }

    pub fn coord(&self) -> u32 {
        self.raw.Coord
    }

    pub fn set_coord(&mut self, coord: u32) {
        self.raw.Coord = coord;
    }

    pub fn height(&self) -> i32 {
        self.raw.Height
    }

    pub fn is_active(&self) -> bool {
        self.raw.IsActive != 0
    }

    pub fn is_recently_created(&self) -> bool {
        self.raw.IsRecentlyCreated != 0
    }

    /// `ABSTRACT.H:139`: set `IsActive` and `IsRecentlyCreated` together.
    pub fn set_active(&mut self) {
        unsafe { generated::AbstractClass::Set_Active(&mut self.raw) }
    }

    /// `ABSTRACT.H:98`: the shipped target composition.
    pub fn as_target(&self) -> i32 {
        unsafe { generated::AbstractClass::As_Target(&self.raw) }
    }

    /// `ABSTRACT.H:99`: the stored RTTI.
    pub fn what_am_i(&self) -> u8 {
        unsafe { generated::AbstractClass::What_Am_I(&self.raw) }
    }

    /// `ABSTRACT.H:96`: the base name is the empty string.
    pub fn name(&self) -> *const std::ffi::c_char {
        unsafe { generated::AbstractClass::Name(&self.raw) }
    }

    pub fn center_coord(&self) -> u32 {
        unsafe { generated::AbstractClass::Center_Coord(&self.raw) }
    }

    pub fn target_coord(&self) -> u32 {
        unsafe { generated::AbstractClass::Target_Coord(&self.raw) }
    }

    pub fn owner(&self) -> i8 {
        unsafe { generated::AbstractClass::Owner(&self.raw) }
    }

    pub fn can_enter_cell(&self, cell: i16) -> u8 {
        unsafe { generated::AbstractClass::Can_Enter_Cell(&self.raw, cell, -1) }
    }

    pub fn ai(&mut self) {
        unsafe { generated::AbstractClass::AI(&mut self.raw) }
    }

    /// `ABSTRACT.H:125`: the distance to another coordinate (leptons).
    pub fn distance_coord(&self, coord: u32) -> i32 {
        unsafe { generated::AbstractClass::Distance_15(&self.raw, coord) }
    }

    /// `ABSTRACT.H:127`: the distance to another object's target coordinate.
    pub fn distance_object(&self, other: &Abstract) -> i32 {
        unsafe { generated::AbstractClass::Distance_16(&self.raw, &other.raw) }
    }

    /// `ABSTRACT.CPP:90-111`: the distance to a target, adjusted by an active
    /// building's average radius.
    pub fn distance_target(&self, target: i32) -> i32 {
        unsafe { generated::cnc_distance_target(&self.raw, target) }
    }
}

/// `AbstractTypeClass`: the RTTI/ID pair, the 24-byte INI name and the
/// language name number, plus the constructor and four virtuals the file
/// defines.
pub struct AbstractType {
    raw: generated::AbstractTypeClass,
}

impl AbstractType {
    /// `ABSTRACT.CPP:131-138`: the initializer list stores `RTTI`, `ID` and
    /// `FullName`, then 24 INI bytes are copied and the last is forced to NUL.
    pub fn new(rtti: u8, id: i32, name: i32, ini: &[u8]) -> Self {
        let mut raw: generated::AbstractTypeClass = unsafe { std::mem::zeroed() };
        let mut buffer = ini.to_vec();
        buffer.push(0);
        unsafe {
            generated::AbstractTypeClass::construct_2(
                &mut raw,
                rtti,
                id,
                name,
                buffer.as_ptr() as *const std::ffi::c_char,
            )
        };
        Self { raw }
    }

    pub fn rtti(&self) -> u8 {
        self.raw.RTTI
    }

    pub fn id(&self) -> i32 {
        self.raw.ID
    }

    pub fn full_name_field(&self) -> i32 {
        self.raw.FullName
    }

    pub fn ini_name(&self) -> [u8; 24] {
        let mut out = [0u8; 24];
        for (i, b) in self.raw.IniName.iter().enumerate() {
            out[i] = *b as u8;
        }
        out
    }

    /// `TYPE.H:87-90`'s inline `Set_Name`.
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

    /// `TYPE.H:81`: the stored RTTI.
    pub fn what_am_i(&self) -> u8 {
        unsafe { generated::AbstractTypeClass::What_Am_I(&self.raw) }
    }

    /// `TYPE.H:82`: the shipped target composition.
    pub fn as_target(&self) -> i32 {
        unsafe { generated::AbstractTypeClass::As_Target(&self.raw) }
    }

    /// `TYPE.H:86`: the 24-byte INI name.
    pub fn name(&self) -> *const std::ffi::c_char {
        unsafe { generated::AbstractTypeClass::Name(&self.raw) }
    }

    pub fn coord_fixup(&self, coord: u32) -> u32 {
        unsafe { generated::AbstractTypeClass::Coord_Fixup(&self.raw, coord) }
    }

    pub fn full_name(&self) -> i32 {
        unsafe { generated::AbstractTypeClass::Full_Name(&self.raw) }
    }

    /// `ABSTRACT.CPP:207-210`: every house bit 0..19, so `0xFFFFF`.
    pub fn get_ownable(&self) -> i32 {
        unsafe { generated::AbstractTypeClass::Get_Ownable(&self.raw) }
    }
}

// ---------------------------------------------------------------------------
// The closure fixture register. `As_Building`/`As_Coord` read it; the harness
// registers targets on both sides with the same calls.
// ---------------------------------------------------------------------------

pub fn world_reset() {
    unsafe { generated::cnc_world_reset() }
}

pub fn set_coord_target(slot: usize, target: i32, coord: u32) {
    unsafe { generated::cnc_set_coord_target(slot as i32, target, coord) }
}

pub fn set_building_target(slot: usize, target: i32, active: bool, size: i32, coord: u32) {
    unsafe { generated::cnc_set_building_target(slot as i32, target, active as i32, size, coord) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_abstract_create(rtti: u8, id: i32, coord: u32) -> *mut Abstract {
    Box::into_raw(Box::new(Abstract::new_at(rtti, id, coord)))
}

/// # Safety
/// `object` must come from `cnc_abstract_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_destroy(object: *mut Abstract) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_distance_coord(object: *mut Abstract, coord: u32) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).distance_coord(coord)
}

/// # Safety
/// Both pointers must come from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_distance_object(
    object: *mut Abstract,
    other: *mut Abstract,
) -> i32 {
    if object.is_null() || other.is_null() {
        return 0;
    }
    (*object).distance_object(&*other)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_distance_target(object: *mut Abstract, target: i32) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).distance_target(target)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_get_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_set_coord(object: *mut Abstract, coord: u32) {
    if !object.is_null() {
        (*object).set_coord(coord);
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_center_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).center_coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_target_coord(object: *mut Abstract) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).target_coord()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_owner(object: *mut Abstract) -> i8 {
    if object.is_null() {
        return 0;
    }
    (*object).owner()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_can_enter_cell(object: *mut Abstract, cell: i16) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).can_enter_cell(cell)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_ai(object: *mut Abstract) {
    if !object.is_null() {
        (*object).ai();
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_set_active(object: *mut Abstract) {
    if !object.is_null() {
        (*object).set_active();
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_is_active(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).is_active() as i32
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_is_recently_created(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).is_recently_created() as i32
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_as_target(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).as_target()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_what_am_i(object: *mut Abstract) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).what_am_i()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_get_height(object: *mut Abstract) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).height()
}

/// # Safety
/// `ini` must be a NUL-terminated C string, or null for the empty name.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_create(
    rtti: u8,
    id: i32,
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
    Box::into_raw(Box::new(AbstractType::new(rtti, id, name, &bytes)))
}

/// # Safety
/// `object` must come from `cnc_abstract_type_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_destroy(object: *mut AbstractType) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_rtti(object: *mut AbstractType) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).rtti()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_id(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).id()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_full_name_field(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).full_name_field()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`; `out`
/// must have room for 24 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_ini_name(object: *mut AbstractType, out: *mut u8) {
    if object.is_null() || out.is_null() {
        return;
    }
    let bytes = (*object).ini_name();
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, 24);
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`; `buf`
/// must be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_set_name(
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
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_what_am_i(object: *mut AbstractType) -> u8 {
    if object.is_null() {
        return 0;
    }
    (*object).what_am_i()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_as_target(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).as_target()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_coord_fixup(
    object: *mut AbstractType,
    coord: u32,
) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).coord_fixup(coord)
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_full_name(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).full_name()
}

/// # Safety
/// `object` must be a live pointer from `cnc_abstract_type_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_abstract_type_get_ownable(object: *mut AbstractType) -> i32 {
    if object.is_null() {
        return 0;
    }
    (*object).get_ownable()
}

#[no_mangle]
pub extern "C" fn cnc_abstract_world_reset() {
    world_reset();
}

#[no_mangle]
pub extern "C" fn cnc_abstract_set_coord_target(slot: i32, target: i32, coord: u32) {
    set_coord_target(slot as usize, target, coord);
}

#[no_mangle]
pub extern "C" fn cnc_abstract_set_building_target(
    slot: i32,
    target: i32,
    active: i32,
    size: i32,
    coord: u32,
) {
    set_building_target(slot as usize, target, active != 0, size, coord);
}
