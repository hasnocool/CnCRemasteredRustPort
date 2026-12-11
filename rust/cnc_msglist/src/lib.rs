//! `MessageListClass` from `REDALERT/MSGLIST.CPP` / `MSGLIST.H`.
//!
//! `MSGLIST.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model, and `MSGLIST.H` declares the multiplayer message list. The
//! unit is the list itself: constructor/destructor, `Init`, `Reset`,
//! `Add_Message`, `Get_Message`/`Get_Label`, `Concat_Message`, the edit line
//! (`Add_Edit`/`Remove_Edit`/`Get_Edit_Buf`/`Set_Edit_Color`), the timeout
//! sweep in `Manage`, the key handling in `Input`, `Draw`, `Num_Messages`,
//! `Set_Width`, `Trim_Message` and `Compute_Y`.
//!
//! **The shipped body is mostly `#if (0)`.** Red Alert's remastered UI takes
//! the actual message through the `On_Message` hook (`MSGLIST.CPP:441`), so
//! the live `Add_Message` only formats `"Name:text"` and forwards it. The
//! list machinery is still translated because `Init`/`Reset`/`Manage`/`Draw`
//! and the edit line are live.
//!
//! The gadget closure is supplied by `msgliststub.h` with the shipped bodies
//! verbatim: `GadgetClass` with the `LinkClass` list folded in (`LINK.CPP`),
//! the label constructor and `Draw_Me` (`TXTLABEL.CPP:55-72,87-105`), the
//! renderers, and `cnc_draw_one`, the one virtual dispatch the list needs.
//! `msgliststub.cpp` is translated with the module, so the Rust side owns the
//! same list links, edit buffers, remap table and display record.
//!
//! **The shipped limits are the risk.** `MAX_MESSAGE_LENGTH` 120 and
//! `MAX_NUM_MESSAGES` 14 (`MSGLIST.H:41,48`); the buffer stride is
//! `MAX_MESSAGE_LENGTH + 30` = 150. A carried-over Tiberian Dawn value (84/10)
//! would still compile, so each is pinned by `tools/patch_msglist_output.py`,
//! the parity tests and the harness on both sides.
//!
//! The display layer is recorded, not painted: `Simple_Text_Print`,
//! `Fancy_Text_Print`, `Conquer_Clip_Text_Print`, `String_Pixel_Width`,
//! `Hide_Mouse` and `Show_Mouse` are observed by the differential harness
//! without a screen.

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

use std::ffi::{c_char, c_void, CStr, CString};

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
// calls the renderer with no vararg (`MSGLIST.CPP:1030`), and the label's
// `Draw_Me` passes no vararg either.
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
// The shipped constants (`MSGLIST.H:41,48`, `DEFINES.H:3123`,
// `DEFINES.H:1226`, `CONQUER.H:16`, `COMPAT.H:41`).
// ---------------------------------------------------------------------------

/// `MSGLIST.H:41`.
pub const MAX_MESSAGE_LENGTH: i32 = 120;
/// `MSGLIST.H:48`.
pub const MAX_NUM_MESSAGES: i32 = 14;
/// The buffer stride: `MAX_MESSAGE_LENGTH + 30`.
pub const MESSAGE_BUFFER_LENGTH: i32 = MAX_MESSAGE_LENGTH + 30;

/// `DEFINES.H:3123`.
pub const TICKS_PER_SECOND: i32 = 15;
/// `DEFINES.H:3124`.
pub const TICKS_PER_MINUTE: i32 = TICKS_PER_SECOND * 60;

/// `DEFINES.H:1226`.
pub const PCOLOR_NONE: i32 = -1;
pub const PCOLOR_GOLD: i32 = 0;
pub const PCOLOR_RED: i32 = 2;
pub const PCOLOR_GREEN: i32 = 3;
pub const PCOLOR_COUNT: i32 = 11;

/// `CONQUER.H:16`.
pub const TXT_NONE: i32 = 0;
/// `WWSTD.H`'s first colour.
pub const TBLACK: i32 = 0;

/// `COMPAT.H:41` and the key values the input filter reads.
pub const KN_NONE: i32 = 0;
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
    /// `MessageListClass(void)` (`MSGLIST.CPP:71-89`): every field is zeroed
    /// and every message buffer is marked available.
    pub fn new() -> Self {
        let mut raw: Box<generated::MessageListClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::MessageListClass::construct(&mut *raw);
        }
        Self { raw }
    }

    /// `Init(int x, int y, int max_msg, int maxchars, int height, int edit_x,
    /// int edit_y, int overflow_on, int over_start, int over_end, int width)`
    /// (`MSGLIST.CPP:132-250`).
    #[allow(clippy::too_many_arguments)]
    pub fn init(
        &mut self,
        x: i32,
        y: i32,
        max_msg: i32,
        maxchars: i32,
        height: i32,
        edit_x: i32,
        edit_y: i32,
        overflow_on: i32,
        over_start: i32,
        over_end: i32,
        width: i32,
    ) {
        unsafe {
            generated::MessageListClass::Init(
                &mut *self.raw,
                x,
                y,
                max_msg,
                maxchars,
                height,
                edit_x,
                edit_y,
                overflow_on,
                over_start,
                over_end,
                width,
            );
        }
    }

    /// `Reset(void)` (`MSGLIST.CPP:252-297`): clears the list and the edit
    /// line without touching the configured geometry.
    pub fn reset(&mut self) {
        unsafe { generated::MessageListClass::Reset(&mut *self.raw) }
    }

    /// `Add_Message(char const * name, int id, char const * txt,
    /// PlayerColorType color, TextPrintType style, int timeout)`
    /// (`MSGLIST.CPP:301-451`). The live body formats `"Name:text"` and calls
    /// `On_Message`; it returns null on this build. The boolean says whether
    /// a label pointer came back.
    pub fn add_message(
        &mut self,
        name: Option<&str>,
        id: i32,
        txt: &str,
        color: i32,
        style: u16,
        timeout: i32,
    ) -> bool {
        let name = name.map(|n| CString::new(n.split('\0').next().unwrap_or("")).unwrap());
        let txt = CString::new(txt.split('\0').next().unwrap_or("")).unwrap();
        let name_ptr = name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
        unsafe {
            !generated::MessageListClass::Add_Message(
                &mut *self.raw,
                name_ptr,
                id,
                txt.as_ptr(),
                color,
                style,
                timeout,
            )
            .is_null()
        }
    }

    /// `Get_Message(int id)` (`MSGLIST.CPP:453-478`).
    pub fn get_message(&self, id: i32) -> Option<&CStr> {
        unsafe {
            let ptr = generated::MessageListClass::Get_Message(
                &*self.raw as *const generated::MessageListClass
                    as *mut generated::MessageListClass,
                id,
            );
            if ptr.is_null() {
                None
            } else {
                Some(CStr::from_ptr(ptr))
            }
        }
    }

    /// `Concat_Message(char const * name, int id, char const * txt,
    /// int timeout)` (`MSGLIST.CPP:532-598`). Returns whether the message was
    /// found and concatenated.
    pub fn concat_message(&mut self, name: Option<&str>, id: i32, txt: &str, timeout: i32) -> bool {
        let name = name.map(|n| CString::new(n.split('\0').next().unwrap_or("")).unwrap());
        let txt = CString::new(txt.split('\0').next().unwrap_or("")).unwrap();
        let name_ptr = name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
        unsafe {
            generated::MessageListClass::Concat_Message(
                &mut *self.raw,
                name_ptr,
                id,
                txt.as_ptr(),
                timeout,
            ) != 0
        }
    }

    /// `Add_Edit(PlayerColorType color, TextPrintType style, char * to,
    /// char cursor, int width)` (`MSGLIST.CPP:676-738`). `buffer` must hold a
    /// NUL-terminated string and stays the edit line's storage.
    pub fn add_edit(
        &mut self,
        color: i32,
        style: u16,
        buffer: &mut [u8],
        cursor: u8,
        width: i32,
    ) -> bool {
        unsafe {
            !generated::MessageListClass::Add_Edit(
                &mut *self.raw,
                color,
                style,
                buffer.as_mut_ptr() as *mut c_char,
                cursor as c_char,
                width,
            )
            .is_null()
        }
    }

    /// `Remove_Edit(void)` (`MSGLIST.CPP:740-770`).
    pub fn remove_edit(&mut self) {
        unsafe { generated::MessageListClass::Remove_Edit(&mut *self.raw) }
    }

    /// `Get_Edit_Buf(void)` (`MSGLIST.CPP:772-781`).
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

    /// `Get_Overflow_Buf(void)` (`MSGLIST.H:151`).
    pub fn get_overflow_buf(&self) -> Option<&CStr> {
        unsafe {
            let ptr = generated::MessageListClass::Get_Overflow_Buf(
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

    /// `Is_Edit(void)` (`MSGLIST.H:154`).
    pub fn is_edit(&self) -> bool {
        unsafe {
            generated::MessageListClass::Is_Edit(
                &*self.raw as *const generated::MessageListClass
                    as *mut generated::MessageListClass,
            ) != 0
        }
    }

    /// `Set_Edit_Color(PlayerColorType color)` (`MSGLIST.CPP:794-801`).
    pub fn set_edit_color(&mut self, color: i32) {
        unsafe { generated::MessageListClass::Set_Edit_Color(&mut *self.raw, color) }
    }

    /// `Set_Edit_Focus(void)` (`MSGLIST.CPP:600-604`).
    pub fn set_edit_focus(&mut self) {
        unsafe { generated::MessageListClass::Set_Edit_Focus(&mut *self.raw) }
    }

    /// `Has_Edit_Focus(void)` (`MSGLIST.CPP:616-625`).
    pub fn has_edit_focus(&mut self) -> bool {
        unsafe { generated::MessageListClass::Has_Edit_Focus(&mut *self.raw) }
    }

    /// `Manage(void)` (`MSGLIST.CPP:904-967`): the timeout sweep. Returns
    /// whether the list changed.
    pub fn manage(&mut self) -> i32 {
        unsafe { generated::MessageListClass::Manage(&mut *self.raw) }
    }

    /// `Input(KeyNumType & input)` (`MSGLIST.CPP:969-1112`). `key` is the
    /// in/out reference the shipped signature takes; it is zeroed on
    /// rejection.
    pub fn input(&mut self, key: &mut i32) -> i32 {
        unsafe { generated::MessageListClass::Input(&mut *self.raw, key) }
    }

    /// `Draw(void)` (`MSGLIST.CPP:1114-1162`).
    pub fn draw(&mut self) {
        unsafe { generated::MessageListClass::Draw(&mut *self.raw) }
    }

    /// `Num_Messages(void)` (`MSGLIST.CPP:1164-1192`).
    pub fn num_messages(&self) -> i32 {
        unsafe {
            generated::MessageListClass::Num_Messages(
                &*self.raw as *const generated::MessageListClass
                    as *mut generated::MessageListClass,
            )
        }
    }

    /// `Set_Width(int width)` (`MSGLIST.CPP:1194-1223`).
    pub fn set_width(&mut self, width: i32) {
        unsafe { generated::MessageListClass::Set_Width(&mut *self.raw, width) }
    }

    /// The labels' text in list order, walked through the shipped
    /// `GadgetClass` links. The list owns the storage.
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
    /// `~MessageListClass()` (`MSGLIST.CPP:109-112`):
    /// `Init(0,0,0,0,0,0,0,0,0,0)` removes every label.
    fn drop(&mut self) {
        unsafe { generated::MessageListClass::destroy(&mut *self.raw) }
    }
}

// ---------------------------------------------------------------------------
// The display record, the tick the timeout arithmetic reads, the remap table
// and the mouse-hide gate.
// ---------------------------------------------------------------------------

/// The current `msgliststub.cpp` display and `On_Message` record.
pub fn record() -> MsgRecord {
    unsafe { *generated::msglist_record_get() }
}

pub fn reset_record() {
    unsafe { generated::msglist_record_reset() }
}

/// Clear the gadget focus global. The generated label frees clear focus
/// before dropping a focused label, so this is test isolation only: it
/// also drops focus a test may have set on a label it still owns.
pub fn reset_focus() {
    unsafe { *generated::Focused_5_get_mut() = std::ptr::null_mut() }
}

/// Set `TickCount`, the shipped timer conversion the timeout arithmetic uses
/// (`MSGLIST.CPP:1071`).
pub fn set_tick(value: u32) {
    unsafe { generated::msglist_set_tick(value) }
}

/// The `ColorRemaps[index].Color` byte the label stores a pointer into.
pub fn color_remap(index: i32) -> u32 {
    unsafe { generated::msglist_color_remap(index) }
}

/// Make `Draw` take the mouse-hide path (`LogicPage == &SeenBuff`) or skip it.
pub fn set_logic_page(visible: bool) {
    unsafe { generated::msglist_set_logic_page(visible) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_msglist_create() -> *mut MessageList {
    Box::into_raw(Box::new(MessageList::new()))
}

/// # Safety
/// `list` must come from `cnc_msglist_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_destroy(list: *mut MessageList) {
    if !list.is_null() {
        drop(Box::from_raw(list));
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_msglist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_init(
    list: *mut MessageList,
    x: i32,
    y: i32,
    max_msg: i32,
    maxchars: i32,
    height: i32,
    edit_x: i32,
    edit_y: i32,
    overflow_on: i32,
    over_start: i32,
    over_end: i32,
    width: i32,
) {
    (*list).init(
        x,
        y,
        max_msg,
        maxchars,
        height,
        edit_x,
        edit_y,
        overflow_on,
        over_start,
        over_end,
        width,
    );
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_reset(list: *mut MessageList) {
    (*list).reset();
}

/// # Safety
/// `list` must be live; `name` may be null; `txt` must be a NUL-terminated C
/// string for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_add_message(
    list: *mut MessageList,
    name: *const c_char,
    id: i32,
    txt: *const c_char,
    color: i32,
    style: i32,
    timeout: i32,
) -> i32 {
    (!generated::MessageListClass::Add_Message(
        &mut *(*list).raw,
        name,
        id,
        txt,
        color,
        style as u16,
        timeout,
    )
    .is_null()) as i32
}

/// # Safety
/// `list` must be live; `txt` must be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_get_message(list: *mut MessageList, id: i32) -> *mut c_char {
    generated::MessageListClass::Get_Message(&mut *(*list).raw, id)
}

/// # Safety
/// `list` must be live; `name` may be null; `txt` must be a NUL-terminated C
/// string.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_concat_message(
    list: *mut MessageList,
    name: *const c_char,
    id: i32,
    txt: *const c_char,
    timeout: i32,
) -> i32 {
    generated::MessageListClass::Concat_Message(&mut *(*list).raw, name, id, txt, timeout)
}

/// # Safety
/// `list` must be live; `buffer` must be a writable NUL-terminated C string
/// that outlives the edit line.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_add_edit(
    list: *mut MessageList,
    color: i32,
    style: i32,
    buffer: *mut c_char,
    cursor: i32,
    width: i32,
) -> i32 {
    (!generated::MessageListClass::Add_Edit(
        &mut *(*list).raw,
        color,
        style as u16,
        buffer,
        cursor as c_char,
        width,
    )
    .is_null()) as i32
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_remove_edit(list: *mut MessageList) {
    generated::MessageListClass::Remove_Edit(&mut *(*list).raw);
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_get_edit_buf(list: *mut MessageList) -> *mut c_char {
    generated::MessageListClass::Get_Edit_Buf(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_get_overflow_buf(list: *mut MessageList) -> *mut c_char {
    generated::MessageListClass::Get_Overflow_Buf(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_is_edit(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Is_Edit(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_set_edit_color(list: *mut MessageList, color: i32) {
    generated::MessageListClass::Set_Edit_Color(&mut *(*list).raw, color);
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_set_edit_focus(list: *mut MessageList) {
    generated::MessageListClass::Set_Edit_Focus(&mut *(*list).raw);
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_has_edit_focus(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Has_Edit_Focus(&mut *(*list).raw) as i32
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_manage(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Manage(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live; `key` must point to a writable `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_input(list: *mut MessageList, key: *mut i32) -> i32 {
    generated::MessageListClass::Input(&mut *(*list).raw, key)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_draw(list: *mut MessageList) {
    generated::MessageListClass::Draw(&mut *(*list).raw);
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_num_messages(list: *mut MessageList) -> i32 {
    generated::MessageListClass::Num_Messages(&mut *(*list).raw)
}

/// # Safety
/// `list` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_msglist_set_width(list: *mut MessageList, width: i32) {
    generated::MessageListClass::Set_Width(&mut *(*list).raw, width);
}

#[no_mangle]
pub extern "C" fn cnc_msglist_record() -> *const MsgRecord {
    unsafe { generated::msglist_record_get() }
}

#[no_mangle]
pub extern "C" fn cnc_msglist_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_msglist_set_tick(value: u32) {
    set_tick(value);
}

#[no_mangle]
pub extern "C" fn cnc_msglist_set_logic_page(visible: i32) {
    set_logic_page(visible != 0);
}
