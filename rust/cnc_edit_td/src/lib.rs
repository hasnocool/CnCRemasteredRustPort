//! `EditClass` from `TIBERIANDAWN/EDIT.CPP` / `EDIT.H` -- the text-entry gadget.
//!
//! `EDIT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **156 own live lines**, and the three
//! `*Class` names it reaches are `EditClass` (the module), `ControlClass` and
//! `GadgetClass` (its bases). The bases are supplied by `editstub.h` with the
//! shipped bodies from `GADGET.CPP`/`CONTROL.CPP`; `editstub.cpp` supplies the
//! gadget statics, the drawing/font recorders and the keyboard ASCII seam.
//!
//! **The shipped behaviour is the gadget's input handling.**
//!
//! * The constructor stores the print flags verbatim, stores the edit style,
//!   sets `Color = CC_GREEN`, calls `Set_Text`, and when `w`/`h` are `-1`
//!   derives the size (`FontHeight+2`, the string's pixel width plus 6, or
//!   `(Char_Pixel_Width('X')+FontXSpacing) * (MaxLength+1) + 2`)
//!   (`EDIT.CPP:80-105`).
//! * `Action` sets the focus on `LEFTPRESS`, consumes `KN_ESC`, and otherwise
//!   routes the translated ASCII through `Handle_Key` on keyboard events
//!   (`EDIT.CPP:218-297`).
//! * `Handle_Key` clears the focus on `KA_RETURN`, deletes on `KA_BACKSPACE`,
//!   and otherwise admits a character only when it fits the width and
//!   `MaxLength`, is graphic or a single space, and passes the
//!   `UPPERCASE`/`NUMERIC`/`ALPHA`/`MISC` filter (`EDIT.CPP:377-462`).
//! * `Set_Focus` recomputes `Length` from the string before chaining
//!   (`EDIT.CPP:465-472`).
//!
//! The drawing seam records what `Draw_Me`/`Draw_Background`/`Draw_Text` asked
//! for, and the differential harness compares that record against the C++ stub.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, CStr};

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

pub use generated::CNC_Edit_Record as Record;

/// `KEY.H:534-655` / `WIN32LIB/KEYBOARD.H`'s key encodings the unit names.
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;
pub const KN_ESC: u32 = 0x101B;
pub const KN_RETURN: u32 = 0x100D;
pub const KN_BACKSPACE: u32 = 0x1008;
pub const WWKEY_VK_BIT: u32 = 0x1000;

/// `WIN32LIB/KEYBOARD.H:486-489`'s ASCII encodings.
pub const KA_RETURN: u32 = 0x100D;
pub const KA_BACKSPACE: u32 = 0x1008;
pub const KA_ESC: u32 = 0x101B;

/// `GADGET.H:100-110`'s event bits and `DEFINES.H:2853`'s text flags.
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const RIGHTPRESS: u32 = 0x0010;
pub const KEYBOARD: u32 = 0x0100;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_BRIGHT_COLOR: u16 = 0x2000;

/// `EDIT.H:41-47`'s `EditStyle` values.
pub const ALPHA: u32 = 0x0001;
pub const NUMERIC: u32 = 0x0002;
pub const MISC: u32 = 0x0004;
pub const UPPERCASE: u32 = 0x0008;
pub const ALPHANUMERIC: u32 = 0x0007;

/// `DEFINES.H:2650`'s box style and `WIN32LIB/WWSTD.H:322`'s colour.
pub const BOXSTYLE_BOX: u32 = 4;
pub const TBLACK: u32 = 0;

/// `CCPalette.h`'s `CCPaletteType::CC_GREEN`, the colour the TiberianDawn
/// constructor stores (`EDIT.CPP:85`).
pub const COLOR_CC_GREEN: i32 = 3;

/// A copy of the drawing/font/keyboard recorder.
pub fn record() -> Record {
    unsafe { std::ptr::read(generated::cnc_edit_record_ptr()) }
}

/// Clear the recorder and put a sentinel in every argument slot.
pub fn reset_record() {
    unsafe { generated::cnc_edit_record_reset() }
}

/// Point the display surface at the seen buffer (or away from it), as the
/// shipped `LogicPage` global does.
pub fn set_logic_page(on_seen: bool) {
    unsafe { generated::cnc_edit_set_logic_page(on_seen as i32) }
}

pub fn set_color_scheme(scheme: *mut c_char) {
    unsafe { generated::cnc_edit_set_color_scheme(scheme as *mut generated::RemapControlType) }
}

pub fn set_font(height: i32, x_spacing: i32) {
    unsafe { generated::cnc_edit_set_font(height, x_spacing) }
}

/// The ASCII value the shipped `Keyboard->To_ASCII` would return.
pub fn set_keyboard_ascii(ascii: i32) {
    unsafe { generated::cnc_edit_set_keyboard_ascii(ascii) }
}

pub fn reset_focus() {
    unsafe { generated::cnc_edit_reset_focus() }
}

pub fn focused_is_null() -> bool {
    unsafe { generated::cnc_edit_get_focused().is_null() }
}

/// The shipped edit gadget: the two base regions and its own state.
pub struct Edit {
    raw: generated::EditClass,
}

impl Edit {
    /// `EditClass(int id, char *text, int max_len, TextPrintType flags, int x,
    /// int y, int w, int h, EditStyle style)` (`EDIT.CPP:80-105`).
    pub fn new(
        id: i32,
        text: *mut c_char,
        max_len: i32,
        flags: u16,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        style: u32,
    ) -> Self {
        let mut raw: generated::EditClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::EditClass::construct(&mut raw, id, text, max_len, flags, x, y, w, h, style)
        };
        Self { raw }
    }

    /// `EditClass::Set_Text(text, max_len)` (`EDIT.CPP:144-150`).
    pub fn set_text(&mut self, text: *mut c_char, max_len: i32) {
        unsafe { generated::EditClass::Set_Text(&mut self.raw, text, max_len) }
    }

    /// `EditClass::Set_Read_Only(rdonly)` (`EDIT.H:58`).
    pub fn set_read_only(&mut self, rdonly: bool) {
        unsafe { generated::EditClass::Set_Read_Only(&mut self.raw, rdonly as i32) }
    }

    /// `EditClass::Set_Color(color)` (`EDIT.H:57`).
    pub fn set_color(&mut self, color: i32) {
        unsafe { generated::EditClass::Set_Color(&mut self.raw, color) }
    }

    /// `EditClass::Draw_Me(forced)` (`EDIT.CPP:168-198`).
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::EditClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `EditClass::Action(flags, key)` (`EDIT.CPP:218-300`): the key comes back
    /// by value.
    pub fn action(&mut self, flags: u32, key: i32) -> (bool, i32) {
        let mut k: u32 = key as u32;
        let ret = unsafe { generated::EditClass::Action(&mut self.raw, flags, &raw mut k) };
        (ret != 0, k as i32)
    }

    /// `EditClass::Handle_Key(ascii)` (`EDIT.CPP:377-462`).
    pub fn handle_key(&mut self, ascii: u32) -> bool {
        unsafe { generated::EditClass::Handle_Key(&mut self.raw, ascii) }
    }

    /// `GadgetClass::Set_Focus()` (`EDIT.CPP:465-472`): `Length` first.
    pub fn set_focus(&mut self) {
        unsafe {
            generated::GadgetClass::Set_Focus(
                &mut *(&raw mut self.raw as *mut generated::EditClass
                    as *mut generated::GadgetClass),
            )
        }
    }

    /// `EditClass::Draw_Background()` (`EDIT.CPP:313-322`).
    pub fn draw_background(&mut self) {
        unsafe { generated::EditClass::Draw_Background(&mut self.raw) }
    }

    /// `EditClass::Draw_Text(text)` (`EDIT.CPP:341-357`).
    pub fn draw_text(&mut self, text: *const c_char) {
        unsafe { generated::EditClass::Draw_Text(&mut self.raw, text) }
    }

    /// The `String` pointer, as the shipped `EDIT.H:55`'s accessor mirrors.
    pub fn get_text(&self) -> *mut c_char {
        unsafe { generated::cnc_edit_get_text(&self.raw) }
    }

    pub fn x(&self) -> i32 {
        unsafe { generated::cnc_edit_get_x(&self.raw) }
    }
    pub fn y(&self) -> i32 {
        unsafe { generated::cnc_edit_get_y(&self.raw) }
    }
    pub fn width(&self) -> i32 {
        unsafe { generated::cnc_edit_get_width(&self.raw) }
    }
    pub fn height(&self) -> i32 {
        unsafe { generated::cnc_edit_get_height(&self.raw) }
    }
    pub fn flags(&self) -> u32 {
        unsafe { generated::cnc_edit_get_flags(&self.raw) }
    }
    pub fn id(&self) -> u32 {
        unsafe { generated::cnc_edit_get_id(&self.raw) }
    }
    pub fn is_to_repaint(&self) -> bool {
        unsafe { generated::cnc_edit_get_to_repaint(&self.raw) != 0 }
    }
    pub fn max_length(&self) -> i32 {
        unsafe { generated::cnc_edit_get_max_length(&self.raw) }
    }
    pub fn length(&self) -> i32 {
        unsafe { generated::cnc_edit_get_length(&self.raw) }
    }
    pub fn edit_flags(&self) -> u32 {
        unsafe { generated::cnc_edit_get_edit_flags(&self.raw) }
    }
    pub fn text_flags(&self) -> u16 {
        unsafe { generated::cnc_edit_get_text_flags(&self.raw) }
    }
    pub fn is_read_only(&self) -> bool {
        unsafe { generated::cnc_edit_get_read_only(&self.raw) != 0 }
    }
    /// `Color`, an `int` in TiberianDawn (`EDIT.H:88`).
    pub fn color(&self) -> i32 {
        unsafe { generated::cnc_edit_get_color(&self.raw) }
    }

    pub fn set_edit_flags(&mut self, flags: u32) {
        unsafe { generated::cnc_edit_set_edit_flags(&mut self.raw, flags) }
    }

    pub fn set_text_flags(&mut self, flags: u16) {
        unsafe { generated::cnc_edit_set_text_flags(&mut self.raw, flags) }
    }

    /// The text as a Rust string, when the buffer is valid UTF-8.
    pub fn text_str(&self) -> Option<&CStr> {
        let ptr = unsafe { generated::cnc_edit_get_text(&self.raw) };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(ptr) })
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_edit_create(
    id: i32,
    text: *mut c_char,
    max_len: i32,
    flags: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    style: u32,
) -> *mut Edit {
    Box::into_raw(Box::new(Edit::new(
        id, text, max_len, flags, x, y, w, h, style,
    )))
}

/// # Safety
/// `edit` must come from `cnc_edit_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_destroy(edit: *mut Edit) {
    if !edit.is_null() {
        drop(Box::from_raw(edit));
    }
}

macro_rules! edit_getter {
    ($name:ident, $method:ident, $ty:ty) => {
        /// # Safety
        /// `edit` must be a live pointer from `cnc_edit_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(edit: *const Edit) -> $ty {
            if edit.is_null() {
                return 0 as $ty;
            }
            (*edit).$method()
        }
    };
}

edit_getter!(cnc_edit_get_x, x, i32);
edit_getter!(cnc_edit_get_y, y, i32);
edit_getter!(cnc_edit_get_width, width, i32);
edit_getter!(cnc_edit_get_height, height, i32);
edit_getter!(cnc_edit_get_flags, flags, u32);
edit_getter!(cnc_edit_get_id, id, u32);
edit_getter!(cnc_edit_get_max_length, max_length, i32);
edit_getter!(cnc_edit_get_length, length, i32);
edit_getter!(cnc_edit_get_edit_flags, edit_flags, u32);
edit_getter!(cnc_edit_get_text_flags, text_flags, u16);
edit_getter!(cnc_edit_get_color, color, i32);

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_get_to_repaint(edit: *const Edit) -> i32 {
    if edit.is_null() {
        return 0;
    }
    (*edit).is_to_repaint() as i32
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_get_read_only(edit: *const Edit) -> i32 {
    if edit.is_null() {
        return 0;
    }
    (*edit).is_read_only() as i32
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_get_text(edit: *mut Edit) -> *mut c_char {
    if edit.is_null() {
        return std::ptr::null_mut();
    }
    generated::cnc_edit_get_text(&(*edit).raw)
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_set_read_only(edit: *mut Edit, rdonly: i32) {
    if !edit.is_null() {
        (*edit).set_read_only(rdonly != 0);
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_set_color(edit: *mut Edit, color: i32) {
    if !edit.is_null() {
        (*edit).set_color(color);
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_set_edit_flags(edit: *mut Edit, flags: u32) {
    if !edit.is_null() {
        (*edit).set_edit_flags(flags);
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_set_text(edit: *mut Edit, text: *mut c_char, max_len: i32) {
    if !edit.is_null() {
        generated::EditClass::Set_Text(&mut (*edit).raw, text, max_len);
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_draw_me(edit: *mut Edit, forced: i32) -> i32 {
    if edit.is_null() {
        return 0;
    }
    (*edit).draw_me(forced != 0) as i32
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`; `key_out` a writable
/// `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_action(
    edit: *mut Edit,
    flags: u32,
    key_in: i32,
    key_out: *mut i32,
) -> i32 {
    if edit.is_null() {
        return 0;
    }
    let (ret, key) = (*edit).action(flags, key_in);
    if !key_out.is_null() {
        *key_out = key;
    }
    ret as i32
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_handle_key(edit: *mut Edit, ascii: u32) -> i32 {
    if edit.is_null() {
        return 0;
    }
    (*edit).handle_key(ascii) as i32
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_set_focus(edit: *mut Edit) {
    if !edit.is_null() {
        (*edit).set_focus();
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_draw_background(edit: *mut Edit) {
    if !edit.is_null() {
        (*edit).draw_background();
    }
}

/// # Safety
/// `edit` must be a live pointer from `cnc_edit_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_edit_draw_text(edit: *mut Edit, text: *const c_char) {
    if !edit.is_null() {
        (*edit).draw_text(text);
    }
}

#[no_mangle]
pub extern "C" fn cnc_edit_record() -> *const Record {
    unsafe { generated::cnc_edit_record_ptr() }
}

#[no_mangle]
pub extern "C" fn cnc_edit_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_edit_set_logic_page(on_seen: i32) {
    set_logic_page(on_seen != 0);
}

#[no_mangle]
pub extern "C" fn cnc_edit_set_color_scheme(scheme: *mut c_char) {
    set_color_scheme(scheme);
}

#[no_mangle]
pub extern "C" fn cnc_edit_set_font(height: i32, x_spacing: i32) {
    set_font(height, x_spacing);
}

#[no_mangle]
pub extern "C" fn cnc_edit_set_keyboard_ascii(ascii: i32) {
    set_keyboard_ascii(ascii);
}

#[no_mangle]
pub extern "C" fn cnc_edit_reset_focus() {
    reset_focus();
}

#[no_mangle]
pub extern "C" fn cnc_edit_get_focused() -> *mut std::ffi::c_void {
    unsafe { generated::cnc_edit_get_focused() as *mut std::ffi::c_void }
}
