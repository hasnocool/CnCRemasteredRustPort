//! `WWKeyboardClass` from `REDALERT/KEYBOARD.CPP` — the twin of `cnc_key`.
//!
//! `KEYBOARD.CPP` and `KEY.CPP` are the same class written twice in the shipped
//! tree. `cnc_key` is the `KEY.CPP` copy (190 own live lines); this crate is
//! the `KEYBOARD.CPP` copy (241 own live lines), and it **re-exports
//! `cnc_key`'s class** rather than carrying a second Rust type with the same
//! name. `KEYBOARD.CPP` and `KEY.CPP` agree on the whole ring: the 256-slot
//! `u16` buffer, the 256-byte `KeyState`, `Put`/`Check`/`Get`/`Fetch_Element`/
//! `Peek_Element`/`Put_Element`/`Is_Buffer_Full`/`Is_Buffer_Empty`/
//! `Fill_Buffer_From_System`/`Put_Key_Message`/`To_ASCII`/`Down` are the same
//! bodies in both files. Translating them twice would create two `WWKeyboardClass`
//! types whose harnesses could not share a buffer, so the shared bodies live in
//! `cnc_key` and this crate supplies the three places the two files differ:
//!
//! * **`Clear`** (`KEYBOARD.CPP:375-378`): the `KEYBOARD.CPP` copy only sets
//!   `Head = Tail`. The `KEY.CPP` copy pumps the message queue twice around
//!   that assignment. `keyboard_clear` is the former: it drains the ring
//!   without touching the Win32 message queue, which is observable through the
//!   scripted `PeekMessage` counter.
//! * **`Message_Handler`** (`KEYBOARD.CPP:381-466`): this copy is live and
//!   returns `void`. It turns `WM_*KEY*` into `Put_Key_Message`, and the three
//!   mouse buttons into `Put_Key_Message` followed by the two packed
//!   coordinates; a double click queues the button twice. `KEY.CPP`'s copy is
//!   `#if (0)` and answers `false`, so the live body is here, on top of
//!   `cnc_key`'s public `put_key_message`/`put`.
//! * the constructor's `_Kbd = this` (`KEYBOARD.CPP:72`). `_Kbd` is a
//!   process-global pointer the game sets; it is not part of the ring and the
//!   differential harness does not read it, so it stays unmodelled rather than
//!   becoming a second global the two crates would disagree about.
//!
//! `KEYBOARD.CPP` has no `Put_Mouse_Message` and no `Available_Buffer_Room`;
//! `cnc_key` carries them because `KEY.CPP` does. Re-exporting the class
//! therefore exposes two members this file does not define. They are extra API,
//! not a behaviour difference, and the harness only drives the members
//! `KEYBOARD.H` declares.

#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

#[allow(ambiguous_glob_reexports)]
pub use cnc_key::*;
pub use cnc_key::{
    DispatchMessage, GetAsyncKeyState, GetKeyState, GetMessage, MapVirtualKey, PeekMessage,
    Stop_Execution, ToAscii, TranslateMessage, WWKeyboardClass, cnc_script_get_len,
    cnc_script_last, cnc_script_pump, cnc_script_reset, cnc_script_set_ascii,
    cnc_script_set_async, cnc_script_set_key, cnc_script_set_map, cnc_script_set_message,
    cnc_script_set_queue,
};

// The Win32 message and virtual-key values `KEYBOARD.CPP:381-466` switches on,
// from `cpp/win32shim/windows.h` (the same declarations the shipped build uses).
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_RBUTTONDBLCLK: u32 = 0x0206;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MBUTTONUP: u32 = 0x0208;
const WM_MBUTTONDBLCLK: u32 = 0x0209;

const VK_LBUTTON: u16 = 0x01;
const VK_RBUTTON: u16 = 0x02;
const VK_MBUTTON: u16 = 0x04;
const VK_SCROLL: u32 = 0x91;

/// `WWKeyboardClass::Clear` from `KEYBOARD.CPP:375-378`: `Head = Tail`.
///
/// The `KEY.CPP` twin pumps the message queue twice around that assignment;
/// this copy does not. Draining the ring one code at a time reaches the same
/// `Head == Tail` state and leaves `MouseQX`/`MouseQY` alone, so the observable
/// ring is the shipped one and the message queue is untouched.
pub fn keyboard_clear(keyboard: &mut WWKeyboardClass) {
    while !keyboard.is_buffer_empty() {
        keyboard.fetch();
    }
}

/// `WWKeyboardClass::Message_Handler` from `KEYBOARD.CPP:381-466`.
///
/// Returns nothing, as this copy does. `l_param` is the Win32 message's long
/// parameter; the low and high words are queued after a mouse-button code,
/// exactly as the shipped `Put(LOWORD(lParam))` / `Put(HIWORD(lParam))` pair.
pub fn keyboard_message_handler(
    keyboard: &mut WWKeyboardClass,
    message: u32,
    w_param: u32,
    l_param: i64,
) {
    let low = (l_param as u64 & 0xFFFF) as u16;
    let high = ((l_param as u64 >> 16) & 0xFFFF) as u16;
    match message {
        WM_SYSKEYDOWN | WM_KEYDOWN => {
            if w_param == VK_SCROLL {
                // `Stop_Execution` is the shipped `extern "C"` hook; `cnc_key`
                // carries the no-op definition the harness links.
                unsafe {
                    Stop_Execution();
                }
            } else {
                keyboard.put_key_message(w_param as u16, false);
            }
        }
        WM_SYSKEYUP | WM_KEYUP => {
            keyboard.put_key_message(w_param as u16, true);
        }
        WM_LBUTTONDOWN => {
            keyboard.put_key_message(VK_LBUTTON, false);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_LBUTTONUP => {
            keyboard.put_key_message(VK_LBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_LBUTTONDBLCLK => {
            keyboard.put_key_message(VK_LBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
            keyboard.put_key_message(VK_LBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_MBUTTONDOWN => {
            keyboard.put_key_message(VK_MBUTTON, false);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_MBUTTONUP => {
            keyboard.put_key_message(VK_MBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_MBUTTONDBLCLK => {
            keyboard.put_key_message(VK_MBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
            keyboard.put_key_message(VK_MBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_RBUTTONDOWN => {
            keyboard.put_key_message(VK_RBUTTON, false);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_RBUTTONUP => {
            keyboard.put_key_message(VK_RBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        WM_RBUTTONDBLCLK => {
            keyboard.put_key_message(VK_RBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
            keyboard.put_key_message(VK_RBUTTON, true);
            keyboard.put(low);
            keyboard.put(high);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

/// A `WWKeyboardClass` owned by the caller.
pub struct KeyboardHandle(WWKeyboardClass);

#[no_mangle]
pub extern "C" fn cnc_keyboard_create() -> *mut KeyboardHandle {
    Box::into_raw(Box::new(KeyboardHandle(WWKeyboardClass::default())))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_destroy(handle: *mut KeyboardHandle) {
    drop(Box::from_raw(handle));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_empty(handle: *mut KeyboardHandle) -> i32 {
    (*handle).0.is_buffer_empty() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_full(handle: *mut KeyboardHandle) -> i32 {
    (*handle).0.is_buffer_full() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_put(handle: *mut KeyboardHandle, key: u16) -> i32 {
    (*handle).0.put(key) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_peek(handle: *mut KeyboardHandle) -> u16 {
    (*handle).0.peek()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_fetch(handle: *mut KeyboardHandle) -> u16 {
    (*handle).0.fetch()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_check(handle: *mut KeyboardHandle) -> u16 {
    (*handle).0.check()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_get(handle: *mut KeyboardHandle) -> u16 {
    (*handle).0.get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_put_key_message(
    handle: *mut KeyboardHandle,
    key: u16,
    release: i32,
) -> i32 {
    (*handle).0.put_key_message(key, release != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_to_ascii(handle: *mut KeyboardHandle, key: u16) -> i8 {
    (*handle).0.to_ascii(key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_down(handle: *mut KeyboardHandle, key: u16) -> i32 {
    (*handle).0.down(key) as i32
}

/// `KEYBOARD.CPP:375-378`'s `Clear`, not `KEY.CPP`'s.
#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_clear(handle: *mut KeyboardHandle) {
    keyboard_clear(&mut (*handle).0);
}

/// `KEYBOARD.CPP:381-466`'s live `Message_Handler`.
#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_message_handler(
    handle: *mut KeyboardHandle,
    message: u32,
    w_param: u32,
    l_param: i64,
) {
    keyboard_message_handler(&mut (*handle).0, message, w_param, l_param);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_mouse_x(handle: *mut KeyboardHandle) -> i32 {
    (*handle).0.MouseQX
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyboard_mouse_y(handle: *mut KeyboardHandle) -> i32 {
    (*handle).0.MouseQY
}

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
    use crate::postfix::*;
    include!("generated.rs");
}
pub use generated::*;
