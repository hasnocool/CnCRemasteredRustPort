//! `BaseClass` -- `REDALERT/BASE.CPP`, translated.
//!
//! The pre-built base list: `BaseNodeClass`'s three comparison operators,
//! `BaseClass::Load`/`Save`, `Is_Built`, `Get_Building`, `Is_Node`, the two
//! `Get_Node` overloads, `Next_Buildable` and `Read_INI`/`Write_INI`: 158 own
//! live lines.
//!
//! `BASE.CPP` includes `function.h`, the 17,538-line umbrella; measured, the
//! live lines reach only the module's own classes, `BuildingClass`'s `Class`
//! and the `ObjectClass` coordinate/rtti pair, `BuildingTypeClass`'s `Type`/
//! `IniName` and its two name lookups, `CCINIClass`'s six reached
//! readers/writers, the map cell and its overlapper list, `PlayerPtr` and
//! `Mono_Clear_Screen`. Those are de-virtualised in
//! `cpp/extracted/base/basestub.h`; the map and the two type tables are
//! fixtures.
//!
//! The shipped values the parity test pins: `RTTI_BUILDING` 5, `STRUCT_NONE`
//! -1, `HOUSE_NONE` -1, `HOUSE_COUNT` 20, `STRUCT_COUNT` 84, `CELL` two bytes
//! and `COORDINATE` four bytes.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;
pub use generated::{
    BaseClass, BaseNodeClass, BuildingClass, BuildingTypeClass, CCINIClass, CellClass,
    DynamicVectorClass_BaseNodeClass_, HouseClass, HouseTypeClass, MapClass, ObjectClass, Pipe,
    RTTIType, Straw, StructType,
};

use std::ffi::{c_char, CStr};

const HOUSE_COUNT: usize = 20;
const STRUCT_COUNT: usize = 84;
const INI_SLOTS: usize = 64;
const FIXTURE_SLOTS: usize = 64;

/// `DEFINES.H:2146`'s clock is not reached by this unit.
pub const RTTI_BUILDING: RTTIType = generated::RTTIType_RTTI_BUILDING;
pub const STRUCT_NONE: StructType = generated::StructType_STRUCT_NONE;
pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;

// ---------------------------------------------------------------------------
// The fixture state. The C++ twin is `cpp/extracted/base/basestub.cpp`; the
// differential harness fills both through the same-shaped entry points.
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
struct IniEntry {
    section: [c_char; 32],
    entry: [c_char; 32],
    value: [c_char; 128],
}

const EMPTY_INI: IniEntry = IniEntry {
    section: [0; 32],
    entry: [0; 32],
    value: [0; 128],
};

static mut INI: [IniEntry; INI_SLOTS] = [EMPTY_INI; INI_SLOTS];
static mut INI_COUNT: usize = 0;
static mut MONO_COUNT: i32 = 0;

static mut HOUSES: std::cell::LazyCell<[HouseTypeClass; HOUSE_COUNT]> =
    std::cell::LazyCell::new(|| make_houses());
static mut TYPES: std::cell::LazyCell<[BuildingTypeClass; STRUCT_COUNT]> =
    std::cell::LazyCell::new(|| make_types());

static mut PLAYER_HOUSE: HouseTypeClass = HouseTypeClass {
    House: HOUSE_NONE,
    IniName: [0; 24],
};
static mut PLAYER: HouseClass = HouseClass {
    Class: std::ptr::null_mut(),
};

static mut FIXTURE_BUILDINGS: [BuildingClass; FIXTURE_SLOTS] = [BuildingClass {
    Coord: 0,
    RTTI: 0,
    Class: std::ptr::null_mut(),
}; FIXTURE_SLOTS];
static mut FIXTURE_TYPES: [BuildingTypeClass; FIXTURE_SLOTS] = [BuildingTypeClass {
    Type: STRUCT_NONE,
    IniName: [0; 24],
}; FIXTURE_SLOTS];
static mut FIXTURE_COUNT: usize = 0;

static mut STRTOK_NEXT: *mut c_char = std::ptr::null_mut();
static mut MAP_CELLS: *mut CellClass = std::ptr::null_mut();

const HOUSE_NAMES: [&str; HOUSE_COUNT] = [
    "Spain", "Greece", "USSR", "England", "Ukraine", "Germany", "France", "Turkey", "GoodGuy",
    "BadGuy", "Neutral", "Special", "Multi1", "Multi2", "Multi3", "Multi4", "Multi5", "Multi6",
    "Multi7", "Multi8",
];

fn set_name<const N: usize>(dst: &mut [c_char; N], src: &str) {
    let bytes = src.as_bytes();
    let count = bytes.len().min(N - 1);
    for i in 0..count {
        dst[i] = bytes[i] as c_char;
    }
    for slot in dst.iter_mut().skip(count) {
        *slot = 0;
    }
}

fn name_string(src: &[c_char]) -> String {
    unsafe { CStr::from_ptr(src.as_ptr()).to_string_lossy().into_owned() }
}

fn make_houses() -> [HouseTypeClass; HOUSE_COUNT] {
    let mut table = [HouseTypeClass::default(); HOUSE_COUNT];
    for (i, house) in table.iter_mut().enumerate() {
        house.House = i as i8;
        set_name(&mut house.IniName, HOUSE_NAMES[i]);
    }
    table
}

fn make_types() -> [BuildingTypeClass; STRUCT_COUNT] {
    let mut table = [BuildingTypeClass::default(); STRUCT_COUNT];
    for (i, type_) in table.iter_mut().enumerate() {
        type_.Type = i as StructType;
        type_.IniName = [0; 24];
    }
    table
}

fn houses() -> &'static mut [HouseTypeClass; HOUSE_COUNT] {
    std::cell::LazyCell::force_mut(unsafe { &mut *&raw mut HOUSES })
}

fn types() -> &'static mut [BuildingTypeClass; STRUCT_COUNT] {
    std::cell::LazyCell::force_mut(unsafe { &mut *&raw mut TYPES })
}

fn map() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(unsafe { &mut *&raw mut generated::Map_5 })
}

fn ensure_map() -> *mut CellClass {
    unsafe {
        if MAP_CELLS.is_null() {
            let cells = vec![CellClass::default(); 16384].into_boxed_slice();
            MAP_CELLS = Box::into_raw(cells) as *mut CellClass;
        }
        map().Array = MAP_CELLS;
        MAP_CELLS
    }
}

fn clear_cells() {
    unsafe {
        std::ptr::write_bytes(ensure_map(), 0, 16384);
    }
}

fn set_player_ptr(value: *mut HouseClass) {
    *std::cell::LazyCell::force_mut(unsafe { &mut *&raw mut generated::PlayerPtr_6 }) = value;
}

fn cstr<'a>(value: *const c_char) -> Option<&'a str> {
    if value.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(value) }.to_str().unwrap_or(""))
    }
}

fn find_entry(section: &str, entry: &str) -> Option<usize> {
    for i in 0..unsafe { INI_COUNT } {
        let item = unsafe { &INI[i] };
        if name_string(&item.section) == section && name_string(&item.entry) == entry {
            return Some(i);
        }
    }
    None
}

fn remove_entry(index: usize) {
    unsafe {
        INI_COUNT -= 1;
        INI[index] = INI[INI_COUNT];
    }
}

fn trim_buffer(buffer: *mut c_char, size: i32) {
    if buffer.is_null() || size <= 0 {
        return;
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(buffer as *mut u8, size as usize) };
    let mut start = 0;
    while start < bytes.len() && (bytes[start] == b' ' || bytes[start] == b'\t') {
        start += 1;
    }
    if start > 0 {
        let len = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        bytes.copy_within(start..len, 0);
        let new_len = len - start;
        for slot in bytes.iter_mut().skip(new_len) {
            *slot = 0;
        }
    }
    let mut end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    while end > 0 && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') {
        end -= 1;
        bytes[end] = 0;
    }
}

fn parse_int(value: &str) -> i32 {
    if let Some(rest) = value.strip_prefix('$') {
        return i32::from_str_radix(rest.trim(), 16).unwrap_or(0);
    }
    if value.ends_with('h') || value.ends_with('H') {
        return i32::from_str_radix(value[..value.len() - 1].trim_start(), 16).unwrap_or(0);
    }
    let trimmed = value.trim_start_matches(|c| c == ' ' || c == '\t');
    let digits: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '+')
        .collect();
    digits.parse().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The `strtok` the shipped body calls. Same process-wide cursor and delimiter
// handling as the `ccini`/`cdfile` crates.
// ---------------------------------------------------------------------------

/// `strtok`, with the C library's process-wide cursor.
pub unsafe fn cnc_strtok(text: *mut c_char, delim: *const c_char) -> *mut c_char {
    let mut start = if text.is_null() { STRTOK_NEXT } else { text };
    if start.is_null() {
        return std::ptr::null_mut();
    }
    while *start != 0 && strchr(delim, *start) != 0 {
        start = start.add(1);
    }
    if *start == 0 {
        STRTOK_NEXT = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut end = start;
    while *end != 0 && strchr(delim, *end) == 0 {
        end = end.add(1);
    }
    if *end != 0 {
        *end = 0;
        STRTOK_NEXT = end.add(1);
    } else {
        STRTOK_NEXT = std::ptr::null_mut();
    }
    start
}

unsafe fn strchr(s: *const c_char, c: c_char) -> i32 {
    let mut p = s;
    while *p != 0 {
        if *p == c {
            return 1;
        }
        p = p.add(1);
    }
    0
}

// ---------------------------------------------------------------------------
// The de-virtualised type tables, identical to `basestub.cpp`.
// ---------------------------------------------------------------------------

impl HouseTypeClass {
    pub unsafe fn As_Reference(house: i8) -> *mut HouseTypeClass {
        let table = houses();
        if house < 0 || house as usize >= HOUSE_COUNT {
            return &mut table[0];
        }
        &mut table[house as usize]
    }

    pub unsafe fn From_Name(name: *const c_char) -> i8 {
        let Some(name) = cstr(name) else {
            return HOUSE_NONE;
        };
        for house in 0..HOUSE_COUNT {
            if name_string(&houses()[house].IniName).eq_ignore_ascii_case(name) {
                return house as i8;
            }
        }
        HOUSE_NONE
    }
}

impl BuildingTypeClass {
    pub unsafe fn As_Reference(type_: StructType) -> *mut BuildingTypeClass {
        let table = types();
        if type_ < 0 || type_ as usize >= STRUCT_COUNT {
            return &mut table[0];
        }
        &mut table[type_ as usize]
    }

    pub unsafe fn From_Name(name: *const c_char) -> StructType {
        let Some(name) = cstr(name) else {
            return STRUCT_NONE;
        };
        for type_ in 0..STRUCT_COUNT {
            if name_string(&types()[type_].IniName).eq_ignore_ascii_case(name) {
                return type_ as StructType;
            }
        }
        STRUCT_NONE
    }
}

impl CCINIClass {
    pub unsafe fn Clear(_this: *mut Self, section: *const c_char, entry: *const c_char) {
        let Some(section) = cstr(section) else {
            INI_COUNT = 0;
            return;
        };
        let entry = cstr(entry);
        for i in (0..INI_COUNT).rev() {
            let item = &INI[i];
            if name_string(&item.section) != section {
                continue;
            }
            if let Some(entry) = entry {
                if name_string(&item.entry) != entry {
                    continue;
                }
            }
            remove_entry(i);
        }
    }

    pub unsafe fn Get_String(
        _this: *const Self,
        section: *const c_char,
        entry: *const c_char,
        defvalue: *const c_char,
        buffer: *mut c_char,
        size: i32,
    ) -> i32 {
        if section.is_null() || entry.is_null() {
            if !buffer.is_null() && size > 0 {
                *buffer = 0;
            }
            return 0;
        }
        let mut value = defvalue;
        if let Some(index) = find_entry(cstr(section).unwrap(), cstr(entry).unwrap()) {
            value = INI[index].value.as_ptr();
        }
        if buffer.is_null() || size == 0 {
            return 0;
        }
        if value.is_null() {
            *buffer = 0;
            return 0;
        }
        if value == buffer {
            return CStr::from_ptr(buffer).to_bytes().len() as i32;
        }
        let source = CStr::from_ptr(value).to_bytes();
        let count = source.len().min((size - 1) as usize);
        std::ptr::copy_nonoverlapping(source.as_ptr() as *const c_char, buffer, count);
        *buffer.add(count) = 0;
        trim_buffer(buffer, size);
        CStr::from_ptr(buffer).to_bytes().len() as i32
    }

    pub unsafe fn Get_Int(
        _this: *const Self,
        section: *const c_char,
        entry: *const c_char,
        defvalue: i32,
    ) -> i32 {
        if section.is_null() || entry.is_null() {
            return defvalue;
        }
        if let Some(index) = find_entry(cstr(section).unwrap(), cstr(entry).unwrap()) {
            return parse_int(&name_string(&INI[index].value));
        }
        defvalue
    }

    pub unsafe fn Put_String(
        _this: *mut Self,
        section: *const c_char,
        entry: *const c_char,
        string: *const c_char,
    ) -> bool {
        if section.is_null() || entry.is_null() {
            return false;
        }
        let section = cstr(section).unwrap();
        let entry = cstr(entry).unwrap();
        if let Some(index) = find_entry(section, entry) {
            remove_entry(index);
        }
        let Some(string) = cstr(string) else {
            return true;
        };
        if string.is_empty() {
            return true;
        }
        if INI_COUNT >= INI_SLOTS {
            return false;
        }
        let target = &mut INI[INI_COUNT];
        INI_COUNT += 1;
        set_name(&mut target.section, section);
        set_name(&mut target.entry, entry);
        set_name(&mut target.value, string);
        true
    }

    pub unsafe fn Put_Int(
        _this: *mut Self,
        section: *const c_char,
        entry: *const c_char,
        number: i32,
        format: i32,
    ) -> bool {
        let text = match format {
            1 => format!("{:X}h", number),
            2 => format!("${:X}", number),
            _ => format!("{}", number),
        };
        let mut buffer = [0 as c_char; 128];
        set_name(&mut buffer, &text);
        CCINIClass::Put_String(_this, section, entry, buffer.as_ptr())
    }

    pub unsafe fn Get_HousesType(
        _this: *const Self,
        section: *const c_char,
        entry: *const c_char,
        defvalue: i8,
    ) -> i8 {
        let mut buffer = [0 as c_char; 128];
        if CCINIClass::Get_String(
            _this,
            section,
            entry,
            c"".as_ptr(),
            buffer.as_mut_ptr(),
            128,
        ) != 0
        {
            return HouseTypeClass::From_Name(buffer.as_ptr());
        }
        defvalue
    }

    pub unsafe fn Put_HousesType(
        _this: *mut Self,
        section: *const c_char,
        entry: *const c_char,
        value: i8,
    ) -> bool {
        let house = HouseTypeClass::As_Reference(value);
        CCINIClass::Put_String(_this, section, entry, HouseTypeClass::Name(house))
    }
}

// ---------------------------------------------------------------------------
// Fixture accessors (the harness's C ABI is at the bottom).
// ---------------------------------------------------------------------------

pub fn reset() {
    unsafe {
        INI_COUNT = 0;
        MONO_COUNT = 0;
        FIXTURE_COUNT = 0;
        STRTOK_NEXT = std::ptr::null_mut();
        *houses() = make_houses();
        *types() = make_types();
        clear_cells();
        PLAYER_HOUSE.House = HOUSE_NONE;
        set_name(&mut PLAYER_HOUSE.IniName, "Spain");
        PLAYER.Class = &raw mut PLAYER_HOUSE;
        set_player_ptr(&raw mut PLAYER);
    }
}

pub fn ini_set(section: &str, entry: &str, value: &str) {
    unsafe {
        if let Some(index) = find_entry(section, entry) {
            remove_entry(index);
        }
        if value.is_empty() || INI_COUNT >= INI_SLOTS {
            return;
        }
        let target = &mut INI[INI_COUNT];
        INI_COUNT += 1;
        set_name(&mut target.section, section);
        set_name(&mut target.entry, entry);
        set_name(&mut target.value, value);
    }
}

pub fn ini_get_int(section: &str, entry: &str, defvalue: i32) -> i32 {
    unsafe {
        if let Some(index) = find_entry(section, entry) {
            return parse_int(&name_string(&INI[index].value));
        }
        defvalue
    }
}

pub fn ini_get_string(section: &str, entry: &str) -> Option<String> {
    unsafe {
        find_entry(section, entry).map(|index| {
            name_string(&INI[index].value)
                .trim_matches(|c| c == ' ' || c == '\t')
                .to_string()
        })
    }
}

pub fn ini_get_houses(section: &str, entry: &str, defvalue: i8) -> i8 {
    match ini_get_string(section, entry) {
        Some(value) => unsafe {
            let mut buffer = [0 as c_char; 128];
            set_name(&mut buffer, &value);
            HouseTypeClass::From_Name(buffer.as_ptr())
        },
        None => defvalue,
    }
}

pub fn set_player_house(house: i8) {
    unsafe {
        PLAYER_HOUSE.House = house;
    }
}

pub fn player_house() -> i8 {
    unsafe { PLAYER_HOUSE.House }
}

pub fn set_building_type(type_: i8, name: &str) {
    if type_ < 0 || type_ as usize >= STRUCT_COUNT {
        return;
    }
    let item = &mut types()[type_ as usize];
    item.Type = type_;
    set_name(&mut item.IniName, name);
}

pub fn building_from_name(name: &str) -> i8 {
    for type_ in 0..STRUCT_COUNT {
        if name_string(&types()[type_].IniName).eq_ignore_ascii_case(name) {
            return type_ as i8;
        }
    }
    STRUCT_NONE
}

pub fn mono_count() -> i32 {
    unsafe { MONO_COUNT }
}

unsafe fn make_building(rtti: RTTIType, type_: StructType, coord: u32) -> *mut BuildingClass {
    if FIXTURE_COUNT >= FIXTURE_SLOTS {
        return std::ptr::null_mut();
    }
    let index = FIXTURE_COUNT;
    FIXTURE_COUNT += 1;
    let type_ptr = &mut FIXTURE_TYPES[index];
    *type_ptr = *BuildingTypeClass::As_Reference(type_);
    type_ptr.Type = type_;
    let building = &mut FIXTURE_BUILDINGS[index];
    building.Coord = coord;
    building.RTTI = rtti;
    building.Class = type_ptr;
    building
}

pub fn set_occupier(cell: i16, rtti: RTTIType, type_: StructType, coord: u32) {
    unsafe {
        if cell < 0 || cell as usize >= 16384 {
            return;
        }
        let cell_ptr = MapClass::operator_index_1(map(), cell);
        (*cell_ptr).OccupierPtr = make_building(rtti, type_, coord) as *mut ObjectClass;
    }
}

pub fn set_overlapper(cell: i16, slot: i32, rtti: RTTIType, type_: StructType, coord: u32) {
    unsafe {
        if cell < 0 || cell as usize >= 16384 || slot < 0 || slot >= 6 {
            return;
        }
        let cell_ptr = MapClass::operator_index_1(map(), cell);
        (*cell_ptr).Overlapper[slot as usize] =
            make_building(rtti, type_, coord) as *mut ObjectClass;
    }
}

pub fn clear_map() {
    unsafe {
        clear_cells();
        FIXTURE_COUNT = 0;
    }
}

pub fn new_base() -> BaseClass {
    unsafe { std::mem::zeroed() }
}

pub fn add_node(base: &mut BaseClass, type_: StructType, cell: i16) {
    let node = BaseNodeClass {
        Type: type_,
        Cell: cell,
    };
    unsafe {
        DynamicVectorClass_BaseNodeClass_::Add(&mut base.Nodes, &node);
    }
}

pub fn node_count(base: &BaseClass) -> i32 {
    unsafe { DynamicVectorClass_BaseNodeClass_::Count(&base.Nodes) }
}

pub fn node(base: &BaseClass, index: i32) -> BaseNodeClass {
    unsafe { *DynamicVectorClass_BaseNodeClass_::operator_index_6(&base.Nodes, index) }
}

pub fn save(base: &BaseClass, buffer: &mut [u8]) -> i32 {
    let mut pipe = Pipe {
        Buffer: buffer.as_mut_ptr(),
        Capacity: buffer.len() as i32,
        Length: 0,
    };
    unsafe {
        BaseClass::Save(base, &mut pipe);
    }
    pipe.Length
}

pub fn load(base: &mut BaseClass, buffer: &[u8]) -> bool {
    let mut straw = Straw {
        Buffer: buffer.as_ptr() as *mut u8,
        Length: buffer.len() as i32,
        Offset: 0,
    };
    unsafe { BaseClass::Load(base, &mut straw) }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_base_reset() {
    reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_ini_reset() {
    INI_COUNT = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_ini_set(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) {
    if let (Some(section), Some(entry), Some(value)) = (cstr(section), cstr(entry), cstr(value)) {
        ini_set(section, entry, value);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_ini_get_int(
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    match (cstr(section), cstr(entry)) {
        (Some(section), Some(entry)) => ini_get_int(section, entry, defvalue),
        _ => defvalue,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_ini_get_string(
    section: *const c_char,
    entry: *const c_char,
    buffer: *mut c_char,
    size: i32,
) -> i32 {
    if buffer.is_null() || size <= 0 {
        return 0;
    }
    *buffer = 0;
    let Some(value) = cstr(section)
        .zip(cstr(entry))
        .and_then(|(section, entry)| ini_get_string(section, entry))
    else {
        return 0;
    };
    let bytes = value.as_bytes();
    let count = bytes.len().min((size - 1) as usize);
    std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, buffer, count);
    *buffer.add(count) = 0;
    count as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_ini_get_houses(
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    match (cstr(section), cstr(entry)) {
        (Some(section), Some(entry)) => ini_get_houses(section, entry, defvalue as i8) as i32,
        _ => defvalue,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_set_player_house(house: i32) {
    set_player_house(house as i8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_player_house() -> i32 {
    player_house() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_set_building_type(type_: i32, name: *const c_char) {
    if let Some(name) = cstr(name) {
        set_building_type(type_ as i8, name);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_building_from_name(name: *const c_char) -> i32 {
    cstr(name)
        .map(|name| building_from_name(name) as i32)
        .unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_mono_count() -> i32 {
    mono_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_set_occupier(cell: i32, rtti: i32, type_: i32, coord: u32) {
    set_occupier(cell as i16, rtti as u8, type_ as i8, coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_set_overlapper(
    cell: i32,
    slot: i32,
    rtti: i32,
    type_: i32,
    coord: u32,
) {
    set_overlapper(cell as i16, slot, rtti as u8, type_ as i8, coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_clear_map() {
    clear_map();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_new() -> *mut BaseClass {
    Box::into_raw(Box::new(new_base()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_free(base: *mut BaseClass) {
    if !base.is_null() {
        drop(Box::from_raw(base));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_init(base: *mut BaseClass) {
    BaseClass::Init(base);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_add_node(base: *mut BaseClass, type_: i32, cell: i32) {
    add_node(&mut *base, type_ as i8, cell as i16);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_count(base: *const BaseClass) -> i32 {
    node_count(&*base)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_type(base: *const BaseClass, index: i32) -> i32 {
    node(&*base, index).Type as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_cell(base: *const BaseClass, index: i32) -> i32 {
    node(&*base, index).Cell as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_house(base: *const BaseClass) -> i32 {
    (*base).House as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_set_house(base: *mut BaseClass, house: i32) {
    (*base).House = house as i8;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_is_built(base: *const BaseClass, index: i32) -> i32 {
    BaseClass::Is_Built(base, index) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_get_building_type(base: *const BaseClass, index: i32) -> i32 {
    let building = BaseClass::Get_Building(base, index);
    if building.is_null() {
        -100
    } else {
        (*(*building).Class).Type as i32
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_get_building_coord(base: *const BaseClass, index: i32) -> u32 {
    let building = BaseClass::Get_Building(base, index);
    if building.is_null() {
        0
    } else {
        (*building).Coord
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_get_node_by_index(base: *mut BaseClass, index: i32) -> i32 {
    let node = BaseClass::Get_Node_15(base, index);
    node_index(base, node)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_get_node_by_cell(base: *mut BaseClass, cell: i32) -> i32 {
    let node = BaseClass::Get_Node_16(base, cell as i16);
    node_index(base, node)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_get_node_by_building(
    base: *mut BaseClass,
    rtti: i32,
    type_: i32,
    coord: u32,
) -> i32 {
    let mut btype = BuildingTypeClass::default();
    btype.Type = type_ as i8;
    let building = BuildingClass {
        Coord: coord,
        RTTI: rtti as u8,
        Class: &mut btype,
    };
    let node = BaseClass::Get_Node_14(base, &building);
    node_index(base, node)
}

unsafe fn node_index(base: *mut BaseClass, node: *mut BaseNodeClass) -> i32 {
    if node.is_null() {
        return -1;
    }
    let count = DynamicVectorClass_BaseNodeClass_::Count(&raw const (*base).Nodes);
    for index in 0..count {
        let item =
            DynamicVectorClass_BaseNodeClass_::operator_index_5(&raw mut (*base).Nodes, index);
        if item == node {
            return index;
        }
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_next_buildable(base: *mut BaseClass, type_: i32) -> i32 {
    let node = BaseClass::Next_Buildable(base, type_ as i8);
    node_index(base, node)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_is_node(
    base: *mut BaseClass,
    rtti: i32,
    type_: i32,
    coord: u32,
) -> i32 {
    let mut btype = BuildingTypeClass::default();
    btype.Type = type_ as i8;
    let building = BuildingClass {
        Coord: coord,
        RTTI: rtti as u8,
        Class: &mut btype,
    };
    BaseClass::Is_Node(base, &building) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_eq(
    type_a: i32,
    cell_a: i32,
    type_b: i32,
    cell_b: i32,
) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as i8,
        Cell: cell_a as i16,
    };
    let b = BaseNodeClass {
        Type: type_b as i8,
        Cell: cell_b as i16,
    };
    BaseNodeClass::operator_eq(&mut a, &b)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_ne(
    type_a: i32,
    cell_a: i32,
    type_b: i32,
    cell_b: i32,
) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as i8,
        Cell: cell_a as i16,
    };
    let b = BaseNodeClass {
        Type: type_b as i8,
        Cell: cell_b as i16,
    };
    BaseNodeClass::operator_ne(&mut a, &b)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_node_gt(
    type_a: i32,
    cell_a: i32,
    type_b: i32,
    cell_b: i32,
) -> i32 {
    let mut a = BaseNodeClass {
        Type: type_a as i8,
        Cell: cell_a as i16,
    };
    let b = BaseNodeClass {
        Type: type_b as i8,
        Cell: cell_b as i16,
    };
    BaseNodeClass::operator_gt(&mut a, &b)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_save(
    base: *const BaseClass,
    buffer: *mut u8,
    capacity: i32,
) -> i32 {
    let slice = std::slice::from_raw_parts_mut(buffer, capacity.max(0) as usize);
    save(&*base, slice)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_load(
    base: *mut BaseClass,
    buffer: *const u8,
    length: i32,
) -> i32 {
    let slice = std::slice::from_raw_parts(buffer, length.max(0) as usize);
    load(&mut *base, slice) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_read_ini(base: *mut BaseClass) {
    let mut ini = CCINIClass {};
    BaseClass::Read_INI(base, &mut ini);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_write_ini(base: *mut BaseClass) {
    let mut ini = CCINIClass {};
    BaseClass::Write_INI(base, &mut ini);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_base_sizeof() -> i32 {
    std::mem::size_of::<BaseClass>() as i32
}

/// The mono recorder's hook (the generated `Mono_Clear_Screen_7`).
pub unsafe fn fx_mono_clear_screen() {
    MONO_COUNT += 1;
}
