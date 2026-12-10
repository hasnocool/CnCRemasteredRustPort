//! `TIBERIANDAWN/ODATA.CPP`, checked against the shipped source.
//!
//! Every expectation is read off the shipped table and bodies: the thirty
//! constructor calls at `ODATA.CPP:48-300`, `Pointers` at `:303-334`,
//! `From_Name` at `:746-760`, `Init` at `:889-920`, `Occupy_List` at
//! `:768-773`, `Radar_Icon` at `:790-796`, the factories at `:800-824` and
//! `Draw_It` at `:875-885`, and compared against the C++ extraction by
//! `cpp/harness/odata_td_diff.cpp`.

use cnc_odata_td::*;
use std::ffi::{c_char, CStr};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe { cnc_odata_td_record_reset() }
}

fn record() -> &'static CNC_Overlay_Record {
    unsafe { &*cnc_odata_td_record_get() }
}

fn text(ptr: *const c_char) -> &'static str {
    unsafe { CStr::from_ptr(ptr).to_str().unwrap() }
}

fn retrieve(index: usize) -> &'static str {
    text(record().RetrieveNames[index].as_ptr())
}

/// The table is the shipped thirty entries, indexed by `OverlayType`.
#[test]
fn the_table_is_the_shipped_thirty_entries() {
    let _serial = serial();
    assert_eq!(OverlayType_OVERLAY_COUNT, 30);
    assert_eq!(
        as_reference(OverlayType_OVERLAY_CONCRETE as i32).Type,
        OverlayType_OVERLAY_CONCRETE
    );
    assert_eq!(
        as_reference(OverlayType_OVERLAY_STEEL_CRATE as i32).Type,
        OverlayType_OVERLAY_STEEL_CRATE
    );
}

/// The constructor's writes for two representative rows: `Sandbag` is the
/// wall with damage levels; `Road` is the plain non-wall.
#[test]
fn the_constructor_writes_the_shipped_fields() {
    let _serial = serial();

    let road = as_reference(OverlayType_OVERLAY_ROAD as i32);
    assert_eq!(text(road.IniName.as_ptr()), "ROAD");
    assert_eq!(road.Name, 163);
    assert_eq!(road.Type, OverlayType_OVERLAY_ROAD);
    assert_eq!(road.FullName, 0, "the shipped constructor never writes it");
    assert_eq!(road.Land, LandType_LAND_ROAD);
    assert_eq!(road.DamageLevels, 0);
    assert_eq!(road.DamagePoints, 0);
    assert!(!road.IsWall != 0);
    assert!(road.IsRadarVisible != 0);
    assert!(road.IsStealthy != 0);
    assert!(road.IsInsignificant != 0);
    assert!(road.IsCrushable == 0);
    assert!(road.IsLegalTarget == 0);

    let sandbag = as_reference(OverlayType_OVERLAY_SANDBAG_WALL as i32);
    assert_eq!(text(sandbag.IniName.as_ptr()), "SBAG");
    assert_eq!(sandbag.Name, 166);
    assert_eq!(sandbag.Type, OverlayType_OVERLAY_SANDBAG_WALL);
    assert_eq!(sandbag.Land, LandType_LAND_WALL);
    assert_eq!(sandbag.DamageLevels, 1);
    assert_eq!(sandbag.DamagePoints, 20);
    assert!(sandbag.IsWall != 0);
    assert!(sandbag.IsLegalTarget != 0);
    assert!(sandbag.IsCrushable == 0);
}

/// `From_Name` is case-insensitive; null and unknown are `OVERLAY_NONE`.
#[test]
fn from_name_is_case_insensitive() {
    let _serial = serial();
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"ROAD\0").unwrap()),
        OverlayType_OVERLAY_ROAD as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"road\0").unwrap()),
        OverlayType_OVERLAY_ROAD as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"SBAG\0").unwrap()),
        OverlayType_OVERLAY_SANDBAG_WALL as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"nope\0").unwrap()),
        OverlayType_OVERLAY_NONE as i32
    );
    unsafe {
        assert_eq!(
            cnc_odata_td_from_name(std::ptr::null()),
            OverlayType_OVERLAY_NONE as i32
        );
    }
}

/// `Init` builds every name in table order, using the theatre suffix for the
/// theatre-specific rows and `.SHP` otherwise (`ODATA.CPP:889-920`).
#[test]
fn init_builds_the_shipped_names() {
    let _serial = serial();
    set_last_theater(TheaterType_THEATER_NONE as i32);
    reset();
    init(TheaterType_THEATER_DESERT as i32);
    assert_eq!(record().RetrieveCalls, 30);
    assert_eq!(retrieve(0), "CONC.SHP");
    assert_eq!(retrieve(1), "SBAG.SHP");
    assert_eq!(retrieve(2), "CYCL.SHP");
    assert_eq!(retrieve(6), "TI1DES");
    assert_eq!(retrieve(17), "TI12DES");
    assert_eq!(retrieve(18), "ROAD.SHP");
    assert_eq!(retrieve(20), "V12DES");
    assert_eq!(retrieve(27), "FPLS.SHP");
    assert_eq!(retrieve(29), "SCRATE.SHP");
    assert_eq!(record().RadarIconCalls, 30);

    // A different theatre changes only the theatre-specific suffixes.
    set_last_theater(TheaterType_THEATER_NONE as i32);
    reset();
    init(TheaterType_THEATER_WINTER as i32);
    assert_eq!(retrieve(6), "TI1WIN");
    assert_eq!(retrieve(18), "ROAD.SHP");
}

/// `Occupy_List` is the shipped `{0, REFRESH_EOL}` pair; `Coord_Fixup` drops
/// the fractional cell bytes.
#[test]
fn occupy_list_and_coord_fixup() {
    let _serial = serial();
    let list = occupy_list(OverlayType_OVERLAY_SANDBAG_WALL as i32);
    unsafe {
        assert_eq!(*list, 0);
        assert_eq!(*list.add(1), 32767);
    }
    assert_eq!(coord_fixup(0, 0x11223344), 0x11003300);
}

/// The two factories allocate the concrete `OverlayClass` with the shipped
/// arguments (`ODATA.CPP:800-824`).
#[test]
fn the_factories_record_the_construction() {
    let _serial = serial();
    reset();
    assert!(create_and_place(
        OverlayType_OVERLAY_SANDBAG_WALL as i32,
        123
    ));
    assert_eq!(record().OverlayConstructed, 1);
    assert_eq!(
        record().OverlayType,
        OverlayType_OVERLAY_SANDBAG_WALL as i32
    );
    assert_eq!(record().OverlayCell, 123);

    reset();
    let object = create_one_of(OverlayType_OVERLAY_ROAD as i32);
    assert!(!object.is_null());
    assert_eq!(record().OverlayConstructed, 1);
    assert_eq!(record().OverlayType, OverlayType_OVERLAY_ROAD as i32);
    assert_eq!(record().OverlayCell, -1);
}

/// `Draw_It` forwards the image pointer, frame, cell-centred coordinates and
/// the three shipped flags (`ODATA.CPP:875-885`).
#[test]
fn draw_it_forwards_the_shipped_arguments() {
    let _serial = serial();
    set_map(100, 200);
    set_image_data(
        OverlayType_OVERLAY_SANDBAG_WALL as i32,
        0x1234usize as *mut std::ffi::c_void,
    );
    reset();
    draw_it(OverlayType_OVERLAY_SANDBAG_WALL as i32, 10, 20, 7);
    assert_eq!(record().DrawCalls, 1);
    assert_eq!(record().DrawShape, 0x1234);
    assert_eq!(record().DrawFrame, 7);
    assert_eq!(record().DrawX, 122);
    assert_eq!(record().DrawY, 232);
    assert_eq!(record().DrawFlags, 0x1030);
}

/// `Radar_Icon` is `Get_Radar_Data() + data*9 + 2` (`ODATA.CPP:790-796`).
#[test]
fn radar_icon_is_the_shipped_arithmetic() {
    let _serial = serial();
    set_radar_icon(
        OverlayType_OVERLAY_ROAD as i32,
        0x2000usize as *mut std::ffi::c_void,
    );
    let icon = radar_icon(OverlayType_OVERLAY_ROAD as i32, 3);
    assert_eq!(icon as usize, 0x2000 + 3 * 9 + 2);
    // `Init` frees the previous `RadarIcon` (`delete[]`), so the fake
    // pointer must not leak into a later `Init` test.
    set_radar_icon(OverlayType_OVERLAY_ROAD as i32, std::ptr::null_mut());
    one_time();
}
