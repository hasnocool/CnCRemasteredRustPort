//! `BaseClass` -- `TIBERIANDAWN/BASE.CPP`, translated.
//!
//! The Tiberian Dawn pre-built base list: 156 own live lines. A `BaseClass`
//! owns a list of `BaseNodeClass` entries (a building type and the coordinate
//! it should stand on) and answers whether each one has been built, which
//! building satisfies it, and which hole is next. The bodies are:
//!
//! * `BaseNodeClass`'s `==`, `!=` and unconditional `>` (`BASE.CPP:65-110`);
//! * `Read_INI` -- the `[BASIC] Player` read that sets the *opposite* house,
//!   then `[Base] Count` and the `%03d` entries `BUILDING,COORD`
//!   (`BASE.CPP:133-181`);
//! * `Write_INI` -- erase the section, write `Count`, then the same entries
//!   from the type table's `IniName` (`BASE.CPP:204-232`);
//! * `Load`/`Save` -- the `sizeof(*this)` guard, the house, the count and the
//!   nodes in list order (`BASE.CPP:250-344`);
//! * `Is_Built`/`Get_Building` -- the cell building and the three overlappers,
//!   matched on coordinate, rtti and type (`BASE.CPP:362-416`);
//! * `Is_Node`/`Get_Node`/`Next_Buildable` -- the list walk and the
//!   `STRUCT_NONE` hole test (`BASE.CPP:434-521`).
//!
//! `BASE.CPP` includes `function.h`, the 12,694-line umbrella; measured, the
//! live lines reach only the object model in `cpp/extracted/base_td/
//! basestub.h`: the map cell list, the building/house type tables, the INI
//! runtime and the file stream. The INI runtime is the shipped
//! `PROFILE.CPP`, linked as `cpp/extracted/profile_td/profile.cpp` and routed
//! at `cnc_profile_td` here, so both sides parse the same buffer.
//!
//! The shipped values the parity test pins: `STRUCT_NONE` -1,
//! `STRUCT_WEAP` 0, `STRUCT_POWER` 12, `STRUCT_COUNT` 65, `HOUSE_NONE` -1,
//! `HOUSE_GOOD` 0, `HOUSE_BAD` 1, `HOUSE_COUNT` 10, `RTTI_NONE` 0,
//! `RTTI_BUILDING` 7, and `Coord_Cell`'s `(coord >> 8) & 0xFF |
//! (coord >> 26) & 0x3F`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::c_char;

/// `DEFINES.H:812-892`'s building type count.
pub const STRUCT_COUNT: usize = 65;

/// `DEFINES.H:655-670`'s house count.
pub const HOUSE_COUNT: usize = 10;

/// The shipped mission-style constants, for the parity test.
pub const STRUCT_NONE: StructType = StructType_STRUCT_NONE;
pub const STRUCT_WEAP: StructType = StructType_STRUCT_WEAP;
pub const STRUCT_POWER: StructType = StructType_STRUCT_POWER;
pub const STRUCT_GTOWER: StructType = StructType_STRUCT_GTOWER;
pub const STRUCT_COUNT_TYPE: StructType = StructType_STRUCT_COUNT;
pub const HOUSE_NONE: HousesType = HousesType_HOUSE_NONE;
pub const HOUSE_GOOD: HousesType = HousesType_HOUSE_GOOD;
pub const HOUSE_BAD: HousesType = HousesType_HOUSE_BAD;
pub const RTTI_BUILDING: RTTIType = RTTIType_RTTI_BUILDING;
pub const RTTI_UNIT: RTTIType = RTTIType_RTTI_UNIT;

/// A pre-built base list with the shipped default state.
#[derive(Clone)]
pub struct Base {
    raw: BaseClass,
}

impl Base {
    /// The shipped `BaseClass(void) {}` plus the vector constructor: an empty
    /// node list and an unset house (the harness picks the value).
    pub fn new() -> Self {
        let mut raw: BaseClass = unsafe { std::mem::zeroed() };
        unsafe { BaseClass::Init(&mut raw) };
        raw.House = HOUSE_NONE;
        Self { raw }
    }

    /// `BaseClass::Init`: empty the node list.
    pub fn init(&mut self) {
        unsafe { BaseClass::Init(&mut self.raw) };
    }

    /// `BASE.H:120`'s `House`.
    pub fn house(&self) -> HousesType {
        self.raw.House
    }

    pub fn set_house(&mut self, house: HousesType) {
        self.raw.House = house;
    }

    /// `DynamicVectorClass::Count`.
    pub fn node_count(&self) -> i32 {
        unsafe { DynamicVectorClass_BaseNodeClass_::Count(&self.raw.Nodes) }
    }

    /// The node at `index`, as `(type, coordinate)`.
    pub fn node(&mut self, index: i32) -> (StructType, u32) {
        let node = unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_5(&mut self.raw.Nodes, index)
        };
        unsafe { ((*node).Type, (*node).Coord) }
    }

    /// `Nodes.Add`.
    pub fn add_node(&mut self, kind: StructType, coord: u32) -> i32 {
        let node = BaseNodeClass {
            Type: kind,
            Coord: coord,
        };
        unsafe { DynamicVectorClass_BaseNodeClass_::Add(&mut self.raw.Nodes, &node) }
    }

    /// `BaseClass::Read_INI`.
    pub fn read_ini(&mut self, buffer: *mut c_char) {
        unsafe { BaseClass::Read_INI(&mut self.raw, buffer) };
    }

    /// `BaseClass::Write_INI`.
    pub fn write_ini(&mut self, buffer: *mut c_char) {
        unsafe { BaseClass::Write_INI(&mut self.raw, buffer) };
    }

    /// `BaseClass::Is_Built`.
    pub fn is_built(&mut self, index: i32) -> bool {
        unsafe { BaseClass::Is_Built(&mut self.raw, index) }
    }

    /// `BaseClass::Get_Building`, as the building's harness id (`-1` when the
    /// shipped lookup answers `NULL`).
    pub fn building_id(&mut self, index: i32) -> i32 {
        let building = unsafe { BaseClass::Get_Building(&mut self.raw, index) };
        if building.is_null() {
            -1
        } else {
            unsafe { (*building).Id }
        }
    }

    /// `BaseClass::Is_Node`.
    pub fn is_node(&mut self, building: *mut BuildingClass) -> bool {
        unsafe { BaseClass::Is_Node(&mut self.raw, building) }
    }

    /// The list index `BaseClass::Get_Node` answers, or `-1`.
    pub fn node_index(&mut self, building: *mut BuildingClass) -> i32 {
        let node = unsafe { BaseClass::Get_Node_14(&mut self.raw, building) };
        if node.is_null() {
            return -1;
        }
        let count = self.node_count();
        for index in 0..count {
            let candidate = unsafe {
                DynamicVectorClass_BaseNodeClass_::operator_index_5(&mut self.raw.Nodes, index)
            };
            if candidate == node {
                return index;
            }
        }
        -1
    }

    /// The list index `BaseClass::Next_Buildable` answers, or `-1`.
    pub fn next_buildable_index(&mut self, kind: StructType) -> i32 {
        let node = unsafe { BaseClass::Next_Buildable(&mut self.raw, kind) };
        if node.is_null() {
            return -1;
        }
        let count = self.node_count();
        for index in 0..count {
            let candidate = unsafe {
                DynamicVectorClass_BaseNodeClass_::operator_index_5(&mut self.raw.Nodes, index)
            };
            if candidate == node {
                return index;
            }
        }
        -1
    }

    /// `BaseClass::Save` over an in-memory stream; answers the bytes written,
    /// or `-1` when the shipped body fails.
    pub fn save(&mut self, buffer: &mut [u8]) -> i32 {
        let mut file = FileClass {
            Data: buffer.as_mut_ptr(),
            DataSize: buffer.len() as i32,
            Length: 0,
            Position: 0,
        };
        if unsafe { BaseClass::Save(&mut self.raw, &mut file) } {
            file.Length
        } else {
            -1
        }
    }

    /// `BaseClass::Load` over an in-memory stream.
    pub fn load(&mut self, buffer: &mut [u8]) -> bool {
        let mut file = FileClass {
            Data: buffer.as_mut_ptr(),
            DataSize: buffer.len() as i32,
            Length: buffer.len() as i32,
            Position: 0,
        };
        unsafe { BaseClass::Load(&mut self.raw, &mut file) }
    }
}

impl Default for Base {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_base_td_new() -> *mut Base {
    Box::into_raw(Box::new(Base::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_destroy(base: *mut Base) {
    if !base.is_null() {
        drop(Box::from_raw(base));
    }
}

#[no_mangle]
pub extern "C" fn cnc_base_td_sizeof() -> i32 {
    std::mem::size_of::<BaseClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_house(base: *const Base) -> i32 {
    (*base).house() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_set_house(base: *mut Base, house: i32) {
    (*base).set_house(house as HousesType);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_clear(base: *mut Base) {
    (*base).init();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_node_count(base: *const Base) -> i32 {
    (*base).node_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_node_type(base: *const Base, index: i32) -> i32 {
    (*(base as *mut Base)).node(index).0 as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_node_coord(base: *const Base, index: i32) -> u32 {
    (*(base as *mut Base)).node(index).1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_add_node(base: *mut Base, kind: i32, coord: u32) -> i32 {
    (*base).add_node(kind as StructType, coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_read_ini(base: *mut Base, buffer: *mut c_char) {
    (*base).read_ini(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_write_ini(base: *mut Base, buffer: *mut c_char) {
    (*base).write_ini(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_is_built(base: *mut Base, index: i32) -> bool {
    (*base).is_built(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_building_id(base: *mut Base, index: i32) -> i32 {
    (*base).building_id(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_is_node(
    base: *mut Base,
    building: *mut BuildingClass,
) -> bool {
    (*base).is_node(building)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_node_index(
    base: *mut Base,
    building: *mut BuildingClass,
) -> i32 {
    (*base).node_index(building)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_next_buildable(base: *mut Base, kind: i32) -> i32 {
    (*base).next_buildable_index(kind as StructType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_save(base: *mut Base, buffer: *mut u8, capacity: i32) -> i32 {
    let bytes = std::slice::from_raw_parts_mut(buffer, capacity as usize);
    (*base).save(bytes)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_load(base: *mut Base, buffer: *mut u8, length: i32) -> bool {
    let bytes = std::slice::from_raw_parts_mut(buffer, length as usize);
    (*base).load(bytes)
}

// ---------------------------------------------------------------------------
// The fixtures: buildings, objects, map cells and the type tables.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_building_new(
    kind: i32,
    coord: u32,
    id: i32,
) -> *mut BuildingClass {
    let mut building: BuildingClass = std::mem::zeroed();
    building.Coord = coord;
    building.RTTI = RTTI_BUILDING;
    building.Class = BuildingTypeClass::As_Reference(kind as StructType);
    building.Id = id;
    Box::into_raw(Box::new(building))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_building_destroy(building: *mut BuildingClass) {
    if !building.is_null() {
        drop(Box::from_raw(building));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_object_new(rtti: i32, coord: u32) -> *mut ObjectClass {
    let mut object: ObjectClass = std::mem::zeroed();
    object.Coord = coord;
    object.RTTI = rtti as RTTIType;
    Box::into_raw(Box::new(object))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_object_destroy(object: *mut ObjectClass) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_map_clear() {
    *base_map_mut() = MapClass::default();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_map_set_building(cell: i32, building: *mut BuildingClass) {
    base_map_mut().Cells[cell as usize].Building = building;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_map_set_overlapper(
    cell: i32,
    slot: i32,
    object: *mut ObjectClass,
) {
    base_map_mut().Cells[cell as usize].Overlapper[slot as usize] = object;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_set_building_ini(kind: i32, name: *const c_char) {
    base_building_types_mut()[kind as usize].IniName = name;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_building_ini_name(kind: i32) -> *const c_char {
    base_building_types_mut()[kind as usize].IniName
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_building_from_name(name: *const c_char) -> i32 {
    BuildingTypeClass::From_Name(name) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_set_house_ini(house: i32, name: *const c_char) {
    base_house_types_mut()[house as usize].IniName = name;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_td_house_from_name(name: *const c_char) -> i32 {
    HouseTypeClass::From_Name(name) as i32
}

#[no_mangle]
pub extern "C" fn cnc_base_td_coord_cell(coord: u32) -> i32 {
    unsafe { Coord_Cell_3(coord) as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_base_td_node_eq(type_a: i32, coord_a: u32, type_b: i32, coord_b: u32) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as StructType,
        Coord: coord_a,
    };
    let b = BaseNodeClass {
        Type: type_b as StructType,
        Coord: coord_b,
    };
    unsafe { BaseNodeClass::operator_eq(&mut a, &b) }
}

#[no_mangle]
pub extern "C" fn cnc_base_td_node_ne(type_a: i32, coord_a: u32, type_b: i32, coord_b: u32) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as StructType,
        Coord: coord_a,
    };
    let b = BaseNodeClass {
        Type: type_b as StructType,
        Coord: coord_b,
    };
    unsafe { BaseNodeClass::operator_ne(&mut a, &b) }
}

#[no_mangle]
pub extern "C" fn cnc_base_td_node_gt(type_a: i32, coord_a: u32, type_b: i32, coord_b: u32) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as StructType,
        Coord: coord_a,
    };
    let b = BaseNodeClass {
        Type: type_b as StructType,
        Coord: coord_b,
    };
    unsafe { BaseNodeClass::operator_gt(&mut a, &b) }
}
