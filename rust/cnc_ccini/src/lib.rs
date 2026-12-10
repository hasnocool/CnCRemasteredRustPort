//! `CCINIClass` from `REDALERT/CCINI.CPP` / `CCINI.H`.
//!
//! The typed INI database: every `Get_*`/`Put_*` converts between the INI text
//! and the game's enumerations, and `Calculate_Message_Digest` serialises the
//! database through a SHA pipe. Measured with
//! `tools/measure_units.py --defines shipped`: the unit is **378 own live
//! lines** and reaches `CCINIClass`, the `INIClass` base and eleven
//! `*TypeClass` names.
//!
//! The base database is the `cnc_ini` closure, carried in the same translation
//! so `CCINIClass : INIClass` is one Rust struct. The type classes are not
//! this unit's arithmetic: every reached member is a name-table lookup or a
//! `Name()`/`IniName` read, de-virtualised to the free functions in this file
//! and in `ccinistub.cpp`, over the same synthetic tables on both sides.
//!
//! The message digest is the shipped `SHAPipe` over `INIClass::Save`; this
//! crate feeds the serialised bytes to `cnc_sha` instead of linking the pipe
//! chain, and the differential harness compares the resulting INI text.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::cell::RefCell;
use std::ffi::{c_char, c_void, CStr};
use std::rc::Rc;

use cnc_support::libcshim::cnc_strcasecmp;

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
    use crate::cnc_strcat;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");

    // `fixed`'s comparison operators are dropped by cpp2rust; re-add them over
    // the same 32-bit `Raw` field the shipped operators compare, exactly as
    // `cnc_ini` does for its closure.
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}

    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}

    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }
}

use generated::{CCINIClass, Pipe, PipeKind, Straw, StrawKind, TriggerTypeClass};

// ---------------------------------------------------------------------------
// The two chain ends the database needs.
// ---------------------------------------------------------------------------

struct SourceState {
    data: Box<[u8]>,
    offset: usize,
}

/// Dispatch target for `StrawKind::Source`.
///
/// # Safety
/// `p` must point at a live segment whose `Source` is a live `Rc<SourceState>`.
pub(crate) unsafe fn source_get(p: *mut Straw, dest: *mut c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Source.is_null() || len <= 0 {
            return 0;
        }
        let state = &mut *(*p).Source.cast::<SourceState>();
        if state.offset >= state.data.len() {
            return 0;
        }
        let take = std::cmp::min(len as usize, state.data.len() - state.offset);
        std::ptr::copy_nonoverlapping(
            state.data.as_ptr().add(state.offset),
            dest.cast::<u8>(),
            take,
        );
        state.offset += take;
        take as i32
    }
}

/// A straw that serves a fixed buffer, then reports end-of-stream.
#[repr(C)]
pub struct SourceStraw {
    pub(crate) raw: Straw,
    state: Rc<SourceState>,
}

impl SourceStraw {
    pub fn new(data: Vec<u8>) -> Self {
        let mut raw: Straw = unsafe { std::mem::zeroed() };
        let state = Rc::new(SourceState {
            data: data.into(),
            offset: 0,
        });

        raw.Source = (Rc::into_raw(state.clone()) as *mut SourceState).cast::<c_void>();
        raw.Kind = StrawKind::Source;

        Self { raw, state }
    }

    fn straw_ptr(&mut self) -> *mut Straw {
        &mut self.raw as *mut Straw
    }
}

impl Drop for SourceStraw {
    fn drop(&mut self) {
        if !self.raw.Source.is_null() {
            unsafe {
                Rc::decrement_strong_count(self.raw.Source.cast::<SourceState>());
            }
            self.raw.Source = std::ptr::null_mut();
        }
    }
}

struct SinkState {
    data: RefCell<Vec<u8>>,
}

/// Dispatch target for `PipeKind::Sink`.
///
/// # Safety
/// `p` must point at a live segment whose `Sink` is a live `Rc<SinkState>`.
pub(crate) unsafe fn sink_put(p: *mut Pipe, source: *const c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Sink.is_null() || len <= 0 {
            return 0;
        }
        let state = &*(*p).Sink.cast::<SinkState>();
        state
            .data
            .borrow_mut()
            .extend_from_slice(std::slice::from_raw_parts(
                source.cast::<u8>(),
                len as usize,
            ));
        len
    }
}

/// A pipe that stores what is pushed through it.
#[repr(C)]
pub struct SinkPipe {
    pub(crate) raw: Pipe,
    state: Rc<SinkState>,
}

impl SinkPipe {
    pub fn new() -> Self {
        let mut raw: Pipe = unsafe { std::mem::zeroed() };
        let state = Rc::new(SinkState {
            data: RefCell::new(Vec::new()),
        });

        raw.Sink = (Rc::into_raw(state.clone()) as *mut SinkState).cast::<c_void>();
        raw.Kind = PipeKind::Sink;

        Self { raw, state }
    }

    fn pipe_ptr(&mut self) -> *mut Pipe {
        &mut self.raw as *mut Pipe
    }

    pub fn stored(&self) -> std::cell::Ref<'_, Vec<u8>> {
        self.state.data.borrow()
    }
}

impl Default for SinkPipe {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SinkPipe {
    fn drop(&mut self) {
        if !self.raw.Sink.is_null() {
            unsafe {
                Rc::decrement_strong_count(self.raw.Sink.cast::<SinkState>());
            }
            self.raw.Sink = std::ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// libc spellings the generated code calls.
// ---------------------------------------------------------------------------

/// `strcat`, which the normaliser names but `libcshim` does not carry.
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut end = dest;
        while *end != 0 {
            end = end.add(1);
        }
        let mut from = src;
        loop {
            let byte = *from;
            *end = byte;
            if byte == 0 {
                break;
            }
            end = end.add(1);
            from = from.add(1);
        }
        dest
    }
}

static mut STRTOK_NEXT: *mut c_char = std::ptr::null_mut();

/// `strtok`, with the C library's process-wide cursor.
pub unsafe fn cnc_strtok(text: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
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
// The de-virtualised type database, identical to `ccinistub.cpp`.
// ---------------------------------------------------------------------------

macro_rules! from_name {
    ($names:expr, $name:expr, $none:expr) => {{
        let names: &[&[u8]] = $names;
        if $name.is_null() {
            $none
        } else {
            let mut found = $none;
            for (i, candidate) in names.iter().enumerate() {
                if cnc_strcasecmp($name, candidate.as_ptr().cast()) == 0 {
                    found = i as _;
                    break;
                }
            }
            found
        }
    }};
}

macro_rules! name_of {
    ($names:expr, $value:expr, $none:expr) => {{
        let names: &[&[u8]] = $names;
        let index = $value as i64;
        if index < 0 || index as usize >= names.len() {
            $none
        } else {
            names[index as usize].as_ptr().cast()
        }
    }};
}

static BUILDINGS: &[&[u8]] = &[
    b"GAP\0",
    b"WEAP\0",
    b"POWER\0",
    b"REFINERY\0",
    b"BARRACKS\0",
];
static UNITS: &[&[u8]] = &[b"HTANK\0", b"MTANK\0", b"JEEP\0", b"MCV\0"];
static BULLETS: &[&[u8]] = &[b"INVISIBLE\0", b"CANNON\0", b"TORPEDO\0", b"FIREBALL\0"];
static OVERLAYS: &[&[u8]] = &[b"SANDBAG_WALL\0", b"BRICK_WALL\0", b"WOOD_WALL\0"];
static HOUSES: &[&[u8]] = &[
    b"SPAIN\0",
    b"GREECE\0",
    b"USSR\0",
    b"ENGLAND\0",
    b"UKRAINE\0",
    b"GERMANY\0",
    b"FRANCE\0",
    b"TURKEY\0",
    b"GOOD\0",
    b"BAD\0",
    b"NEUTRAL\0",
];
static TERRAINS: &[&[u8]] = &[b"TREE1\0", b"TREE2\0", b"CLUMP1\0"];
static THEATERS: &[&[u8]] = &[b"TEMPERATE\0", b"SNOW\0", b"INTERIOR\0"];
static THEMES: &[&[u8]] = &[b"BIGF\0", b"CRUS\0", b"FAC1\0"];
static SOURCES: &[&[u8]] = &[b"NORTH\0", b"EAST\0", b"SOUTH\0", b"WEST\0", b"AIR\0"];
static CRATES: &[&[u8]] = &[b"MONEY\0", b"UNIT\0", b"CLOAK\0", b"ARMOR\0"];
static VQS: &[&[u8]] = &[b"AAGUN\0", b"MIG\0", b"BATTLE\0"];
static VOCS: &[&[u8]] = &[b"GIRL_OKAY\0", b"GIRL_YEAH\0", b"ACKNOWL\0", b"AFFIRM\0"];
static ANIMS: &[&[u8]] = &[b"FBALL1\0", b"SMOKE_PUFF\0", b"MOVE_FLASH\0"];
static WARHEADS: &[&[u8]] = &[
    b"SA\0",
    b"HE\0",
    b"AP\0",
    b"FIRE\0",
    b"HOLLOW_POINT\0",
    b"TESLA\0",
    b"DOG\0",
    b"NUKE\0",
];
static WEAPONS: &[&[u8]] = &[b"COLT45\0", b"VULCAN\0", b"RIFLE\0", b"DRAGON\0", b"SCUD\0"];
static ARMORS: &[&[u8]] = &[
    b"NONE\0",
    b"WOOD\0",
    b"ALUMINUM\0",
    b"STEEL\0",
    b"CONCRETE\0",
];

static TRIGGER1: [u8; 9] = *b"TRIGGER1\0";
static TRIGGER2: [u8; 9] = *b"TRIGGER2\0";
static TRIGGER3: [u8; 9] = *b"TRIGGER3\0";

#[no_mangle]
pub unsafe extern "C" fn Building_From_Name(name: *const c_char) -> generated::StructType {
    from_name!(BUILDINGS, name, generated::StructType_STRUCT_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Building_IniName(value: generated::StructType) -> *const c_char {
    name_of!(BUILDINGS, value, b"\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Unit_From_Name(name: *const c_char) -> generated::UnitType {
    from_name!(UNITS, name, generated::UnitType_UNIT_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Unit_Name(value: generated::UnitType) -> *const c_char {
    name_of!(UNITS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Bullet_From_Name(name: *const c_char) -> generated::BulletType {
    from_name!(BULLETS, name, generated::BulletType_BULLET_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Bullet_Name(value: generated::BulletType) -> *const c_char {
    name_of!(BULLETS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Overlay_From_Name(name: *const c_char) -> generated::OverlayType {
    from_name!(OVERLAYS, name, generated::OverlayType_OVERLAY_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Overlay_Name(value: generated::OverlayType) -> *const c_char {
    name_of!(OVERLAYS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn House_From_Name(name: *const c_char) -> generated::HousesType {
    from_name!(HOUSES, name, generated::HousesType_HOUSE_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn House_Name(value: generated::HousesType) -> *const c_char {
    name_of!(HOUSES, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Terrain_From_Name(name: *const c_char) -> generated::TerrainType {
    from_name!(TERRAINS, name, generated::TerrainType_TERRAIN_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Terrain_Name(value: generated::TerrainType) -> *const c_char {
    name_of!(TERRAINS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Theater_From_Name(name: *const c_char) -> generated::TheaterType {
    from_name!(THEATERS, name, generated::TheaterType_THEATER_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Theater_Name(value: generated::TheaterType) -> *const c_char {
    name_of!(THEATERS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Theme_From_Name(name: *const c_char) -> generated::ThemeType {
    from_name!(THEMES, name, generated::ThemeType_THEME_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Theme_Base_Name(value: generated::ThemeType) -> *const c_char {
    name_of!(THEMES, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Source_From_Name(name: *const c_char) -> generated::SourceType {
    from_name!(SOURCES, name, generated::SourceType_SOURCE_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Source_Name(value: generated::SourceType) -> *const c_char {
    name_of!(SOURCES, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Crate_From_Name(name: *const c_char) -> generated::CrateType {
    from_name!(CRATES, name, 0xff_u8 as generated::CrateType)
}

#[no_mangle]
pub unsafe extern "C" fn Crate_Name(value: generated::CrateType) -> *const c_char {
    name_of!(CRATES, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn VQ_From_Name(name: *const c_char) -> generated::VQType {
    from_name!(VQS, name, generated::VQType_VQ_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn VQ_Name(value: generated::VQType) -> *const c_char {
    name_of!(VQS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Voc_From_Name(name: *const c_char) -> generated::VocType {
    from_name!(VOCS, name, generated::VocType_VOC_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Voc_Name(value: generated::VocType) -> *const c_char {
    name_of!(VOCS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Anim_From_Name(name: *const c_char) -> generated::AnimType {
    from_name!(ANIMS, name, generated::AnimType_ANIM_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Anim_Name(value: generated::AnimType) -> *const c_char {
    name_of!(ANIMS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Warhead_From_Name(name: *const c_char) -> generated::WarheadType {
    from_name!(WARHEADS, name, generated::WarheadType_WARHEAD_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Warhead_Name(value: generated::WarheadType) -> *const c_char {
    name_of!(WARHEADS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Weapon_From_Name(name: *const c_char) -> generated::WeaponType {
    from_name!(WEAPONS, name, generated::WeaponType_WEAPON_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Weapon_Name(value: generated::WeaponType) -> *const c_char {
    name_of!(WEAPONS, value, b"<none>\0".as_ptr().cast())
}

#[no_mangle]
pub unsafe extern "C" fn Armor_From_Name(name: *const c_char) -> generated::ArmorType {
    from_name!(ARMORS, name, generated::ArmorType_ARMOR_NONE)
}

#[no_mangle]
pub unsafe extern "C" fn Armor_Name(value: generated::ArmorType) -> *const c_char {
    name_of!(ARMORS, value, b"<none>\0".as_ptr().cast())
}

const HOUSEF_ALLIES: i32 = (1 << generated::HousesType_HOUSE_ENGLAND)
    | (1 << generated::HousesType_HOUSE_SPAIN)
    | (1 << generated::HousesType_HOUSE_GREECE)
    | (1 << generated::HousesType_HOUSE_GERMANY)
    | (1 << generated::HousesType_HOUSE_FRANCE)
    | (1 << generated::HousesType_HOUSE_TURKEY)
    | (1 << generated::HousesType_HOUSE_GOOD);
const HOUSEF_SOVIET: i32 = (1 << generated::HousesType_HOUSE_USSR)
    | (1 << generated::HousesType_HOUSE_UKRAINE)
    | (1 << generated::HousesType_HOUSE_BAD);

#[no_mangle]
pub unsafe extern "C" fn Owner_From_Name(name: *const c_char) -> i32 {
    if name.is_null() {
        return 0;
    }
    if cnc_strcasecmp(name, b"allies\0".as_ptr().cast()) == 0 {
        return HOUSEF_ALLIES;
    }
    if cnc_strcasecmp(name, b"soviet\0".as_ptr().cast()) == 0 {
        return HOUSEF_SOVIET;
    }
    let house = House_From_Name(name);
    if house == generated::HousesType_HOUSE_NONE {
        0
    } else {
        1_i32 << house
    }
}

pub unsafe fn Trigger_From_Name(name: *const c_char) -> *mut TriggerTypeClass {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    for trigger in [&TRIGGER1, &TRIGGER2, &TRIGGER3] {
        if cnc_strcasecmp(name, trigger.as_ptr().cast()) == 0 {
            return trigger.as_ptr() as *mut TriggerTypeClass;
        }
    }
    std::ptr::null_mut()
}

pub unsafe fn Trigger_Name(trigger: *const TriggerTypeClass) -> *const c_char {
    if trigger.is_null() {
        return b"\0".as_ptr().cast();
    }
    let ptr = trigger.cast::<u8>();
    for trigger in [&TRIGGER1, &TRIGGER2, &TRIGGER3] {
        if ptr == trigger.as_ptr() {
            return trigger.as_ptr().cast();
        }
    }
    b"\0".as_ptr().cast()
}

/// The C ABI spellings of the trigger table, unique against the C++ stub.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_trigger_from_name(name: *const c_char) -> *mut TriggerTypeClass {
    Trigger_From_Name(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_trigger_name(trigger: *const TriggerTypeClass) -> *const c_char {
    Trigger_Name(trigger)
}

/// The shipped `Calculate_Message_Digest`: serialise the database and SHA it.
#[no_mangle]
pub unsafe extern "C" fn Calculate_Digest(this: *const CCINIClass, out: *mut u8) {
    let mut sink = SinkPipe::new();
    generated::CCINIClass::Save(this, sink.pipe_ptr(), false);
    let digest = cnc_sha::digest(&sink.stored());
    std::ptr::copy_nonoverlapping(digest.as_ptr(), out, 20);
}

// ---------------------------------------------------------------------------
// The typed database.
// ---------------------------------------------------------------------------

/// The kind tag the generic C ABI uses for the typed getters/putters.
pub const KIND_BUILDINGS: i32 = 0;
pub const KIND_UNIT: i32 = 1;
pub const KIND_ANIM: i32 = 2;
pub const KIND_ARMOR: i32 = 3;
pub const KIND_BULLET: i32 = 4;
pub const KIND_HOUSE: i32 = 5;
pub const KIND_LEPTON: i32 = 6;
pub const KIND_MPH: i32 = 7;
pub const KIND_OVERLAY: i32 = 8;
pub const KIND_SOURCE: i32 = 9;
pub const KIND_TERRAIN: i32 = 10;
pub const KIND_THEATER: i32 = 11;
pub const KIND_THEME: i32 = 12;
pub const KIND_VQ: i32 = 13;
pub const KIND_VOC: i32 = 14;
pub const KIND_WARHEAD: i32 = 15;
pub const KIND_WEAPON: i32 = 16;
pub const KIND_OWNERS: i32 = 17;
pub const KIND_CRATE: i32 = 18;

pub struct CcIni {
    /// Boxed, because the section list links its own sentinels.
    raw: Box<CCINIClass>,
}

impl CcIni {
    pub fn new() -> Self {
        let mut raw: Box<CCINIClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe { CCINIClass::construct(&mut *raw) };
        Self { raw }
    }

    /// `CCINIClass::Load(Straw &, bool)` (`CCINI.CPP:130-161`).
    pub fn load(&mut self, data: &[u8], withdigest: bool) -> i32 {
        let mut source = SourceStraw::new(data.to_vec());
        unsafe { CCINIClass::Load(&mut *self.raw, source.straw_ptr(), withdigest) }
    }

    /// `CCINIClass::Save(Pipe &, bool) const` (`CCINI.CPP:196-247`).
    pub fn save(&self, sink: &mut SinkPipe, withdigest: bool) -> i32 {
        unsafe { CCINIClass::Save(&*self.raw, sink.pipe_ptr(), withdigest) }
    }

    /// `CCINIClass::Get_Unique_ID` (`CCINI.CPP:1422-1436`).
    pub fn unique_id(&self) -> i32 {
        unsafe { CCINIClass::Get_Unique_ID(&*self.raw) }
    }

    /// One typed getter, selected by `kind`.
    pub fn get_int(&self, kind: i32, section: &CStr, entry: &CStr, def: i64) -> i64 {
        let this = &*self.raw as *const CCINIClass;
        let s = section.as_ptr();
        let e = entry.as_ptr();
        unsafe {
            match kind {
                KIND_BUILDINGS => CCINIClass::Get_Buildings(this, s, e, def as i32) as i64,
                KIND_UNIT => CCINIClass::Get_UnitType(this, s, e, def as _) as i64,
                KIND_ANIM => CCINIClass::Get_AnimType(this, s, e, def as _) as i64,
                KIND_ARMOR => CCINIClass::Get_ArmorType(this, s, e, def as _) as i64,
                KIND_BULLET => CCINIClass::Get_BulletType(this, s, e, def as _) as i64,
                KIND_HOUSE => CCINIClass::Get_HousesType(this, s, e, def as _) as i64,
                KIND_LEPTON => CCINIClass::Get_Lepton(this, s, e, def as _) as i64,
                KIND_MPH => CCINIClass::Get_MPHType(this, s, e, def as _) as i64,
                KIND_OVERLAY => CCINIClass::Get_OverlayType(this, s, e, def as _) as i64,
                KIND_SOURCE => CCINIClass::Get_SourceType(this, s, e, def as _) as i64,
                KIND_TERRAIN => CCINIClass::Get_TerrainType(this, s, e, def as _) as i64,
                KIND_THEATER => CCINIClass::Get_TheaterType(this, s, e, def as _) as i64,
                KIND_THEME => CCINIClass::Get_ThemeType(this, s, e, def as _) as i64,
                KIND_VQ => CCINIClass::Get_VQType(this, s, e, def as _) as i64,
                KIND_VOC => CCINIClass::Get_VocType(this, s, e, def as _) as i64,
                KIND_WARHEAD => CCINIClass::Get_WarheadType(this, s, e, def as _) as i64,
                KIND_WEAPON => CCINIClass::Get_WeaponType(this, s, e, def as _) as i64,
                KIND_OWNERS => CCINIClass::Get_Owners(this, s, e, def as i32) as i64,
                KIND_CRATE => CCINIClass::Get_CrateType(this, s, e, def as _) as i64,
                _ => def,
            }
        }
    }

    /// One typed setter, selected by `kind`.
    pub fn put_int(&mut self, kind: i32, section: &CStr, entry: &CStr, value: i64) -> bool {
        let this = &mut *self.raw as *mut CCINIClass;
        let s = section.as_ptr();
        let e = entry.as_ptr();
        unsafe {
            match kind {
                KIND_BUILDINGS => CCINIClass::Put_Buildings(this, s, e, value as i32),
                KIND_UNIT => CCINIClass::Put_UnitType(this, s, e, value as _),
                KIND_ANIM => CCINIClass::Put_AnimType(this, s, e, value as _),
                KIND_ARMOR => CCINIClass::Put_ArmorType(this, s, e, value as _),
                KIND_BULLET => CCINIClass::Put_BulletType(this, s, e, value as _),
                KIND_HOUSE => CCINIClass::Put_HousesType(this, s, e, value as _),
                KIND_LEPTON => CCINIClass::Put_Lepton(this, s, e, value as _),
                KIND_MPH => CCINIClass::Put_MPHType(this, s, e, value as _),
                KIND_OVERLAY => CCINIClass::Put_OverlayType(this, s, e, value as _),
                KIND_SOURCE => CCINIClass::Put_SourceType(this, s, e, value as _),
                KIND_TERRAIN => CCINIClass::Put_TerrainType(this, s, e, value as _),
                KIND_THEATER => CCINIClass::Put_TheaterType(this, s, e, value as _),
                KIND_THEME => CCINIClass::Put_ThemeType(this, s, e, value as _),
                KIND_VQ => CCINIClass::Put_VQType(this, s, e, value as _),
                KIND_VOC => CCINIClass::Put_VocType(this, s, e, value as _),
                KIND_WARHEAD => CCINIClass::Put_WarheadType(this, s, e, value as _),
                KIND_WEAPON => CCINIClass::Put_WeaponType(this, s, e, value as _),
                KIND_OWNERS => CCINIClass::Put_Owners(this, s, e, value as i32),
                KIND_CRATE => CCINIClass::Put_CrateType(this, s, e, value as _),
                _ => false,
            }
        }
    }

    /// `Get_TriggerType` (`CCINI.CPP:1073-1083`).
    pub fn get_trigger(&self, section: &CStr, entry: &CStr) -> *mut TriggerTypeClass {
        unsafe {
            CCINIClass::Get_TriggerType(
                &*self.raw as *const CCINIClass,
                section.as_ptr(),
                entry.as_ptr(),
            )
        }
    }

    /// `Put_TriggerType` (`CCINI.CPP:1102-1105`).
    pub fn put_trigger(
        &mut self,
        section: &CStr,
        entry: &CStr,
        value: *mut TriggerTypeClass,
    ) -> bool {
        unsafe {
            CCINIClass::Put_TriggerType(
                &mut *self.raw as *mut CCINIClass,
                section.as_ptr(),
                entry.as_ptr(),
                value,
            )
        }
    }
}

impl Default for CcIni {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_ccini_new() -> *mut CcIni {
    Box::into_raw(Box::new(CcIni::new()))
}

/// # Safety
/// `handle` must come from `cnc_ccini_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_free(handle: *mut CcIni) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// # Safety
/// `handle` must be live, `data` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_load(
    handle: *mut CcIni,
    data: *const c_void,
    len: i32,
    withdigest: i32,
) -> i32 {
    let Some(handle) = handle.as_mut() else {
        return 0;
    };
    let bytes = if data.is_null() || len <= 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(data.cast::<u8>(), len as usize)
    };
    handle.load(bytes, withdigest != 0)
}

/// # Safety
/// `handle` and `sink` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_save(
    handle: *const CcIni,
    sink: *mut SinkPipe,
    withdigest: i32,
) -> i32 {
    let (Some(handle), Some(sink)) = (handle.as_ref(), sink.as_mut()) else {
        return 0;
    };
    handle.save(sink, withdigest != 0)
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_unique_id(handle: *const CcIni) -> i32 {
    match handle.as_ref() {
        Some(handle) => handle.unique_id(),
        None => 0,
    }
}

/// # Safety
/// `handle` must be live and the strings NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_get_int(
    handle: *const CcIni,
    kind: i32,
    section: *const c_char,
    entry: *const c_char,
    def: i64,
) -> i64 {
    let (Some(handle), Some(section), Some(entry)) =
        (handle.as_ref(), borrowed(section), borrowed(entry))
    else {
        return def;
    };
    handle.get_int(kind, section, entry, def)
}

/// # Safety
/// `handle` must be live and the strings NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_put_int(
    handle: *mut CcIni,
    kind: i32,
    section: *const c_char,
    entry: *const c_char,
    value: i64,
) -> i32 {
    let (Some(handle), Some(section), Some(entry)) =
        (handle.as_mut(), borrowed(section), borrowed(entry))
    else {
        return 0;
    };
    i32::from(handle.put_int(kind, section, entry, value))
}

/// # Safety
/// `handle` must be live and the strings NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_get_trigger(
    handle: *const CcIni,
    section: *const c_char,
    entry: *const c_char,
) -> *mut TriggerTypeClass {
    let (Some(handle), Some(section), Some(entry)) =
        (handle.as_ref(), borrowed(section), borrowed(entry))
    else {
        return std::ptr::null_mut();
    };
    handle.get_trigger(section, entry)
}

/// # Safety
/// `handle` must be live and the strings NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_put_trigger(
    handle: *mut CcIni,
    section: *const c_char,
    entry: *const c_char,
    value: *mut TriggerTypeClass,
) -> i32 {
    let (Some(handle), Some(section), Some(entry)) =
        (handle.as_mut(), borrowed(section), borrowed(entry))
    else {
        return 0;
    };
    i32::from(handle.put_trigger(section, entry, value))
}

#[no_mangle]
pub extern "C" fn cnc_ccini_sink_create() -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new()))
}

/// # Safety
/// `handle` must come from `cnc_ccini_sink_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_sink_destroy(handle: *mut SinkPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_sink_stored(handle: *const SinkPipe) -> i32 {
    match handle.as_ref() {
        Some(sink) => sink.stored().len() as i32,
        None => 0,
    }
}

/// # Safety
/// `handle` must be live and `dest` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccini_sink_copy(
    handle: *const SinkPipe,
    dest: *mut c_void,
    capacity: i32,
) -> i32 {
    let Some(sink) = handle.as_ref() else {
        return 0;
    };
    if dest.is_null() || capacity <= 0 {
        return 0;
    }
    let stored = sink.stored();
    let take = std::cmp::min(capacity as usize, stored.len());
    std::ptr::copy_nonoverlapping(stored.as_ptr(), dest.cast::<u8>(), take);
    take as i32
}

fn borrowed<'a>(text: *const c_char) -> Option<&'a CStr> {
    if text.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(text) })
    }
}
