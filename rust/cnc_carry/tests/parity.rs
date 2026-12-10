//! `CarryoverClass` from `REDALERT/CARRY.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! the initialiser list of `CarryoverClass::CarryoverClass`, its four-way
//! switch, and `Create`'s construction, strength assignment, infantry-only
//! `ScenarioInit` clear and its constant answer. Every one is also compared
//! against the C++ extraction by `cpp/harness/carry_diff.cpp`.
//!
//! The details worth pinning, because they are easy to get wrong when copying
//! the class by eye:
//!
//! * the initialiser is `RTTI_NONE`, cell 0, strength 0, `HOUSE_NONE`; the four
//!   recorded kinds are RTTI 5 (`BUILDING`), 13 (`INFANTRY`), 28 (`UNIT`) and
//!   30 (`VESSEL`), and `HOUSE_NONE` is -1;
//! * the recorded type is a **one-byte** number, read through the union member
//!   that matches the RTTI kind;
//! * the cell is `Coord_Cell(coord)` -- the high byte of each 16-bit lepton,
//!   masked to 7 bits and packed X low, Y high;
//! * `Create` answers `false` on every path;
//! * only infantry clears `ScenarioInit` around its `Unlimbo`, and it restores
//!   it afterwards.

use cnc_carry::*;

/// The creation record is process-wide, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The four kinds `Create` constructs, with the RTTI tag each stamps.
const KINDS: [(u8, u8); 4] = [
    (RTTIType_RTTI_UNIT, 28),
    (RTTIType_RTTI_INFANTRY, 13),
    (RTTIType_RTTI_BUILDING, 5),
    (RTTIType_RTTI_VESSEL, 30),
];

/// The shipped enumerators this unit compares against.
#[test]
fn the_constants_are_the_shipped_ones() {
    assert_eq!(RTTIType_RTTI_NONE, 0, "RTTI_NONE is the first tag");
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_INFANTRY, 13);
    assert_eq!(RTTIType_RTTI_UNIT, 28);
    assert_eq!(RTTIType_RTTI_VESSEL, 30);
    assert_eq!(RTTIType_RTTI_COUNT, 32, "the tag list has 32 entries");
    assert_eq!(HousesType_HOUSE_NONE, -1, "HOUSE_NONE is the empty house");
}

/// The constructor with no techno is the initialiser list: every member at its
/// empty value.
#[test]
fn the_constructor_with_no_techno_is_the_empty_record() {
    let _serial = serial();
    let carry = Carryover::default();
    assert_eq!(carry.rtti(), RTTIType_RTTI_NONE);
    assert_eq!(carry.type_byte(), 0, "the union starts zeroed");
    assert_eq!(carry.cell(), 0);
    assert_eq!(carry.strength(), 0);
    assert_eq!(carry.house(), HousesType_HOUSE_NONE);
    assert!(carry.next().is_null(), "LinkClass() zeroes Next");
    assert!(carry.prev().is_null(), "LinkClass() zeroes Prev");
}

/// Each recorded kind copies `Class->Type`, `Owner()`, `Strength` and
/// `Coord_Cell(Coord)` -- and nothing else.
#[test]
fn the_constructor_records_each_kind() {
    let _serial = serial();
    // coord = cell X 3, cell Y 5, no sub-cell leptons: 0x05000300.
    let coord = 0x0500_0300;
    let expected_cell = 3 | (5 << 7);
    for (rtti, tag) in KINDS {
        for type_value in [-128i8, -1, 0, 7, 127] {
            let carry = Carryover::from_techno(rtti, type_value, HousesType_HOUSE_USSR, 300, coord);
            assert_eq!(carry.rtti(), rtti, "What_Am_I is the recorded tag");
            assert_eq!(carry.rtti(), tag, "the shipped tag value");
            assert_eq!(carry.type_byte(), type_value, "Class->Type is copied");
            assert_eq!(carry.house(), HousesType_HOUSE_USSR, "Owner()");
            assert_eq!(carry.strength(), 300, "techno->Strength");
            assert_eq!(carry.cell(), expected_cell, "Coord_Cell(techno->Coord)");
            assert!(carry.next().is_null());
            assert!(carry.prev().is_null());
        }
    }
}

/// A tag with no constructor is recorded as a tag and no type: the switch's
/// `default` arm does nothing, but the house, strength and cell are still
/// copied.
#[test]
fn an_unknown_kind_records_only_the_tag() {
    let _serial = serial();
    let carry = Carryover::from_techno(
        RTTIType_RTTI_BULLET,
        9,
        HousesType_HOUSE_GREECE,
        42,
        0x0001_0080,
    );
    assert_eq!(carry.rtti(), RTTIType_RTTI_BULLET);
    assert_eq!(carry.type_byte(), 0, "no union member was written");
    assert_eq!(carry.house(), HousesType_HOUSE_GREECE);
    assert_eq!(carry.strength(), 42);
    assert_eq!(
        carry.cell(),
        0,
        "0x0080 is lepton 128 of cell 0, so the recorded cell is 0"
    );
}

/// `Coord_Cell` reads the high byte of each lepton and keeps seven bits;
/// `Cell_Coord` puts the cell's centre back at lepton 128. The two are inverse
/// over the 14-bit cell space.
#[test]
fn cell_and_coord_are_the_shipped_packing() {
    unsafe {
        assert_eq!(Coord_Cell(0x0500_0300), 3 | (5 << 7));
        assert_eq!(
            Coord_Cell(0xFFFF_FFFF),
            127 | (127 << 7),
            "both 7-bit fields saturate"
        );
        assert_eq!(Cell_Coord(643), 0x0580_0380, "X = 3<<8|128, Y = 5<<8|128");
        for cell in 0..=(127 | (127 << 7)) {
            assert_eq!(Coord_Cell(Cell_Coord(cell)), cell, "the cell round trip");
        }
    }
}

/// `Create` builds the recorded kind, copies the strength into it, and places
/// it with `Unlimbo` at `Cell_Coord(Cell)`. The shipped answer is `false`.
#[test]
fn create_builds_and_places_each_kind() {
    let _serial = serial();
    for (rtti, tag) in KINDS {
        let type_value = 7i8;
        let carry = Carryover::from_record(rtti, type_value, 643, 300, HousesType_HOUSE_USSR);
        reset();
        set_scenario(1);
        assert_eq!(carry.create(), false, "Create always answers false");
        let made = created();
        assert!(made.exists, "the kind has a constructor");
        assert_eq!(made.rtti, tag);
        assert_eq!(made.type_byte, type_value, "the constructed type number");
        assert_eq!(made.house, HousesType_HOUSE_USSR);
        assert_eq!(made.strength, 300, "the strength is overwritten");
        assert_eq!(made.unlimbo_calls, 1, "placed exactly once");
        assert_eq!(made.last_unlimbo, 0x0580_0380, "Cell_Coord(643)");
        assert_eq!(scenario(), 1, "the flag survives for non-infantry kinds");
    }
}

/// The infantry branch is the only one that clears `ScenarioInit` while the
/// object is placed, and it restores the loader's value afterwards.
#[test]
fn create_clears_the_scenario_flag_only_for_infantry() {
    let _serial = serial();
    let infantry =
        Carryover::from_record(RTTIType_RTTI_INFANTRY, 3, 1, 100, HousesType_HOUSE_SPAIN);
    reset();
    set_scenario(1);
    assert_eq!(infantry.create(), false);
    let made = created();
    assert!(made.exists);
    assert_eq!(
        made.unlimbo_scenario, 0,
        "ScenarioInit is cleared for the infantry's Unlimbo"
    );
    assert_eq!(scenario(), 1, "and restored afterwards");

    // The shipped save is `bool oldscen = ScenarioInit`; the restore writes
    // the bool, so a loader value of 7 comes back as 1, not 7.
    let infantry =
        Carryover::from_record(RTTIType_RTTI_INFANTRY, 3, 1, 100, HousesType_HOUSE_SPAIN);
    reset();
    set_scenario(7);
    assert_eq!(infantry.create(), false);
    assert_eq!(scenario(), 1, "the bool save truncates a nonzero value");

    for rtti in [
        RTTIType_RTTI_UNIT,
        RTTIType_RTTI_BUILDING,
        RTTIType_RTTI_VESSEL,
    ] {
        let carry = Carryover::from_record(rtti, 1, 1, 100, HousesType_HOUSE_SPAIN);
        reset();
        set_scenario(1);
        assert_eq!(carry.create(), false);
        assert_eq!(
            created().unlimbo_scenario,
            1,
            "only infantry touches the loader's flag"
        );
        assert_eq!(scenario(), 1);
    }
}

/// A tag with no constructor builds nothing, places nothing, and leaves the
/// loader's flag alone.
#[test]
fn create_with_an_unknown_kind_places_nothing() {
    let _serial = serial();
    for rtti in [
        RTTIType_RTTI_NONE,
        RTTIType_RTTI_BULLET,
        RTTIType_RTTI_HOUSE,
        RTTIType_RTTI_COUNT,
    ] {
        let carry = Carryover::from_record(rtti, 0, 0, 0, HousesType_HOUSE_NONE);
        reset();
        set_scenario(7);
        assert_eq!(carry.create(), false);
        assert!(!created().exists, "no object was constructed");
        assert_eq!(scenario(), 7, "the flag is untouched");
    }
}

/// The flattened `LinkClass` prefix and the five shipped members, with the
/// shipped widths: a one-byte tag and type number, a two-byte cell, a 32-bit
/// strength and a one-byte house.
#[test]
fn the_flattened_layout_is_the_shipped_widths() {
    use std::mem::{offset_of, size_of};
    assert_eq!(size_of::<RTTIType>(), 1);
    assert_eq!(size_of::<HousesType>(), 1);
    assert_eq!(size_of::<anon_3>(), 1, "four one-byte type numbers");
    assert_eq!(
        offset_of!(CarryoverClass, Next),
        0,
        "the base prefix is first"
    );
    assert_eq!(offset_of!(CarryoverClass, Prev), 8);
    assert_eq!(offset_of!(CarryoverClass, RTTI), 16);
    assert_eq!(offset_of!(CarryoverClass, Type), 17);
    assert_eq!(offset_of!(CarryoverClass, Cell), 18);
    assert_eq!(offset_of!(CarryoverClass, Strength), 20);
    assert_eq!(offset_of!(CarryoverClass, House), 24);
    assert_eq!(size_of::<CarryoverClass>(), 32);
    assert_eq!(size_of::<TechnoClass>(), 20, "the flattened object prefix");
    assert_eq!(
        size_of::<UnitClass>(),
        32,
        "TechnoClass plus the type-table pointer"
    );
}
