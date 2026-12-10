//! `MessageListClass` from `TIBERIANDAWN/MSGLIST.CPP` / `MSGLIST.H`.
//!
//! `MSGLIST.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model, and `MSGLIST.H` includes `jshell.h`. Measured: the unit is
//! **358 own live lines** -- the constructor/destructor/`Init`, the duplicate
//! and multi-segment merge in `Add_Message`, the edit line, the timeout sweep
//! in `Manage`, the key handling in `Input`, `Draw`, `Num_Messages` and
//! `Set_Width` -- and the `*Class` names it reaches are `GadgetClass`,
//! `TextLabelClass` and `TimerClass`.
//!
//! The gadget closure is supplied by `msgliststub.h` with the shipped bodies
//! verbatim: `GadgetClass` with the `LinkClass` list folded in (`LINK.CPP`),
//! the label constructor and `Draw_Me` (`TXTLABEL.CPP:55-72,87-105`), the
//! renderers, and `cnc_draw_one`, the one virtual dispatch the list needs.
//! `msgliststub.cpp` is translated with the module, so the Rust side owns the
//! same list links, static buffers and display record.
//!
//! **The shipped limits are the risk.** `COMPAT_MESSAGE_LENGTH` 28,
//! `MAX_MESSAGE_SEGMENTS` 3, `MAX_MESSAGE_LENGTH` 84,
//! `MESSAGE_HEAD_MAGIC_NUMBER` 0xFACE and `MAX_NUM_MESSAGES` 10
//! (`DEFINES.H:2555-2568`); the segment stride is
//! `COMPAT_MESSAGE_LENGTH - 4` = 24, and the buffer stride is
//! `MAX_MESSAGE_LENGTH + 30` = 114. A carried-over Red Alert value would
//! still compile, so each is pinned by `tools/patch_msglist_td_output.py`,
//! the parity tests and the harness on both sides.
//!
//! The display layer is recorded, not painted: `Fancy_Text_Print`,
//! `Conquer_Clip_Text_Print`, `String_Pixel_Width`, `Hide_Mouse` and
//! `Show_Mouse` are observed by the differential harness without a screen.

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(unused_parens)]
#![allow(unused_labels)]
#![allow(unused_unsafe)]
#![allow(unused_mut)]
#![allow(unused_assignments)]
#![allow(static_mut_refs)]
#![allow(private_interfaces)]
#![allow(clippy::all)]

pub use cnc_support::{libcshim, postfix};

use std::ffi::{c_char, c_void, CStr};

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
    use crate::{VaArg, VaArgAccess};
    include!("generated.rs");
}

pub use generated::CNC_Msg_Record as MsgRecord;
pub use generated::TextLabelClass;

// ---------------------------------------------------------------------------
// C varargs, lowered by cpp2rust to a `Box<[VaArg]>`. The edit-line redraw
// calls the renderer with no vararg (`MSGLIST.CPP:706`), and the label's
// `Draw_Me` passes its text (`TXTLABEL.CPP:87-105`).
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self {
        VaArg::Str(value as *const c_char)
    }
}

pub trait FromVaArg {
    unsafe fn from_va(arg: &VaArg) -> Self;
}

impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}

pub trait VaArgAccess {
    fn arg<T: FromVaArg>(&self) -> T;
}

impl VaArgAccess for *const VaArg {
    fn arg<T: FromVaArg>(&self) -> T {
        unsafe { T::from_va(&**self) }
    }
}

// ---------------------------------------------------------------------------
// The shipped constants (`DEFINES.H:2555-2568`, `CONQUER.H:16`,
// `COMPAT.H:41`, `WIN32LIB/KEYBOARD.H`).
// ---------------------------------------------------------------------------

/// `DEFINES.H:2555`.
pub const COMPAT_MESSAGE_LENGTH: i32 = 28;
/// `DEFINES.H:2556`.
pub const MAX_MESSAGE_SEGMENTS: i32 = 3;
/// `DEFINES.H:2557`.
pub const MAX_MESSAGE_LENGTH: i32 = COMPAT_MESSAGE_LENGTH * MAX_MESSAGE_SEGMENTS;
/// `DEFINES.H:2558`.
pub const MESSAGE_HEAD_MAGIC_NUMBER: u16 = 0xFACE;
/// `DEFINES.H:2568`.
pub const MAX_NUM_MESSAGES: i32 = 10;

/// `CONQUER.H:16`.
pub const TXT_NONE: i32 = 0;
/// `WWSTD.H`'s first colour.
pub const TBLACK: i32 = 0;

/// `COMPAT.H:41` and the key values the input filter reads.
pub const KN_NONE: i32 = 0x0000;
pub const KN_RLSE_BIT: i32 = 0x0800;
pub const KN_BUTTON: i32 = 0x8000;
pub const WWKEY_VK_BIT: i32 = 0x1000;
pub const KN_LMOUSE: i32 = 0x1001;
pub const KN_RMOUSE: i32 = 0x1002;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_BACKSPACE: i32 = 0x1008;
pub const KN_ESC: i32 = 0x101B;
pub const KA_ESC: i32 = 0x101B;
pub const KA_RETURN: i32 = 0x100D;
pub const KA_BACKSPACE: i32 = 0x1008;

// ---------------------------------------------------------------------------
// The message list.
// ---------------------------------------------------------------------------

/// `MessageListClass` (`MSGLIST.H`).
pub struct MessageList {
    raw: Box<generated::MessageListClass>,
}

impl MessageList {
    /// `MessageListClass(void)` (`MSGLIST.CPP:71-89`): every static buffer is
    /// marked available and every member is zeroed.
    pub fn new() -> Self {
        let mut raw: Box<generated::MessageListClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::MessageListClass::construct(&mut *raw);
        }
        Self { raw }
    }

    /// `Init(int x, int y, int max_msg, int maxchars, int height)`
    /// (`MSGLIST.CPP:132-172`).
    pub fn init(&mut self, x: i32, y: i32, max_msg: i32, maxchars: i32, height: i32) {
        unsafe {
            generated::MessageListClass::Init(&mut *self.raw, x, y, max_msg, maxchars, height);
        }
    }

    /// `Add_Message(char *txt, int color, TextPrintType style, int timeout,
    /// unsigned short magic_number, unsigned short crc)`
    /// (`MSGLIST.CPP:196-458`). Returns whether a label was added or matched.
    pub fn add_message(
        &mut self,
        txt: &str,
        color: i32,
        style: u16,
        timeout: i32,
        magic_number: u16,
        crc: u16,
    ) -> bool {
        // The shipped `Add_Message` reads a fixed 24-byte segment from the
        // caller's buffer (`MSGLIST.CPP:285`), so the buffer is zero-padded to
        // the harness's 128 bytes.
        let mut buffer = txt.as_bytes().to_vec();
        buffer.push(0);
        buffer.resize(128, 0);
        unsafe {
            !generated::MessageListClass::Add_Message(
                &mut *self.raw,
                buffer.as_mut_ptr() as *mut c_char,
                color,
                style,
                timeout,
                magic_number,
                crc,
            )
            .is_null()
        }
    }

    /// `Add_Edit(int color, TextPrintType style, char *to, int width)`
    /// (`MSGLIST.CPP:461-499`). `buffer` must hold a NUL-terminated string and
    /// stays the edit line's storage, exactly as the shipped caller's does.
    pub fn add_edit(&mut self, color: i32, style: u16, buffer: &mut [u8], width: i32) -> bool {
        unsafe {
            !generated::MessageListClass::Add_Edit(
                &mut *self.raw,
                color,
                style,
                buffer.as_mut_ptr() as *mut c_char,
                width,
            )
            .is_null()
        }
    }

    /// `Get_Edit_Buf(void)` (`MSGLIST.CPP:504-511`).
    pub fn get_edit_buf(&self) -> Option<&CStr> {
        unsafe {
            let ptr = generated::MessageListClass::Get_Edit_Buf(
                &*self.raw as *const generated::MessageListClass
                    as *mut generated::MessageListClass,
            );
            if ptr.is_null() {
                None
            } else {
                Some(CStr::from_ptr(ptr))
            }
        }
    }

    /// `Manage(void)` (`MSGLIST.CPP:530-604`): the timeout sweep. Returns
    /// whether the list changed.
    pub fn manage(&mut self) -> i32 {
        unsafe { generated::MessageListClass::Manage(&mut *self.raw) }
    }

    /// `Input(KeyNumType &input)` (`MSGLIST.CPP:612-735`). `key` is the
    /// in/out reference the shipped signature takes; it is zeroed on
    /// rejection.
    pub fn input(&mut self, key: &mut i32) -> i32 {
        unsafe { generated::MessageListClass::Input(&mut *self.raw, key) }
    }

    /// `Draw(void)` (`MSGLIST.CPP:739-753`).
    pub fn draw(&mut self) {
        unsafe { generated::MessageListClass::Draw(&mut *self.raw) }
    }

    /// `Num_Messages(void)` (`MSGLIST.CPP:764-783`).
    pub fn num_messages(&self) -> i32 {
        unsafe {
            generated::MessageListClass::Num_Messages(
                &*self.raw as *const generated::MessageListClass
                    as *mut generated::MessageListClass,
            )
        }
    }

    /// `Set_Width(int width)` (`MSGLIST.CPP:798-810`).
    pub fn set_width(&mut self, width: i32) {
        unsafe { generated::MessageListClass::Set_Width(&mut *self.raw, width) }
    }

    /// The labels' text in list order, walked through the shipped `GadgetClass`
    /// links (`LINK.CPP`'s `Get_Next`). The list owns the storage.
    pub fn message_texts(&self) -> Vec<String> {
        let mut node = self.raw.MessageList as *mut generated::GadgetClass;
        let mut texts = Vec::new();
        while !node.is_null() {
            let label = node as *mut generated::TextLabelClass;
            let text = unsafe { (*label).Text };
            if !text.is_null() {
                texts.push(
                    unsafe { CStr::from_ptr(text) }
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            node =
                unsafe { generated::GadgetClass::Get_Next(node as *const generated::GadgetClass) };
        }
        texts
    }
}

impl Default for MessageList {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MessageList {
    /// `~MessageListClass()` (`MSGLIST.CPP:109-112`): `Init(0,0,0,0,0)`
    /// removes every label and frees the buffers.
    fn drop(&mut self) {
        unsafe { generated::MessageListClass::destroy(&mut *self.raw) }
    }
}

// ---------------------------------------------------------------------------
// The display record and the tick the timeout arithmetic reads.
// ---------------------------------------------------------------------------

/// The current `msgliststub.cpp` display record.
pub fn record() -> MsgRecord {
    unsafe { *generated::msglist_record_get() }
}

pub fn reset_record() {
    unsafe { generated::msglist_record_reset() }
}

/// Set `TickCount.Value`, the shipped `Time()` the timeout arithmetic uses
/// (`MSGLIST.CPP:374,551`).
pub fn set_tick(value: i32) {
    unsafe { generated::msglist_set_tick(value) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_msglist_td_create() -> *mut MessageList {
    Box::into_raw(Box::new(MessageList::new()))
}

/// # Safety
/// `list` must come from `cnc_msglist_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_destroy(list: *mut MessageList) {
    if !list.is_null() {
        drop(Box::from_raw(list));
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_msglist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_init(
    list: *mut MessageList,
    x: i32,
    y: i32,
    max_msg: i32,
    maxchars: i32,
    height: i32,
) {
    (*list).init(x, y, max_msg, maxchars, height);
}

/// # Safety
/// `list` must be live; `txt` must be a writable NUL-terminated C string for
/// the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_add_message(
    list: *mut MessageList,
    txt: *mut c_char,
    color: i32,
    style: i32,
    timeout: i32,
    magic_number: i32,
    crc: i32,
) -> i32 {
    (!generated::MessageListClass::Add_Message(
        &mut *(*list).raw,
        txt,
        color,
        style as u16,
        timeout,
        magic_number as u16,
        crc as u16,
    )
    .is_null()) as i32
}

/// # Safety
/// `list` must be live; `buffer` must be a writable NUL-terminated C string
/// that outlives the edit line.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_add_edit(
    list: *mut MessageList,
    color: i32,
    style: i32,
    buffer: *mut c_char,
    width: i32,
) -> i32 {
    (!generated::MessageListClass::Add_Edit(&mut *(*list).raw, color, style as u16, buffer, width)
        .is_null()) as i32
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_get_edit_buf(list: *mut MessageList) -> *mut c_char {
    generated::MessageListClass::Get_Edit_Buf(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_manage(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Manage(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live; `key` must point to a writable `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_input(list: *mut MessageList, key: *mut i32) -> i32 {
    generated::MessageListClass::Input(&mut *(*list).raw, key)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_draw(list: *mut MessageList) {
    generated::MessageListClass::Draw(&mut *(*list).raw);
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_num_messages(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Num_Messages(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_td_set_width(list: *mut MessageList, width: i32) {
    generated::MessageListClass::Set_Width(&mut *(*list).raw, width);
}

#[no_mangle]
pub extern "C" fn cnc_msglist_td_record() -> *const MsgRecord {
    unsafe { generated::msglist_record_get() }
}

#[no_mangle]
pub extern "C" fn cnc_msglist_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_msglist_td_set_tick(value: i32) {
    set_tick(value);
}
