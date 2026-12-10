//! `SPECIAL.CPP` from `REDALERT/SPECIAL.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was read off the shipped function: the
//! `SpecialClass::Init` defaults, the `Fetch_Password` geometry at
//! `RESFACTOR` 2 over the 640x400 surface, the `Fetch_Difficulty` layout
//! and return arithmetic, and the obscured `PWEditClass::Draw_Text` paint.
//! The C++ extraction is compared against the same behaviour by
//! `cpp/harness/special_diff.cpp`.

use cnc_special::*;
use std::ffi::{c_char, CStr, CString};

/// The whole crate shares scripted statics, so the cases run one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|error| error.into_inner())
}

fn reset() {
    unsafe { cnc_special_reset() }
}

fn add_key(key: i32) {
    unsafe { cnc_special_input_add(key) }
}

fn record() -> &'static CNC_Special_Record {
    unsafe { &*cnc_special_record() }
}

fn events() -> &'static [CNC_Special_Event] {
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

fn find_kind(kind: i32) -> Option<&'static CNC_Special_Event> {
    events().iter().find(|event| event.Kind == kind)
}

fn find_gadget(id: i32) -> Option<&'static CNC_Special_Event> {
    events()
        .iter()
        .find(|event| event.Kind == EV_GADGET && event.B == id)
}

fn find_window(subkind: i32) -> Option<&'static CNC_Special_Event> {
    events()
        .iter()
        .find(|event| event.Kind == EV_WINDOW && event.A == subkind)
}

fn text(event: &CNC_Special_Event) -> String {
    let bytes: Vec<u8> = event
        .Text
        .iter()
        .take(event.TextLength.max(0) as usize)
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }
}

const EV_GADGET: i32 = 3;
const EV_VISIT: i32 = 7;
const EV_PRINT: i32 = 8;
const EV_WINDOW: i32 = 10;
const EV_INPUT: i32 = 11;
const EV_TEXT_STRING: i32 = 12;
const EV_INIT: i32 = 13;
const EV_FORMAT: i32 = 14;
const EV_SLIDER: i32 = 15;

const KN_ESC: i32 = 0x1B;
const KN_RETURN: i32 = 0x0D;
const TXT_OK: i32 = 37;
const TXT_DIFFICULTY: i32 = 472;

#[test]
fn init_sets_the_shipped_defaults() {
    let _guard = serial();
    reset();
    let mut out = [0i32; 12];
    unsafe { cnc_special_init_result(out.as_mut_ptr()) };
    assert_eq!(out, [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0]);

    let init = find_kind(EV_INIT).expect("INIT event");
    assert_eq!(
        (init.A, init.B, init.C, init.D, init.E, init.F, init.G, init.H),
        (0, 0, 0, 0, 0, 0, 1, 1)
    );
}

#[test]
fn text_string_defaults_to_text_n() {
    let _guard = serial();
    reset();
    let ptr = unsafe { text_string(999) };
    assert_eq!(cstr(ptr), "text999");
    let event = find_kind(EV_TEXT_STRING).expect("text event");
    assert_eq!(event.A, 999);
    assert_eq!(event.B, 7);
    assert_eq!(text(event), "text999");
}

#[test]
fn password_dialog_geometry_and_escape() {
    let _guard = serial();
    reset();
    add_key(KN_ESC);
    let result = unsafe { cnc_special_fetch_password(0, TXT_DIFFICULTY, TXT_OK) };
    assert_eq!(cstr(result), "");

    let ok = find_gadget(1).expect("OK button");
    assert_eq!(
        (ok.A, ok.C, ok.D, ok.E, ok.F, ok.G),
        (3, 290, 266, 60, 12, TXT_OK)
    );
    let edit = find_gadget(2).expect("password edit");
    assert_eq!(
        (edit.A, edit.C, edit.D, edit.E, edit.F, edit.G, edit.H),
        (6, 254, 220, 132, 20, 22, 44)
    );

    let format = find_kind(EV_FORMAT).expect("format");
    assert_eq!((format.A, format.B, format.C, format.D), (255, 156, 10, 1));
    assert_eq!(text(format), "Select a difficulty level.");

    let dialog = find_window(3).expect("dialog window");
    assert_eq!(
        (dialog.B, dialog.C, dialog.D, dialog.E),
        (202, 110, 236, 180)
    );

    let visits = events()
        .iter()
        .filter(|event| event.Kind == EV_VISIT)
        .count();
    assert_eq!(visits, 2);

    let input = find_kind(EV_INPUT).expect("input");
    assert_eq!(input.A, KN_ESC);
}

#[test]
fn password_unknown_key_continues_until_return() {
    let _guard = serial();
    reset();
    add_key(0);
    add_key(KN_RETURN);
    let result = unsafe { cnc_special_fetch_password(0, TXT_DIFFICULTY, TXT_OK) };
    assert_eq!(cstr(result), "");
    let inputs: Vec<i32> = events()
        .iter()
        .filter(|event| event.Kind == EV_INPUT)
        .map(|event| event.A)
        .collect();
    assert_eq!(inputs, vec![0, KN_RETURN]);
}

#[test]
fn difficulty_returns_two_in_both_modes() {
    let _guard = serial();
    for fine in [0, 1] {
        reset();
        unsafe { cnc_special_fine_difficulty_set(fine) };
        add_key(KN_RETURN);
        let value = unsafe { cnc_special_fetch_difficulty() };
        assert_eq!(value, 2, "fine={fine}");

        let slider = find_kind(EV_SLIDER).expect("slider");
        assert_eq!(
            (slider.A, slider.B, slider.C, slider.D, slider.E),
            (2, 110, 222, 420, 16)
        );
        let dialog = find_window(3).expect("dialog window");
        assert_eq!(
            (dialog.B, dialog.C, dialog.D, dialog.E),
            (70, 120, 500, 160)
        );

        let prints: Vec<&CNC_Special_Event> = events()
            .iter()
            .filter(|event| event.Kind == EV_PRINT)
            .collect();
        assert_eq!(prints.len(), 4);
        assert_eq!(
            (prints[1].A, prints[1].B, prints[1].D, prints[1].E),
            (530, 204, 550, 470)
        );
        assert_eq!(text(prints[1]), "Hard");
        assert_eq!(
            (prints[2].A, prints[2].B, prints[2].D, prints[2].E),
            (110, 204, 38, 469)
        );
        assert_eq!(
            (prints[3].A, prints[3].B, prints[3].D, prints[3].E),
            (320, 204, 294, 471)
        );
    }
}

#[test]
fn draw_text_obscures_and_adds_cursor_when_focused() {
    let _guard = serial();
    reset();
    unsafe { cnc_special_set_fonts(1) };
    let secret = CString::new("secret").unwrap();
    unsafe { cnc_special_draw_text(secret.as_ptr(), 40, 112, 244, 10, 44, 1) };

    let prints: Vec<&CNC_Special_Event> = events()
        .iter()
        .filter(|event| event.Kind == EV_PRINT)
        .collect();
    assert_eq!(prints.len(), 2);
    assert_eq!(
        (prints[0].A, prints[0].B, prints[0].D, prints[0].E),
        (41, 113, 0x2016, 242)
    );
    assert_eq!(text(prints[0]), "******");
    assert_eq!((prints[1].A, prints[1].B, prints[1].E), (77, 113, -1));
    assert_eq!(text(prints[1]), "_");
}

#[test]
fn draw_text_plain_unfocused_has_no_cursor() {
    let _guard = serial();
    reset();
    unsafe { cnc_special_set_fonts(0) };
    let secret = CString::new("secret").unwrap();
    unsafe { cnc_special_draw_text(secret.as_ptr(), 40, 112, 244, 10, 44, 0) };

    let prints: Vec<&CNC_Special_Event> = events()
        .iter()
        .filter(|event| event.Kind == EV_PRINT)
        .collect();
    assert_eq!(prints.len(), 1);
    assert_eq!(prints[0].D, 0x16);
    assert_eq!(text(prints[0]), "******");
}
