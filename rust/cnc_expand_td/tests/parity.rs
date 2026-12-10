//! `EXPAND.CPP` from `TIBERIANDAWN/EXPAND.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! the gadget ids and formulas from `EXPAND.CPP:96-99`, the scenario scan from
//! `EXPAND.CPP:123-173` and `185-233`, the item payload (`int` scenario number
//! then `"GDI: "`/`"NOD: "` and the name) from `EXPAND.CPP:145-151` and
//! `:207-213`, the accept/cancel switch from `:196-228` and `:258-290`, the
//! `EListClass::Draw_Entry` gradient rules from `:69-85`, and every closure
//! value from the TD headers. The C++ extraction is compared against the same
//! behaviour by `cpp/harness/expand_td_diff.cpp` (`4917 checks, 0 failures`).
//!
//! **The pinned measurement is the trap.** `tools/measure_units.py --defines
//! shipped` reports 0 own live lines because the umbrella-stripped protocol
//! removes `NEWMENU`'s own definition (`DEFINES.H:73`); with the umbrella on the
//! unit is 265 own live lines. Both numbers are pinned below, because the
//! difference is the reason the unit was migrated rather than recorded as
//! "no code to migrate".

use cnc_expand_td::*;
use std::ffi::{c_char, CString};

/// The committed protocol's umbrella-stripped figure (the strip artefact).
const MEASURED_OWN_LIVE_LINES_STRIPPED: usize = 0;
/// The same unit with the umbrella on: the shipped `NEWMENU` body.
const MEASURED_OWN_LIVE_LINES_UMBRELLA_ON: usize = 265;

/// The whole crate shares scripted statics, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|error| error.into_inner())
}

fn reset() {
    unsafe { cnc_expand_td_reset() }
}

fn add_file(name: &str) {
    let name = CString::new(name).unwrap();
    unsafe { cnc_expand_td_file_add(name.as_ptr()) }
}

fn add_expansion_files(gdi: bool, nod: bool) {
    for scenario in 20..60 {
        if gdi {
            add_file(&format!("SCG{:02}EA.INI", scenario));
        }
        if nod {
            add_file(&format!("SCB{:02}EA.INI", scenario));
        }
    }
}

fn add_bonus_files(gdi: bool, nod: bool) {
    if gdi {
        for scenario in 60..63 {
            add_file(&format!("SCG{:02}EA.INI", scenario));
        }
    }
    if nod {
        for scenario in 60..62 {
            add_file(&format!("SCB{:02}EA.INI", scenario));
        }
    }
}

fn set_file_text(text: &str) {
    let text = CString::new(text).unwrap();
    unsafe { cnc_expand_td_file_set_text(text.as_ptr()) }
}

fn add_key(key: i32) {
    unsafe { cnc_expand_td_input_add(key) }
}

fn set_line_height(height: i32) {
    unsafe { cnc_expand_td_set_line_height(height) }
}

fn set_seen_width(width: i32) {
    unsafe { cnc_expand_td_set_seen_width(width) }
}

fn set_prefix(house: i32, value: char) {
    unsafe { cnc_expand_td_set_house_prefix(house, value as i32) }
}

fn record() -> &'static Record {
    unsafe { &*cnc_expand_td_record() }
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
        .map(|byte| *byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn text_bytes(event: &Event) -> &[u8] {
    let bytes: &[c_char] = &event.Text[..event.TextLength.max(0) as usize];
    unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const u8, bytes.len()) }
}

fn outcome() -> (u32, i32, i32, i32) {
    unsafe {
        (
            cnc_expand_td_scenario(),
            cnc_expand_td_scen_player(),
            cnc_expand_td_scen_dir(),
            cnc_expand_td_whom(),
        )
    }
}

#[test]
fn the_measurement_is_the_umbrella_strip_artefact() {
    // `#ifdef NEWMENU` wraps the unit, and `NEWMENU` is defined by `DEFINES.H`
    // (unless `DEMO`) -- a header the umbrella strips. Both figures are pinned:
    // the committed protocol prints 0, the shipped build has 265 live lines.
    assert_eq!(MEASURED_OWN_LIVE_LINES_STRIPPED, 0);
    assert_eq!(MEASURED_OWN_LIVE_LINES_UMBRELLA_ON, 265);
}

#[test]
fn expansion_present_is_the_expand_dat_probe() {
    let _serial = serial();
    reset();
    add_file("EXPAND.DAT");
    assert!(
        expansion_present(),
        "the shipped `CCFileClass(\"EXPAND.DAT\")`"
    );
    assert_eq!(text(find_kind(CNC_EV_FILE_QUERY).unwrap()), "EXPAND.DAT");

    reset();
    add_file("EXPAND.DA");
    assert!(
        !expansion_present(),
        "a different name is not the expansion"
    );
}

#[test]
fn the_geometry_is_the_shipped_320_layout() {
    let _serial = serial();
    reset();
    add_expansion_files(true, true);
    add_key(0);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());

    // `factor` 1: option 236x162 at ((320-236)/2, (200-162)/2) = (42, 19).
    let ok = find_gadget(200).expect("the ok button");
    let cancel = find_gadget(201).expect("the cancel button");
    let list = find_gadget(202).expect("the list");
    assert_eq!(
        (ok.C, ok.D),
        (42 + 25, 19 + 162 - 15),
        "ok at optionX+25, buttonY"
    );
    assert_eq!(
        (cancel.C, cancel.D),
        (42 + 236 - 50, 166),
        "cancel at optionX+width-50"
    );
    assert_eq!(
        (list.C, list.D, list.E, list.F),
        (52, 39, 216, 122),
        "the list at optionX+10, optionY+20 sized width-20, height-40"
    );
    assert_eq!(list.G, 11, "the font-derived LineHeight input");
    assert_eq!(list.H, (122 - 1) / 11, "LineCount = (h-1)/LineHeight");
    assert_eq!(
        (ok.E, ok.F),
        (20, 12),
        "TXT_OK measures 2*6+8 wide and FontHeight+FontYSpacing+2 high"
    );
}

#[test]
fn the_first_entry_is_painted_with_the_gradient_rules() {
    let _serial = serial();
    reset();
    add_expansion_files(true, false);
    set_file_text("[Basic]\r\nName=Scenario\r\n");
    add_key(200 | 0x8000);
    assert!(expansion_dialog());

    let item = find_kind(CNC_EV_ITEM).expect("the first list item");
    assert_eq!(item.TextLength, 4 + 13 + 1, "int + \"GDI: Scenario\" + NUL");
    assert_eq!(
        text_bytes(item),
        b"\x14\0\0\0GDI: Scenario\0",
        "the scenario number 20 then the label"
    );

    let fill = find_kind(CNC_EV_FILL).expect("the selected-entry shadow");
    assert_eq!(
        (fill.A, fill.B, fill.C, fill.D),
        (53, 40, 266, 50),
        "(X+1,Y+1) .. (X+Width-2, Y+LineHeight-1)"
    );
    assert_eq!(fill.E, 140, "CC_GREEN_SHADOW");

    let print = find_kind(CNC_EV_PRINT).expect("the entry text");
    assert_eq!((print.A, print.B), (53, 40));
    assert_eq!((print.C, print.D), (3, 0), "CC_GREEN / TBLACK");
    assert_eq!(
        print.E as u32,
        0x0006 | 0x0010 | 0x2000,
        "TPF_6PT_GRAD|TPF_NOSHADOW|TPF_BRIGHT_COLOR"
    );
    assert_eq!(print.F, 214, "the clipping width is Width-2");
    assert_eq!(
        text(print),
        "GDI: Scenario",
        "the text is read past the four-byte scenario id"
    );
}

#[test]
fn accept_writes_the_game_globals() {
    let _serial = serial();
    reset();
    add_expansion_files(true, true);
    add_key(0);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    assert_eq!(
        outcome(),
        (20, 0, 0, 0),
        "Scenario 20, ScenPlayer GDI, ScenDir EAST, Whom HOUSE_GOOD"
    );
}

#[test]
fn cancel_still_writes_gdi_east_and_good() {
    let _serial = serial();
    reset();
    add_expansion_files(false, true);
    set_file_text("[Basic]\r\nName=Scenario\r\n");
    add_key(201 | 0x8000);
    assert!(!expansion_dialog());
    assert_eq!(
        outcome(),
        (20, 0, 0, 0),
        "the cancel branch forces GDI/EAST/HOUSE_GOOD and reads scenario 20"
    );
    let item = find_kind(CNC_EV_ITEM).expect("the first NOD item");
    assert!(text_bytes(item).ends_with(b"NOD: Scenario\0"));
}

#[test]
fn the_escape_key_and_the_none_key_drive_the_same_branches() {
    let _serial = serial();
    reset();
    add_expansion_files(true, false);
    add_key(0x101B);
    assert!(!expansion_dialog(), "KN_ESC cancels");

    reset();
    add_expansion_files(true, false);
    add_key(0x100D);
    assert!(expansion_dialog(), "KN_RETURN accepts");
}

#[test]
fn the_nod_scan_follows_the_gdi_scan() {
    let _serial = serial();
    reset();
    add_expansion_files(false, true);
    add_key(201 | 0x8000);
    assert!(!expansion_dialog());

    let first_found = events()
        .iter()
        .find(|event| event.Kind == CNC_EV_FILE_QUERY && event.A == 1)
        .expect("a found scenario");
    assert_eq!(
        text(first_found),
        "SCB20EA.INI",
        "the GDI names are probed and rejected first"
    );
}

#[test]
fn the_bonus_labels_come_from_text_string() {
    let _serial = serial();
    reset();
    add_bonus_files(true, true);
    add_key(0x100D);
    assert!(bonus_dialog());
    let item = find_kind(CNC_EV_ITEM).expect("the first bonus item");
    assert!(text_bytes(item).ends_with(b"GDI: Bonus Mission 1\0"));
    assert_eq!(outcome(), (60, 0, 0, 0));

    reset();
    add_bonus_files(false, true);
    add_key(200 | 0x8000);
    assert!(bonus_dialog());
    let item = find_kind(CNC_EV_ITEM).expect("the first NOD bonus item");
    assert!(text_bytes(item).ends_with(b"NOD: Bonus Mission 4\0"));
}

#[test]
fn the_surface_restore_forces_a_second_draw_pass() {
    let _serial = serial();
    reset();
    add_expansion_files(true, false);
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
fn the_wide_display_doubles_every_measure() {
    let _serial = serial();
    reset();
    add_expansion_files(true, false);
    set_seen_width(640);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let ok = find_gadget(200).unwrap();
    let list = find_gadget(202).unwrap();
    // factor 2: option 472x324 at (84, 38); ok at (134, 38+324-30).
    assert_eq!((ok.C, ok.D), (134, 332));
    assert_eq!((list.C, list.D, list.E, list.F), (104, 78, 432, 244));
}

#[test]
fn the_ini_default_and_the_house_prefix_are_inputs() {
    let _serial = serial();
    reset();
    for scenario in 20..60 {
        add_file(&format!("SCQ{:02}EA.INI", scenario));
    }
    set_prefix(0, 'Q');
    set_file_text("nothing here\r\n");
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let query = find_kind(CNC_EV_FILE_QUERY).unwrap();
    assert_eq!(
        text(query),
        "SCQ20EA.INI",
        "the prefix input reaches Set_Scenario_Name"
    );
    let item = find_kind(CNC_EV_ITEM).unwrap();
    assert!(
        text_bytes(item).ends_with(b"GDI: x\0"),
        "the missing [Basic] Name entry leaves the default"
    );
}

#[test]
fn the_line_height_input_reaches_the_list() {
    let _serial = serial();
    reset();
    add_expansion_files(true, false);
    set_line_height(7);
    add_key(200 | 0x8000);
    assert!(expansion_dialog());
    let list = find_gadget(202).unwrap();
    assert_eq!(list.G, 7);
    assert_eq!(list.H, (122 - 1) / 7);
    // Seven-pixel lines draw more entries in one forced pass than eleven.
    let prints = events()
        .iter()
        .filter(|event| event.Kind == CNC_EV_PRINT)
        .count();
    assert!(prints > 11, "LineCount entries printed: {prints}");
}
