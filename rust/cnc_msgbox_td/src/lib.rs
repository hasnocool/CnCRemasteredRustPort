//! `CCMessageBox` from `TIBERIANDAWN/MSGBOX.CPP` / `MSGBOX.H` -- the Tiberian
//! Dawn copy.
//!
//! `MSGBOX.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model, and `MSGBOX.H` includes `jshell.h`. Measured: the unit is
//! **211 own live lines** -- `CCMessageBox::Process(const char *)` plus the two
//! delegating overloads -- and the `*Class` names it reaches are
//! `TextButtonClass`/`ToggleClass`/`ControlClass`/`GadgetClass` (the buttons
//! and their bases), `GraphicBufferClass` (the saved screen) and
//! `CountDownTimerClass` (the no-button delay).
//!
//! The gadget bases are supplied by `msgboxstub.h` with the shipped
//! constructor and method bodies verbatim (`LINK.CPP`, `GADGET.CPP`,
//! `CONTROL.CPP`, `TOGGLE.CPP`, `TEXTBTN.CPP`), and `msgboxstub.cpp` is
//! translated with the module, so the Rust side owns the same gadget list,
//! recorders, font shims and countdown.
//!
//! **The geometry and the constants are the risk.** The shipped values are
//! `TXT_NONE` 0 and `TXT_OK` 37 (`CONQUER.H:16,53`); `TPF_6PT_GRAD` 0x0006,
//! `TPF_NOSHADOW` 0x0010, `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901-1914`);
//! `CC_GREEN` 3 (`DEFINES.H:2810`); `TICKS_PER_SECOND` 15 (`DEFINES.H:2146`).
//! With the 320x200 `SeenBuff` the shipped `factor` is 1, the text width is
//! `max(wrapped, 50) + 40`, the height adds 30 (no buttons) or 60, and the
//! buttons are `FontHeight + FontYSpacing + 2` tall and at least
//! `30 * factor` wide (`MSGBOX.CPP:87-181`). A carried-over Red Alert value
//! (whose `TXT_OK` is 23 and whose `RESFACTOR` is 2) would still compile and
//! still paint, so each is asserted by `patch_msgbox_td_output.py` and pinned
//! by the harness on both sides.
//!
//! The shipped unit reads `display` and, on the no-button path, `retval`
//! before assigning them. cpp2rust zero-initialises locals and the C++ side is
//! compiled with `-ftrivial-auto-var-init=zero`, so both sides take the same
//! deterministic path.
//!
//! The display and input closure is recorded, not painted: the window layer,
//! the text formatter, the saved screen, the gadget list and the scripted key
//! source are observed by the differential harness without a screen.

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, CString};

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

pub use generated::CNC_MsgBox_Record as MsgBoxRecord;

/// `CONQUER.H:16,53`.
pub const TXT_NONE: i32 = 0;
pub const TXT_OK: i32 = 37;

/// `DEFINES.H:1901,1906,1910,1914`.
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_USE_GRAD_PAL: u16 = 0x4000;

/// `DEFINES.H:2810` (`GREEN` is `WWSTD.H`'s 3).
pub const CC_GREEN: i32 = 3;
pub const TBLACK: i32 = 0;

/// `DEFINES.H:2146`.
pub const TICKS_PER_SECOND: i32 = 15;

/// `WIN32LIB/KEYBOARD.H`.
pub const KN_NONE: i32 = 0x0000;
pub const KN_LEFT: i32 = 0x1004;
pub const KN_RIGHT: i32 = 0x1006;
pub const KN_ESC: i32 = 0x101B;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_BUTTON: i32 = 0x8000;

/// The message box: the caption and the shipped `Process` overloads.
pub struct MessageBox {
    raw: Box<generated::CCMessageBox>,
}

impl MessageBox {
    /// `CCMessageBox(int caption = TXT_NONE)` (`MSGBOX.H`).
    pub fn new(caption: i32) -> Self {
        let mut raw: Box<generated::CCMessageBox> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::CCMessageBox::construct(&mut *raw, caption);
        }
        Self { raw }
    }

    /// `Process(const char *msg, const char *b1txt, const char *b2txt,
    /// const char *b3txt, bool preserve)` (`MSGBOX.CPP:87-430`). Empty button
    /// strings become null, exactly as the shipped prologue does.
    pub fn process_string(
        &mut self,
        msg: &str,
        b1txt: Option<&str>,
        b2txt: Option<&str>,
        b3txt: Option<&str>,
        preserve: bool,
    ) -> i32 {
        let msg = CString::new(msg.split('\0').next().unwrap_or("")).unwrap();
        let b1 = b1txt.map(|s| CString::new(s.split('\0').next().unwrap_or("")).unwrap());
        let b2 = b2txt.map(|s| CString::new(s.split('\0').next().unwrap_or("")).unwrap());
        let b3 = b3txt.map(|s| CString::new(s.split('\0').next().unwrap_or("")).unwrap());
        let ptr = |v: &Option<CString>| -> *const c_char {
            match v {
                Some(s) => s.as_ptr(),
                None => std::ptr::null(),
            }
        };
        unsafe {
            generated::CCMessageBox::Process_2(
                &mut *self.raw,
                msg.as_ptr(),
                ptr(&b1),
                ptr(&b2),
                ptr(&b3),
                preserve,
            )
        }
    }

    /// `Process(int msg, int b1txt, int b2txt, int b3txt, bool preserve)`
    /// (`MSGBOX.CPP:432-447`).
    pub fn process_int(
        &mut self,
        msg: i32,
        b1txt: i32,
        b2txt: i32,
        b3txt: i32,
        preserve: bool,
    ) -> i32 {
        unsafe {
            generated::CCMessageBox::Process_3(&mut *self.raw, msg, b1txt, b2txt, b3txt, preserve)
        }
    }

    /// `Process(char const *msg, int b1txt, int b2txt, int b3txt,
    /// bool preserve)` (`MSGBOX.CPP:449-471`).
    pub fn process_string_int(
        &mut self,
        msg: &str,
        b1txt: i32,
        b2txt: i32,
        b3txt: i32,
        preserve: bool,
    ) -> i32 {
        let msg = CString::new(msg.split('\0').next().unwrap_or("")).unwrap();
        unsafe {
            generated::CCMessageBox::Process_4(
                &mut *self.raw,
                msg.as_ptr(),
                b1txt,
                b2txt,
                b3txt,
                preserve,
            )
        }
    }

    pub fn caption(&self) -> i32 {
        self.raw.Caption
    }
}

// ---------------------------------------------------------------------------
// The display/input closure reads.
// ---------------------------------------------------------------------------

pub fn record() -> MsgBoxRecord {
    unsafe { *generated::msgbox_record_get() }
}

pub fn reset_record() {
    unsafe { generated::msgbox_record_reset() }
}

pub fn push_input(key: i32) {
    unsafe { generated::msgbox_push_input(key) }
}

pub fn set_surfaces_restored(on: bool) {
    unsafe { generated::msgbox_surfaces_restored(on) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_msgbox_td_create(caption: i32) -> *mut MessageBox {
    Box::into_raw(Box::new(MessageBox::new(caption)))
}

/// # Safety
/// `dialog` must come from `cnc_msgbox_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_msgbox_td_destroy(dialog: *mut MessageBox) {
    if !dialog.is_null() {
        drop(Box::from_raw(dialog));
    }
}

/// # Safety
/// `dialog` must be a live pointer from `cnc_msgbox_td_create`; the string
/// pointers must be valid NUL-terminated C strings for the duration of the
/// call.
#[no_mangle]
pub unsafe extern "C" fn cnc_msgbox_td_process_string(
    dialog: *mut MessageBox,
    msg: *const c_char,
    b1txt: *const c_char,
    b2txt: *const c_char,
    b3txt: *const c_char,
    preserve: i32,
) -> i32 {
    generated::CCMessageBox::Process_2(&mut *(*dialog).raw, msg, b1txt, b2txt, b3txt, preserve != 0)
}

/// # Safety
/// `dialog` must be a live pointer from `cnc_msgbox_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msgbox_td_process_int(
    dialog: *mut MessageBox,
    msg: i32,
    b1txt: i32,
    b2txt: i32,
    b3txt: i32,
    preserve: i32,
) -> i32 {
    generated::CCMessageBox::Process_3(&mut *(*dialog).raw, msg, b1txt, b2txt, b3txt, preserve != 0)
}

/// # Safety
/// `dialog` must be a live pointer from `cnc_msgbox_td_create`; `msg` must be
/// a valid NUL-terminated C string for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_msgbox_td_process_string_int(
    dialog: *mut MessageBox,
    msg: *const c_char,
    b1txt: i32,
    b2txt: i32,
    b3txt: i32,
    preserve: i32,
) -> i32 {
    generated::CCMessageBox::Process_4(&mut *(*dialog).raw, msg, b1txt, b2txt, b3txt, preserve != 0)
}

/// # Safety
/// `dialog` must be a live pointer from `cnc_msgbox_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msgbox_td_get_caption(dialog: *mut MessageBox) -> i32 {
    (*dialog).raw.Caption
}

#[no_mangle]
pub extern "C" fn cnc_msgbox_td_record() -> *const MsgBoxRecord {
    unsafe { generated::msgbox_record_get() }
}

#[no_mangle]
pub extern "C" fn cnc_msgbox_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_msgbox_td_push_input(key: i32) {
    push_input(key);
}

#[no_mangle]
pub extern "C" fn cnc_msgbox_td_set_surfaces_restored(on: i32) {
    set_surfaces_restored(on != 0);
}
