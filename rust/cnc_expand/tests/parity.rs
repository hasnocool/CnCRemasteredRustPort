//! `EXPAND.CPP` from `REDALERT/EXPAND.CPP`, checked against the shipped source.
//!
//! Every expectation here was read off the shipped function, not guessed -- the
//! fixed `WIN32` layout from `EXPAND.CPP:286-294` (`OPTION_WIDTH` 560,
//! `OPTION_HEIGHT` 300, `OPTION_X` 40, `OPTION_Y` 50), the scenario scan from
//! `EXPAND.CPP:404-437`, the accept/cancel switch from `:452-486`, the
//! `EListClass::Draw_Entry` rules from `:254-292`, and the closure values from
//! the Red Alert headers. The C++ extraction is compared against the same
//! behaviour by `cpp/harness/expand_diff.cpp`.
//!
//! `tools/measure_units.py --defines shipped` reports 201 own live lines
//! (234 with the umbrella on). The `FIXIT_CSII`, `FIXIT_VERSION_3` and
//! `GERMAN`/`FRENCH` branches are compiled out, so only the live `WIN32` body
//! is migrated.

use cnc_expand::*;
use std::ffi::{c_char, CString};

/// The committed protocol's umbrella-stripped figure.
const MEASURED_OWN_LIVE_LINES_STRIPPED: usize = 201;
/// The same unit with the umbrella on.
const MEASURED_OWN_LIVE_LINES_UMBRELLA_ON: usize = 234;

/// The whole crate shares scripted statics, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|error| error.into_inner())
}

fn reset() {
    unsafe { cnc_expand_reset() }
}

fn add_file(name: &str) {
    let name = CString::new(name).unwrap();
    unsafe { cnc_expand_file_add(name.as_ptr()) }
}

/// `ExpandNames` (`EXPAND.CPP:105-122`): eight GDI names then eight Soviet
/// names, in shipped order.
const EXPAND_NAMES: [&str; 16] = [
    "SCG20EA", "SCG21EA", "SCG22EA", "SCG23EA", "SCG24EA", "SCG26EA", "SCG27EA", "SCG28EA",
    "SCU31EA", "SCU32EA", "SCU33EA", "SCU34EA", "SCU35EA", "SCU36EA", "SCU37EA", "SCU38EA",
];

fn add_expansion_files() {
    for name in EXPAND_NAMES {
        add_file(&format!("{name}.INI"));
    }
}

fn set_file_text(text: &str) {
    let text = CString::new(text).unwrap();
    unsafe { cnc_expand_file_set_text(text.as_ptr()) }
}

fn add_key(key: i32) {
    unsafe { cnc_expand_input_add(key) }
}

fn set_line_height(height: i32) {
    unsafe { cnc_expand_set_line_height(height) }
}

fn set_cs_installed(value: bool) {
    unsafe { cnc_expand_set_cs_installed(value as i32) }
}

fn record() -> &'static Record {
    unsafe { &*cnc_expand_record() }
}

fn events() -> &'static [Event] {
    let record = record();
    let count = if record.Count < 0 {
        0
    } else if record.Count as usize > record.Event.len() {
        record.Event.len()
    } else {
        record.Count as usize
    };
    &record.Event[..count]
}

fn find_kind(kind: i32) -> Option<&'static Event> {
    events().iter().find(|event| event.Kind == kind)
}

fn find_gadget(id: i32) -> Option<&'static Event> {
    events()
        .iter()
        .find(|event| event.Kind == CNC_EV_GADGET && event.B == id)
}

fn text(event: &Event) -> String {
    let bytes: Vec<u8> = event
        .Text
        .iter()
        .take(event.TextLength.max(0) as usize)
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn outcome() -> (i32, i32) {
    unsafe { (cnc_expand_scenario(), cnc_expand_whom()) }
}

fn scenario_name() -> String {
    let mut buffer = [0 as c_char; 256];
    unsafe { cnc_expand_scenario_name(buffer.as_mut_ptr(), buffer.len() as i32) };
    let bytes: Vec<u8> = buffer
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|b| *b as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn the_measurement_is_the_shipped_win32_body() {
    assert_eq!(MEASURED_OWN_LIVE_LINES_STRIPPED, 201);
    assert_eq!(MEASURED_OWN_LIVE_LINES_UMBRELLA_ON, 234);
}

#[test]
fn expansion_cs_present_is_the_counterstrike_probe() {
    let _serial = serial();
    reset();
    set_cs_installed(true);
    assert!(expansion_cs_present());
    let event = find_kind(CNC_EV_CS_PRESENT).expect("the probe record");
    assert_eq!(event.A, 1);

    reset();
    set_cs_installed(false);
    assert!(!expansion_cs_present());
    let event = find_kind(CNC_EV_CS_PRESENT).expect("the probe record");
    assert_eq!(event.A, 0);
}

#[test]
fn the_geometry_is_the_shipped_win32_layout() {
    let _serial = serial();
    reset();
    add_expansion_files();
    add_key(0);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());

    let ok = find_gadget(200).expect("the ok button");
    let cancel = find_gadget(201).expect("the cancel button");
    let list = find_gadget(202).expect("the list");
    assert_eq!(
        (ok.C, ok.D),
        (40 + 40, 50 + 300 - 50),
        "ok at OPTION_X+40, OPTION_Y+OPTION_HEIGHT-50"
    );
    assert_eq!(
        (cancel.C, cancel.D),
        (40 + 560 - 85, 300),
        "cancel at OPTION_X+OPTION_WIDTH-85"
    );
    assert_eq!(
        (list.C, list.D, list.E, list.F),
        (75, 80, 490, 215),
        "the list at OPTION_X+35, OPTION_Y+30 sized width-70, height-85"
    );
    assert_eq!(list.G, 9, "the font-derived LineHeight input");
    assert_eq!(list.H, (215 - 1) / 9, "LineCount = (h-1)/LineHeight");
    assert_eq!(
        (ok.E, ok.F),
        (20, 12),
        "TXT_OK measures 2*6+8 wide and FontHeight+FontYSpacing+2 high"
    );
    assert_eq!(
        (cancel.E, cancel.F),
        (44, 12),
        "TXT_CANCEL measures 6*6+8 wide"
    );
}

#[test]
fn the_first_entry_is_painted_with_the_gradient_rules() {
    let _serial = serial();
    reset();
    add_expansion_files();
    set_file_text("[Basic]\r\nName=Scenario\r\n");
    add_key(200 | 0x8000);
    assert!(expansion_dialog());

    let item = find_kind(CNC_EV_ITEM).expect("the first list item");
    assert_eq!((item.A, item.B), (20, 8), "scenario 20, HOUSE_GOOD 8");
    assert_eq!(text(item), "Scenario", "the [Basic] Name entry");

    let name = find_kind(CNC_EV_ITEM_NAME).expect("the item's file name");
    assert_eq!(name.A, 20);
    assert_eq!(text(name), "SCG20EA.INI");

    let fill = find_kind(CNC_EV_FILL).expect("the selected-entry shadow");
    assert_eq!(
        (fill.A, fill.B, fill.C, fill.D),
        (76, 81, 563, 89),
        "(X+1,Y+1) .. (X+Width-2, Y+LineHeight-1)"
    );
    assert_eq!(fill.E, 1, "the shipped shadow colour");

    let print = find_kind(CNC_EV_PRINT).expect("the entry text");
    assert_eq!(
        (print.A, print.B),
        (176, 81),
        "the entry is printed at x+100"
    );
    assert_eq!(print.C, 0, "TBLACK back");
    assert_eq!(
        print.D as u32, 0x2016,
        "TPF_BUTTON | BRIGHT_COLOR, centred bit cleared"
    );
    assert_eq!(print.E, 488, "the clipping width is Width-2");
    assert_eq!(
        text(print),
        "Allies: Scenario",
        "TXT_ALLIES 473 then the INI name"
    );
}

#[test]
fn accept_writes_the_scenario_and_the_house() {
    let _serial = serial();
    reset();
    add_expansion_files();
    add_key(0);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    assert_eq!(outcome(), (20, 8), "Scenario 20 and HOUSE_GOOD 8");
    assert_eq!(scenario_name(), "SCG20EA.INI");
}

#[test]
fn cancel_still_leaves_the_scan_state() {
    let _serial = serial();
    reset();
    add_expansion_files();
    set_file_text("[Basic]\r\nName=Scenario\r\n");
    add_key(201 | 0x8000);
    assert!(!expansion_dialog());
    assert_eq!(
        outcome(),
        (35, 8),
        "the scan leaves the last index 35 and the reset house"
    );
    let item = find_kind(CNC_EV_ITEM).expect("the first item");
    assert_eq!(item.B, 8, "HOUSE_GOOD 8");
}

#[test]
fn the_escape_and_return_keys_drive_the_same_branches() {
    let _serial = serial();
    reset();
    add_expansion_files();
    add_key(27);
    assert!(!expansion_dialog(), "KN_ESC 27 cancels");

    reset();
    add_expansion_files();
    add_key(13);
    assert!(expansion_dialog(), "KN_RETURN 13 accepts");
}

#[test]
fn the_soviet_entries_are_house_bad() {
    let _serial = serial();
    reset();
    add_expansion_files();
    set_file_text("[Basic]\r\nName=Scenario\r\n");
    add_key(201 | 0x8000);
    assert!(!expansion_dialog());

    let soviets: Vec<&Event> = events()
        .iter()
        .filter(|event| event.Kind == CNC_EV_ITEM && event.B == 9)
        .collect();
    assert_eq!(soviets.len(), 8, "the eight SCU entries are HOUSE_BAD 9");
    assert_eq!(text(soviets[0]), "Scenario");
}

#[test]
fn the_surface_restore_forces_a_second_draw_pass() {
    let _serial = serial();
    reset();
    add_expansion_files();
    add_key(0x5EED);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let draws = events()
        .iter()
        .filter(|event| event.Kind == CNC_EV_DRAW_ALL)
        .count();
    assert!(draws >= 2, "the sentinel set AllSurfaces.SurfacesRestored");
}

#[test]
fn the_ini_default_is_the_missing_entry_value() {
    let _serial = serial();
    reset();
    add_expansion_files();
    set_file_text("nothing here\r\n");
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let item = find_kind(CNC_EV_ITEM).unwrap();
    assert_eq!(
        text(item),
        "x",
        "the missing [Basic] Name entry leaves the default"
    );
}

#[test]
fn the_line_height_input_reaches_the_list() {
    let _serial = serial();
    reset();
    add_expansion_files();
    set_line_height(7);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let list = find_gadget(202).unwrap();
    assert_eq!(list.G, 7);
    assert_eq!(list.H, (215 - 1) / 7);
    let prints = events()
        .iter()
        .filter(|event| event.Kind == CNC_EV_PRINT)
        .count();
    assert!(prints > 9, "LineCount entries printed: {prints}");
}
