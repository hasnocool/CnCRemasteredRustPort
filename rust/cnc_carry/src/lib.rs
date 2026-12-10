//! `CarryoverClass` -- `REDALERT/CARRY.CPP`, translated.
//!
//! A scenario carries a handful of objects forward into the next mission. Each
//! one is recorded as the smallest thing that survives a map: its RTTI kind,
//! its one-byte type number, the cell it stood on, the strength it had and who
//! owned it. `Create` later turns that record back into an object, fixes its
//! strength and places it with `Unlimbo`.
//!
//! The unit is 64 own live lines. It includes `function.h`, the umbrella that
//! pulls in the whole object model, so the extraction routes the umbrella at
//! `carrystub.h`. The stub is the de-virtualized closure:
//!
//! * `LinkClass` is flattened into the derived record -- the base's `Next` and
//!   `Prev` are the first two fields, and the shipped default constructor
//!   zeroes them;
//! * `TechnoClass` is flattened into the four constructed objects, because
//!   `Create` casts the base pointer back down and reads `Class->Type`, which
//!   is only sound when the base is the derived object's prefix;
//! * `What_Am_I`, `Owner` and `Unlimbo` answer the fields the shipped virtual
//!   calls answer; `Unlimbo` records the object and the `ScenarioInit` value at
//!   the moment it ran;
//! * `Coord_Cell` and `Cell_Coord` carry their shipped bodies, so the cell
//!   round trip is the game's, not an approximation;
//! * the four `*TypeClass::As_Reference` lookups answer a one-field entry, and
//!   `ScenarioInit` is a plain global.
//!
//! Two details are worth pinning. First, `Create` answers **false** on every
//! path -- the function computes and places the object and then ignores it, so
//! the shipped return is a constant, not a success report. Second, the
//! infantry kind is the only one that clears `ScenarioInit` around its
//! `Unlimbo`; every other kind leaves the loader's flag alone. And that save is
//! a `bool`, so a loader value of 7 is restored as 1 -- a nonzero flag stays
//! nonzero, but its exact value does not survive, which is the shipped
//! behaviour, not a transcription slip.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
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

/// The two shipped state-changes `Create` makes, observed by the tests.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Created {
    /// Did the RTTI kind have a constructor at all?
    pub exists: bool,
    pub rtti: u8,
    /// The one-byte type number the object was built with.
    pub type_byte: i8,
    pub house: i8,
    pub strength: i32,
    /// The constructed object's own `Coord` field, which `Create` never
    /// assigns; the placed coordinate is `last_unlimbo`.
    pub coord: u32,
    pub unlimbo_calls: i32,
    /// The coordinate `Unlimbo` was given.
    pub last_unlimbo: u32,
    /// `ScenarioInit` at the moment `Unlimbo` ran.
    pub unlimbo_scenario: i32,
}

/// A carried-over object: the flattened `LinkClass` prefix, then the shipped
/// five members.
pub struct Carryover {
    raw: CarryoverClass,
}

impl Default for Carryover {
    /// The shipped constructor with no techno: every member at its empty
    /// value (`RTTI_NONE`, cell 0, strength 0, `HOUSE_NONE`).
    fn default() -> Self {
        let mut raw: CarryoverClass = unsafe { std::mem::zeroed() };
        unsafe { CarryoverClass::construct_1(&mut raw, std::ptr::null_mut()) };
        Carryover { raw }
    }
}

impl Carryover {
    /// Record a techno the way the shipped constructor does.
    ///
    /// `rtti` selects which downcast the constructor performs; `type_value` is
    /// the one-byte type number that downcast reads. The four recorded kinds
    /// build the matching derived object, whose `Class->Type` is the byte the
    /// constructor copies. Any other RTTI kind builds a bare `TechnoClass`, so
    /// the switch's `default` arm is reachable.
    pub fn from_techno(rtti: u8, type_value: i8, house: i8, strength: i32, coord: u32) -> Self {
        let mut raw: CarryoverClass = unsafe { std::mem::zeroed() };
        unsafe {
            if rtti == RTTIType_RTTI_UNIT {
                let mut techno: UnitClass = std::mem::zeroed();
                UnitClass::construct(&mut techno, type_value, house);
                techno.Strength = strength;
                techno.Coord = coord;
                CarryoverClass::construct_1(
                    &mut raw,
                    (&mut techno) as *mut UnitClass as *mut TechnoClass,
                );
            } else if rtti == RTTIType_RTTI_INFANTRY {
                let mut techno: InfantryClass = std::mem::zeroed();
                InfantryClass::construct(&mut techno, type_value, house);
                techno.Strength = strength;
                techno.Coord = coord;
                CarryoverClass::construct_1(
                    &mut raw,
                    (&mut techno) as *mut InfantryClass as *mut TechnoClass,
                );
            } else if rtti == RTTIType_RTTI_BUILDING {
                let mut techno: BuildingClass = std::mem::zeroed();
                BuildingClass::construct(&mut techno, type_value, house);
                techno.Strength = strength;
                techno.Coord = coord;
                CarryoverClass::construct_1(
                    &mut raw,
                    (&mut techno) as *mut BuildingClass as *mut TechnoClass,
                );
            } else if rtti == RTTIType_RTTI_VESSEL {
                let mut techno: VesselClass = std::mem::zeroed();
                VesselClass::construct(&mut techno, type_value, house);
                techno.Strength = strength;
                techno.Coord = coord;
                CarryoverClass::construct_1(
                    &mut raw,
                    (&mut techno) as *mut VesselClass as *mut TechnoClass,
                );
            } else {
                let mut techno: TechnoClass = std::mem::zeroed();
                TechnoClass::construct(&mut techno, rtti, house);
                techno.Strength = strength;
                techno.Coord = coord;
                CarryoverClass::construct_1(&mut raw, &mut techno);
            }
        }
        Carryover { raw }
    }

    /// Build a record directly, the way a saved game carries one: the five
    /// shipped members and the flattened base's two null pointers. `Create`
    /// reads only these fields.
    pub fn from_record(rtti: u8, type_value: i8, cell: i16, strength: i32, house: i8) -> Self {
        let mut raw: CarryoverClass = unsafe { std::mem::zeroed() };
        raw.Next = std::ptr::null_mut();
        raw.Prev = std::ptr::null_mut();
        raw.RTTI = rtti;

        if rtti == RTTIType_RTTI_BUILDING {
            raw.Type.Building = type_value;
        } else if rtti == RTTIType_RTTI_INFANTRY {
            raw.Type.Infantry = type_value;
        } else if rtti == RTTIType_RTTI_VESSEL {
            raw.Type.Vessel = type_value;
        } else {
            raw.Type.Unit = type_value;
        }

        raw.Cell = cell;
        raw.Strength = strength;
        raw.House = house;
        Carryover { raw }
    }

    /// The recorded kind.
    pub fn rtti(&self) -> u8 {
        self.raw.RTTI
    }

    /// The recorded one-byte type number, read through the union member the
    /// recorded kind uses.
    pub fn type_byte(&self) -> i8 {
        unsafe {
            if self.raw.RTTI == RTTIType_RTTI_UNIT {
                self.raw.Type.Unit
            } else if self.raw.RTTI == RTTIType_RTTI_BUILDING {
                self.raw.Type.Building
            } else if self.raw.RTTI == RTTIType_RTTI_INFANTRY {
                self.raw.Type.Infantry
            } else if self.raw.RTTI == RTTIType_RTTI_VESSEL {
                self.raw.Type.Vessel
            } else {
                0
            }
        }
    }

    /// The recorded cell.
    pub fn cell(&self) -> i16 {
        self.raw.Cell
    }

    /// The recorded strength.
    pub fn strength(&self) -> i32 {
        self.raw.Strength
    }

    /// The recorded owner.
    pub fn house(&self) -> i8 {
        self.raw.House
    }

    /// The flattened base's forward pointer; the shipped default constructor
    /// zeroes it.
    pub fn next(&self) -> *mut LinkClass {
        self.raw.Next
    }

    /// The flattened base's backward pointer.
    pub fn prev(&self) -> *mut LinkClass {
        self.raw.Prev
    }

    /// `CarryoverClass::Create`: build and place the recorded object. The
    /// shipped answer is always `false`.
    pub fn create(&self) -> bool {
        unsafe { CarryoverClass::Create(&self.raw) }
    }
}

/// Clear the creation record and `ScenarioInit`, so one case cannot read the
/// previous case's object.
pub fn reset() {
    unsafe {
        CNC_CARRY_LAST_TECHNO = std::ptr::null_mut();
        CNC_CARRY_UNLIMBO_SCENARIO = 0;
        ScenarioInit = 0;
    }
}

/// Set the scenario-loader flag `Create` saves and restores.
pub fn set_scenario(value: i32) {
    unsafe { ScenarioInit = value }
}

/// Read the scenario-loader flag after `Create` returned.
pub fn scenario() -> i32 {
    unsafe { ScenarioInit }
}

/// What the last `Create` built, as the stub recorded it.
pub fn created() -> Created {
    unsafe {
        let techno = CNC_CARRY_LAST_TECHNO;
        if techno.is_null() {
            return Created::default();
        }
        let rtti = (*techno).RTTI;
        let type_byte = if rtti == RTTIType_RTTI_UNIT {
            (*(techno as *mut UnitClass))
                .Class
                .as_ref()
                .map_or(0, |c| c.Type)
        } else if rtti == RTTIType_RTTI_INFANTRY {
            (*(techno as *mut InfantryClass))
                .Class
                .as_ref()
                .map_or(0, |c| c.Type)
        } else if rtti == RTTIType_RTTI_BUILDING {
            (*(techno as *mut BuildingClass))
                .Class
                .as_ref()
                .map_or(0, |c| c.Type)
        } else if rtti == RTTIType_RTTI_VESSEL {
            (*(techno as *mut VesselClass))
                .Class
                .as_ref()
                .map_or(0, |c| c.Type)
        } else {
            0
        };
        Created {
            exists: true,
            rtti,
            type_byte,
            house: (*techno).House,
            strength: (*techno).Strength,
            coord: (*techno).Coord,
            unlimbo_calls: (*techno).UnlimboCalls,
            last_unlimbo: (*techno).LastUnlimbo,
            unlimbo_scenario: CNC_CARRY_UNLIMBO_SCENARIO,
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_carry_new(
    rtti: i32,
    type_value: i32,
    house: i32,
    strength: i32,
    coord: u32,
) -> *mut Carryover {
    Box::into_raw(Box::new(Carryover::from_techno(
        rtti as u8,
        type_value as i8,
        house as i8,
        strength,
        coord,
    )))
}

#[no_mangle]
pub extern "C" fn cnc_carry_from_record(
    rtti: i32,
    type_value: i32,
    cell: i32,
    strength: i32,
    house: i32,
) -> *mut Carryover {
    Box::into_raw(Box::new(Carryover::from_record(
        rtti as u8,
        type_value as i8,
        cell as i16,
        strength,
        house as i8,
    )))
}

/// # Safety
/// `carry` must come from `cnc_carry_new` and must not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_carry_free(carry: *mut Carryover) {
    if !carry.is_null() {
        drop(Box::from_raw(carry));
    }
}

#[no_mangle]
pub extern "C" fn cnc_carry_rtti(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).rtti() as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_type(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).type_byte() as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_cell(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).cell() as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_strength(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).strength() }
}

#[no_mangle]
pub extern "C" fn cnc_carry_house(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).house() as i32 }
}

/// `Next` and `Prev` as 64-bit integers, so the harness can assert they are
/// null on both sides.
#[no_mangle]
pub extern "C" fn cnc_carry_next(carry: *const Carryover) -> i64 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).next() as i64 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_prev(carry: *const Carryover) -> i64 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).prev() as i64 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_create(carry: *const Carryover) -> i32 {
    if carry.is_null() {
        return 0;
    }
    unsafe { (*carry).create() as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_carry_reset() {
    reset();
}

#[no_mangle]
pub extern "C" fn cnc_carry_set_scenario(value: i32) {
    set_scenario(value);
}

#[no_mangle]
pub extern "C" fn cnc_carry_scenario() -> i32 {
    scenario()
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_exists() -> i32 {
    created().exists as i32
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_rtti() -> i32 {
    created().rtti as i32
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_type() -> i32 {
    created().type_byte as i32
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_house() -> i32 {
    created().house as i32
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_strength() -> i32 {
    created().strength
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_coord() -> u32 {
    created().coord
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_unlimbo_calls() -> i32 {
    created().unlimbo_calls
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_last_unlimbo() -> u32 {
    created().last_unlimbo
}

#[no_mangle]
pub extern "C" fn cnc_carry_created_unlimbo_scenario() -> i32 {
    created().unlimbo_scenario
}

#[test]
fn the_crate_is_wired() {
    reset();
    let carry = Carryover::from_techno(RTTIType_RTTI_UNIT, 7, 2, 300, 0x0001_8080);
    assert_eq!(carry.rtti(), 28);
    assert_eq!(carry.type_byte(), 7);
    assert!(carry.create() == false);
}
