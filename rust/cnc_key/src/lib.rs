//! `WWKeyboardClass` — `REDALERT/KEY.CPP`, translated.
//!
//! One class and one circular buffer. `REDALERT/KEY.CPP` and
//! `REDALERT/KEYBOARD.CPP` are the same `WWKeyboardClass` written twice in the
//! shipped tree (the second copy also owns the `_Kbd` global and the live
//! `Message_Handler`); they duplicated every member. This crate is the `key`
//! unit's copy — **190 own live lines**, one class, which is the class the file
//! defines — and `cnc_keyboard` is the second copy, re-exporting this one
//! rather than carrying a second `WWKeyboardClass` (two Rust types with one
//! name would make every harness ambiguous).
//!
//! What the class is:
//!
//! * a **256-slot ring** of `u16` key codes, `Head`/`Tail` indices, one slot
//!   kept free so 255 codes fit (`Buffer` itself is 256 entries; see
//!   `BUFFER`);
//! * a **256-byte `KeyState`** array, which `To_ASCII` briefly fills with
//!   `0x80` for the modifier bits a key code carries before handing it to
//!   `ToAscii`;
//! * the **Windows message feed**: `Fill_Buffer_From_System` drains the message
//!   queue through `PeekMessage`/`GetMessage`/`DispatchMessage`, and the
//!   dispatched `WM_*` messages come back through `Message_Handler`, which
//!   turns them into keys (`Put_Key_Message`) and mouse coordinates
//!   (`Put_Mouse_Message`).
//!
//! **The wall this unit was recorded against is the Win32 surface**, and it is
//! not a logic wall: `GetKeyState`, `ToAscii`, `MapVirtualKey`,
//! `GetAsyncKeyState` and the message pump are *declared* by
//! `cpp/win32shim/windows.h` and *implemented by the harness* under the same
//! names, so the differential runs the shipped class and this translation
//! against one keyboard/message state.
//!
//! One detail the shipped API carries and the translator cannot infer:
//! `ToAscii` writes **characters**, not bytes — the shipped call casts
//! `char buffer[10]` to `(LPWORD)`. The extraction declares it `short
//! buffer[10]` so the width is right, and `To_ASCII` narrows the first
//! character to `char` on the way out, which is what `return(buffer[0])` does.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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

pub use generated::*;

// ---------------------------------------------------------------------------
// Safe wrappers over the translated unit.
// ---------------------------------------------------------------------------

impl WWKeyboardClass {
    /// The ring is empty when the two indices meet.
    pub fn is_buffer_empty(&self) -> bool {
        unsafe { Self::Is_Buffer_Empty(self) }
    }

    /// The ring is full when `Tail + 1` has come round to `Head` — one slot is
    /// always kept free, so 255 codes fit in a 256-entry buffer.
    pub fn is_buffer_full(&self) -> bool {
        unsafe { Self::Is_Buffer_Full(self) }
    }

    /// The free elements, counting the kept-free slot as used: a fresh ring
    /// answers `255`.
    pub fn room(&self) -> i32 {
        unsafe { Self::Available_Buffer_Room(self) }
    }

    /// Queue a code. False means the ring is full.
    pub fn put(&mut self, key: u16) -> bool {
        unsafe { Self::Put(self, key) }
    }

    /// The next code without removing it, or `0` when the ring is empty.
    pub fn peek(&self) -> u16 {
        unsafe { Self::Peek_Element(self) }
    }

    /// Remove and answer the next code, or `0` when the ring is empty.
    pub fn fetch(&mut self) -> u16 {
        unsafe { Self::Fetch_Element(self) }
    }

    /// Queue a key message the way the message loop does: the modifier bits
    /// are added from `GetKeyState`, unless the key is a mouse button.
    pub fn put_key_message(&mut self, vk_key: u16, release: bool) -> bool {
        unsafe { Self::Put_Key_Message(self, vk_key, release) }
    }

    /// Queue a mouse event: the button, then the two coordinates, all three or
    /// none. Refused when fewer than three slots are free or the key is not a
    /// mouse button.
    pub fn put_mouse_message(&mut self, key: u16, x: i32, y: i32, release: bool) -> bool {
        unsafe { Self::Put_Mouse_Message(self, key, x, y, release) }
    }

    /// Is the key currently held down, as `GetAsyncKeyState` reports it?
    pub fn down(&self, key: u16) -> bool {
        unsafe { Self::Down(self as *const Self as *mut Self, key) }
    }

    /// Translate a queued key code into ASCII, or `\0` when it has none.
    pub fn to_ascii(&mut self, key: u16) -> i8 {
        unsafe { Self::To_ASCII(self, key) }
    }

    /// Fill from the message queue, then answer the next code (or `0`): the
    /// shipped `Check`, which the pump calls from `Get` and `Buff_Get`.
    pub fn check(&mut self) -> u16 {
        unsafe { Self::Check(self) }
    }

    /// Block until a code is queued, then take it.
    pub fn get(&mut self) -> u16 {
        unsafe { Self::Get(self) }
    }

    /// Drop everything queued.
    pub fn clear(&mut self) {
        unsafe { Self::Clear(self) }
    }

    /// Feed one window message in, as the shipped `Message_Handler` does.
    pub fn message_handler(
        &mut self,
        window: *mut std::ffi::c_void,
        message: u32,
        w_param: u32,
        l_param: i64,
    ) -> bool {
        unsafe { Self::Message_Handler(self, window, message, w_param, l_param) }
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------
//
// `KEY.H`'s members are C++ methods, so the harness cannot call them across the
// Rust boundary directly. These are thin, one per member the harness compares;
// the class itself is the only state (allocated once per `create`).

/// A `WWKeyboardClass`, owned by the caller.
pub struct KeyHandle(WWKeyboardClass);

#[no_mangle]
pub unsafe extern "C" fn cnc_key_create() -> *mut KeyHandle {
    Box::into_raw(Box::new(KeyHandle(WWKeyboardClass::default())))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_destroy(handle: *mut KeyHandle) {
    drop(Box::from_raw(handle));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_room(handle: *mut KeyHandle) -> i32 {
    (*handle).0.room()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_empty(handle: *mut KeyHandle) -> i32 {
    (*handle).0.is_buffer_empty() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_full(handle: *mut KeyHandle) -> i32 {
    (*handle).0.is_buffer_full() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_put(handle: *mut KeyHandle, key: u16) -> i32 {
    (*handle).0.put(key) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_peek(handle: *mut KeyHandle) -> u16 {
    (*handle).0.peek()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_fetch(handle: *mut KeyHandle) -> u16 {
    (*handle).0.fetch()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_check(handle: *mut KeyHandle) -> u16 {
    (*handle).0.check()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_get(handle: *mut KeyHandle) -> u16 {
    (*handle).0.get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_put_key_message(
    handle: *mut KeyHandle,
    key: u16,
    release: i32,
) -> i32 {
    (*handle).0.put_key_message(key, release != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_put_mouse_message(
    handle: *mut KeyHandle,
    key: u16,
    x: i32,
    y: i32,
    release: i32,
) -> i32 {
    (*handle).0.put_mouse_message(key, x, y, release != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_to_ascii(handle: *mut KeyHandle, key: u16) -> i8 {
    (*handle).0.to_ascii(key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_down(handle: *mut KeyHandle, key: u16) -> i32 {
    (*handle).0.down(key) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_clear(handle: *mut KeyHandle) {
    (*handle).0.clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_message_handler(
    handle: *mut KeyHandle,
    message: u32,
    w_param: u32,
    l_param: i64,
) -> i32 {
    (*handle)
        .0
        .message_handler(std::ptr::null_mut(), message, w_param, l_param) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_mouse_x(handle: *mut KeyHandle) -> i32 {
    (*handle).0.MouseQX
}

#[no_mangle]
pub unsafe extern "C" fn cnc_key_mouse_y(handle: *mut KeyHandle) -> i32 {
    (*handle).0.MouseQY
}
