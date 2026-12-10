//! `REDALERT/ODATA.CPP`, checked against the shipped source.
//!
//! Every expectation is read off the shipped table and bodies: the twenty-five
//! constructor calls at `ODATA.CPP:48-300`, `Init_Heap` at `:320-390`,
//! `From_Name` at `:700-715`, `Init` at `:880-915`, `Occupy_List` at
//! `:718-723`, `Radar_Icon` at `:740-748`, the factories at `:770-794` and
//! `Draw_It` at `:855-870`, and compared against the C++ extraction by
//! `cpp/harness/odata_diff.cpp`.

use cnc_odata::*;
use std::ffi::{c_char, CStr};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe { cnc_odata_record_reset() }
}

fn record() -> &'static CNC_Overlay_Record {
    unsafe { &*cnc_odata_record_get() }
}

fn text(ptr: *const c_char) -> &'static str {
    unsafe { CStr::from_ptr(ptr).to_str().unwrap() }
}

fn retrieve(index: usize) -> &'static str {
    text(record().RetrieveNames[index].as_ptr())
}

/// The heap holds the shipped twenty-five rows, in `OverlayType` order.
#[test]
fn the_heap_is_the_shipped_twenty_five_rows() {
    let _serial = serial();
    assert_eq!(OverlayType_OVERLAY_COUNT, 25);

    let sandbag = as_reference(OverlayType_OVERLAY_SANDBAG_WALL as i32);
    assert_eq!(text(sandbag.IniName.as_ptr()), "SBAG");
    assert_eq!(sandbag.ID, 0);
    assert_eq!(sandbag.FullName, 132);
    assert_eq!(sandbag.RTTI, RTTIType_RTTI_OVERLAYTYPE);
    assert_eq!(sandbag.Type, OverlayType_OVERLAY_SANDBAG_WALL);
    assert_eq!(sandbag.Land, LandType_LAND_WALL);
    assert_eq!(sandbag.DamageLevels, 1);
    assert_eq!(sandbag.DamagePoints, 20);
    assert!(sandbag.IsWall != 0);
    assert!(sandbag.IsLegalTarget != 0);
    assert!(sandbag.IsCrushable != 0);
    assert!(sandbag.IsStealthy != 0);
    assert!(sandbag.IsInsignificant != 0);
    assert!(sandbag.IsSelectable == 0);
    assert!(sandbag.IsImmune == 0);
    assert!(sandbag.IsSentient == 0);
    assert!(sandbag.IsFootprint == 0);
    assert_eq!(sandbag.Armor, ArmorType_ARMOR_NONE);

    let gold1 = as_reference(OverlayType_OVERLAY_GOLD1 as i32);
    assert_eq!(text(gold1.IniName.as_ptr()), "GOLD01");
    assert_eq!(gold1.ID, 5);
    assert_eq!(gold1.FullName, 460);
    assert_eq!(gold1.Land, LandType_LAND_TIBERIUM);
    assert!(gold1.IsTiberium != 0);
    assert!(gold1.IsTheater != 0);

    let water = as_reference(OverlayType_OVERLAY_WATER_CRATE as i32);
    assert_eq!(text(water.IniName.as_ptr()), "WWCRATE");
    assert_eq!(water.ID, 24);
    assert_eq!(water.FullName, 177);
    assert_eq!(water.Land, LandType_LAND_WATER);
    assert!(water.IsCrate != 0);
}

/// `From_Name` is case-insensitive; null and unknown are `OVERLAY_NONE`.
#[test]
fn from_name_is_case_insensitive() {
    let _serial = serial();
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"SBAG\0").unwrap()),
        OverlayType_OVERLAY_SANDBAG_WALL as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"sbag\0").unwrap()),
        OverlayType_OVERLAY_SANDBAG_WALL as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"FENC\0").unwrap()),
        OverlayType_OVERLAY_FENCE as i32
    );
    assert_eq!(
        from_name(CStr::from_bytes_with_nul(b"nope\0").unwrap()),
        OverlayType_OVERLAY_NONE as i32
    );
    unsafe {
        assert_eq!(
            cnc_odata_from_name(std::ptr::null()),
            OverlayType_OVERLAY_NONE as i32
        );
    }
}

/// `Init` builds every name in table order, using the theatre suffix for the
/// theatre-specific rows and `.SHP` otherwise (`ODATA.CPP:880-915`).
#[test]
fn init_builds_the_shipped_names() {
    let _serial = serial();
    set_last_theater(TheaterType_THEATER_NONE as i32);
    reset();
    init(TheaterType_THEATER_TEMPERATE as i32);
    assert_eq!(record().RetrieveCalls, 25);
    assert_eq!(retrieve(0), "SBAG.SHP");
    assert_eq!(retrieve(1), "CYCL.SHP");
    assert_eq!(retrieve(5), "GOLD01TEM");
    assert_eq!(retrieve(12), "GEM04TEM");
    assert_eq!(retrieve(13), "V12TEM");
    assert_eq!(retrieve(19), "V18TEM");
    assert_eq!(retrieve(20), "FPLS.SHP");
    assert_eq!(retrieve(21), "WCRATE.SHP");
    assert_eq!(retrieve(22), "SCRATE.SHP");
    assert_eq!(retrieve(23), "FENC.SHP");
    assert_eq!(retrieve(24), "WWCRATE.SHP");
    assert_eq!(record().RadarIconCalls, 25);

    set_last_theater(TheaterType_THEATER_NONE as i32);
    reset();
    init(TheaterType_THEATER_SNOW as i32);
    assert_eq!(retrieve(5), "GOLD01SNO");
    assert_eq!(retrieve(24), "WWCRATE.SHP");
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
/// arguments (`ODATA.CPP:770-794`).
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
    let object = create_one_of(OverlayType_OVERLAY_GOLD1 as i32);
    assert!(!object.is_null());
    assert_eq!(record().OverlayConstructed, 1);
    assert_eq!(record().OverlayType, OverlayType_OVERLAY_GOLD1 as i32);
    assert_eq!(record().OverlayCell, -1);
}

/// `Draw_It` forwards the image pointer, frame, cell-centred coordinates, the
/// three shipped flags, and toggles `IsTheaterShape` (`ODATA.CPP:855-870`).
#[test]
fn draw_it_forwards_the_shipped_arguments() {
    let _serial = serial();
    set_map(100, 200);
    set_image_data(
        OverlayType_OVERLAY_GOLD1 as i32,
        0x1234usize as *mut std::ffi::c_void,
    );
    reset();
    draw_it(OverlayType_OVERLAY_GOLD1 as i32, 10, 20, 7);
    assert_eq!(record().DrawCalls, 1);
    assert_eq!(record().DrawShape, 0x1234);
    assert_eq!(record().DrawFrame, 7);
    assert_eq!(record().DrawX, 122);
    assert_eq!(record().DrawY, 232);
    assert_eq!(record().DrawFlags, 0x1030);
}

/// `Radar_Icon` is `Get_Radar_Data() + data*9 + 2`, or null when the data is
/// null (`ODATA.CPP:740-748`).
#[test]
fn radar_icon_is_the_shipped_arithmetic() {
    let _serial = serial();
    set_radar_icon(
        OverlayType_OVERLAY_SANDBAG_WALL as i32,
        0x2000usize as *mut std::ffi::c_void,
    );
    let icon = radar_icon(OverlayType_OVERLAY_SANDBAG_WALL as i32, 3);
    assert_eq!(icon as usize, 0x2000 + 3 * 9 + 2);

    set_radar_icon(
        OverlayType_OVERLAY_SANDBAG_WALL as i32,
        std::ptr::null_mut(),
    );
    assert!(radar_icon(OverlayType_OVERLAY_SANDBAG_WALL as i32, 3).is_null());
    one_time();
    init_heap();
}
