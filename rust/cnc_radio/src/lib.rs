//! `RadioClass` from `REDALERT/RADIO.CPP` / `RADIO.H`.
//!
//! `RADIO.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`:
//! **91 own live lines** and the two `*Class` names its own lines spell are
//! `RadioClass` and its base `MissionClass`. The unit's live bodies are the
//! message table and four methods -- `Receive_Message`, both
//! `Transmit_Message` overloads and `Limbo`. `Debug_Dump` sits behind
//! `#ifdef CHEAT_KEYS`, which nothing defines, so it is not in the shipped
//! build and is not here.
//!
//! **The message table is complete.** `RADIO_COUNT` is 34 -- the count of
//! `REDALERT/DEFINES.H`'s `RadioMessageType` enumerators -- and the initialiser
//! spells **34** strings, one per slot: `RADIO_CANT` is "Circumstances prevent
//! success." and `RADIO_ALL_DONE` is "All done with the request." where the
//! Tiberian Dawn twin has `RADIO_KICK`/`RADIO_PUNCH`/`RADIO_PREPARE_TO_BOX` and
//! leaves two slots null.
//!
//! **The history is three deep.** `Receive_Message` keeps `Old[0..3]`, newest
//! first, and does not shift when the incoming message repeats `Old[0]`; the
//! Tiberian Dawn twin keeps a single `LastMessage`.
//!
//! `MissionClass` has no `Receive_Message` or `Limbo` of its own; both
//! qualified calls resolve up to `ObjectClass`. `radiostub.h` flattens the
//! reached surface -- the `Strength`/`IsInLimbo`/`IsToDisplay` fields, the
//! verbose `RADIO_REDRAW`/render answer, and the `GameActive`/`IsInLimbo` guard
//! of `Limbo` -- with `Mark` recorded instead of drawing. The two globals the
//! unit reaches, `GameActive` and `LParam`, are defined in the generated module.
//!
//! The wire values of the messages this module names, read off the shipped
//! enum and pinned by the parity test:
//!
//! | enumerator | value |
//! |---|---|
//! | `RADIO_STATIC` | 0 |
//! | `RADIO_ROGER` | 1 |
//! | `RADIO_HELLO` | 2 |
//! | `RADIO_OVER_OUT` | 3 |
//! | `RADIO_NEGATIVE` | 10 |
//! | `RADIO_REDRAW` | 13 |
//! | `RADIO_CANT` | 30 |
//! | `RADIO_ALL_DONE` | 31 |
//! | `RADIO_NEED_REPAIR` | 32 |
//! | `RADIO_ON_DEPOT` | 33 |
//! | `RADIO_COUNT` | 34 |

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::RadioMessageType;

/// `RADIO_STATIC`: "static (no message)". Also the value a fresh radio's
/// history holds.
pub const RADIO_STATIC: RadioMessageType = generated::RadioMessageType_RADIO_STATIC;
/// `RADIO_ROGER`: the affirmative answer.
pub const RADIO_ROGER: RadioMessageType = generated::RadioMessageType_RADIO_ROGER;
/// `RADIO_HELLO`: the contact request.
pub const RADIO_HELLO: RadioMessageType = generated::RadioMessageType_RADIO_HELLO;
/// `RADIO_OVER_OUT`: the conversation terminator.
pub const RADIO_OVER_OUT: RadioMessageType = generated::RadioMessageType_RADIO_OVER_OUT;
/// `RADIO_NEGATIVE`: "Am unable to comply."
pub const RADIO_NEGATIVE: RadioMessageType = generated::RadioMessageType_RADIO_NEGATIVE;
/// `RADIO_REDRAW`: the message the base `Receive_Message` answers with `ROGER`.
pub const RADIO_REDRAW: RadioMessageType = generated::RadioMessageType_RADIO_REDRAW;
/// `RADIO_CANT`: "Circumstances prevent success." -- Red Alert's message where
/// the twin has the hand-to-hand trio.
pub const RADIO_CANT: RadioMessageType = generated::RadioMessageType_RADIO_CANT;
/// `RADIO_ALL_DONE`: "All done with the request."
pub const RADIO_ALL_DONE: RadioMessageType = generated::RadioMessageType_RADIO_ALL_DONE;
/// `RADIO_COUNT`: the count of the enum's enumerators, 34 -- and the table's
/// bound.
pub const RADIO_COUNT: usize = generated::RadioMessageType_RADIO_COUNT as usize;

/// A radio: the three-deep message history, the object it is tuned to, and the
/// flattened `MissionClass` fields the reached bodies read.
#[repr(C)]
pub struct Radio {
    raw: generated::RadioClass,
}

impl Radio {
    /// `RadioClass(void)`: no radio contact and the three history slots at
    /// `RADIO_STATIC`. The base fields are zero: no strength, neither flag set,
    /// no recorded `Mark`.
    pub fn new() -> Self {
        let mut raw: generated::RadioClass = unsafe { std::mem::zeroed() };
        unsafe { generated::RadioClass::construct(&mut raw) };
        Self { raw }
    }

    /// `Strength`, which the `RADIO_HELLO` branch gates on.
    pub fn strength(&self) -> i16 {
        self.raw.Strength
    }

    /// Set `Strength`. A zero strength is a receiver that does not answer
    /// `RADIO_HELLO`.
    pub fn set_strength(&mut self, strength: i16) {
        self.raw.Strength = strength;
    }

    /// `Old[index]`: the newest message heard (`0`), or an older one. Returns
    /// `RADIO_STATIC` for an index outside the shipped three.
    pub fn old_message(&self, index: usize) -> RadioMessageType {
        self.raw.Old.get(index).copied().unwrap_or(RADIO_STATIC)
    }

    /// `IsInLimbo`.
    pub fn is_in_limbo(&self) -> bool {
        self.raw.IsInLimbo != 0
    }

    /// `IsToDisplay`, which the flattened base `Limbo` clears.
    pub fn is_to_display(&self) -> bool {
        self.raw.IsToDisplay != 0
    }

    /// The number of `Mark` calls the flattened base bodies made.
    pub fn mark_calls(&self) -> u32 {
        self.raw.MarkCalls
    }

    /// `In_Radio_Contact`: whether `Radio` is set.
    pub fn in_radio_contact(&self) -> bool {
        unsafe { generated::RadioClass::In_Radio_Contact(&self.raw) }
    }

    /// `Contact_With_Whom`, narrowed back to a `Radio` -- the shipped inline
    /// casts through `TechnoClass`, which adds nothing.
    pub fn radio_target(&self) -> *mut Radio {
        self.raw.Radio as *mut Radio
    }

    /// Set `Radio` directly, the way a test rig wires two radios together.
    pub fn set_radio(&mut self, target: *mut Radio) {
        self.raw.Radio = target as *mut generated::RadioClass;
    }

    /// `Radio_Off`: drop the contact.
    pub fn radio_off(&mut self) {
        unsafe { generated::RadioClass::Radio_Off(&mut self.raw) };
    }

    /// `Receive_Message`: the base carrier. It first records the message in the
    /// three-deep history (a repeat of `Old[0]` is not shifted in), then
    /// `RADIO_OVER_OUT` from the object it is tuned to answers `ROGER` and
    /// drops the contact; `RADIO_HELLO` from a live (`Strength`) object
    /// establishes one unless it is already talking to someone else
    /// (`RADIO_NEGATIVE`); everything else forwards to the flattened base,
    /// which answers `ROGER` only to `RADIO_REDRAW`.
    pub fn receive_message(
        &mut self,
        from: *mut Radio,
        message: RadioMessageType,
        param: &mut i64,
    ) -> RadioMessageType {
        let mut p = *param as i32;
        let r = unsafe {
            self.raw
                .Receive_Message(from as *mut generated::RadioClass, message, &mut p)
        };
        *param = p as i64;
        r
    }

    /// `Transmit_Message(message, param, to)`. A null `to` means the object it
    /// is already tuned to; no target at all answers `RADIO_STATIC`. `HELLO`
    /// first breaks any existing contact, then asks, and only a `ROGER` answer
    /// establishes the new one.
    pub fn transmit_message(
        &mut self,
        message: RadioMessageType,
        param: &mut i64,
        to: *mut Radio,
    ) -> RadioMessageType {
        let mut p = *param as i32;
        let r = unsafe {
            self.raw
                .Transmit_Message_7(message, &mut p, to as *mut generated::RadioClass)
        };
        *param = p as i64;
        r
    }

    /// `Transmit_Message(message, to)`: the overload that forwards the global
    /// `LParam` as the parameter.
    pub fn transmit_message_with_lparam(
        &mut self,
        message: RadioMessageType,
        to: *mut Radio,
    ) -> RadioMessageType {
        unsafe {
            self.raw
                .Transmit_Message_8(message, to as *mut generated::RadioClass)
        }
    }

    /// `Limbo`: break radio contact first (unless already in limbo), then the
    /// flattened base guard -- `GameActive` and not already limboed -- sets the
    /// two flags and answers true; anything else answers false.
    pub fn limbo(&mut self) -> bool {
        unsafe { self.raw.Limbo() }
    }
}

impl Default for Radio {
    fn default() -> Self {
        Self::new()
    }
}

/// `RadioClass::Messages`: the shipped table at slot `index`, or null past
/// `RADIO_COUNT`. Every shipped slot spells a string.
pub fn message(index: usize) -> *const std::ffi::c_char {
    if index >= RADIO_COUNT {
        return std::ptr::null();
    }
    unsafe { generated::Messages_2_get()[index] }
}

/// `RADIO_COUNT`, as the shipped table's bound reports it.
pub fn message_count() -> usize {
    RADIO_COUNT
}

/// `GameActive`, the global the flattened base `Limbo` guard reads.
pub fn set_game_active(active: bool) {
    unsafe { generated::GameActive_0 = active };
}

/// `GameActive`.
pub fn game_active() -> bool {
    unsafe { generated::GameActive_0 }
}

/// `LParam`, the default parameter of the second `Transmit_Message` overload.
pub fn set_lparam(value: i64) {
    unsafe { generated::LParam_1 = value as i32 };
}

/// `LParam`.
pub fn lparam() -> i64 {
    unsafe { generated::LParam_1 as i64 }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `RadioClass(void)`.
#[no_mangle]
pub extern "C" fn cnc_radio_create() -> *mut Radio {
    Box::into_raw(Box::new(Radio::new()))
}

/// # Safety
/// `handle` must come from `cnc_radio_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_destroy(handle: *mut Radio) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Strength`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_strength(handle: *const Radio) -> i32 {
    handle.as_ref().map_or(0, |r| r.strength() as i32)
}

/// Set `Strength`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_set_strength(handle: *mut Radio, strength: i32) {
    if let Some(r) = handle.as_mut() {
        r.set_strength(strength as i16);
    }
}

/// `Old[index]`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_old_message(handle: *const Radio, index: i32) -> i32 {
    match handle.as_ref() {
        Some(r) if index >= 0 => r.old_message(index as usize) as i32,
        _ => 0,
    }
}

/// `In_Radio_Contact`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_in_radio_contact(handle: *const Radio) -> i32 {
    handle
        .as_ref()
        .map_or(0, |r| i32::from(r.in_radio_contact()))
}

/// Whether `Radio` is the exact target handle.
///
/// # Safety
/// Both handles must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_radio_is(handle: *const Radio, target: *const Radio) -> i32 {
    match handle.as_ref() {
        Some(r) => i32::from(std::ptr::eq(r.radio_target(), target)),
        None => 0,
    }
}

/// `Radio_Off`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_radio_off(handle: *mut Radio) {
    if let Some(r) = handle.as_mut() {
        r.radio_off();
    }
}

/// Set `Radio`.
///
/// # Safety
/// Both handles must be live, or `target` null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_set_radio(handle: *mut Radio, target: *mut Radio) {
    if let Some(r) = handle.as_mut() {
        r.set_radio(target);
    }
}

/// `IsInLimbo`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_is_in_limbo(handle: *const Radio) -> i32 {
    handle.as_ref().map_or(0, |r| i32::from(r.is_in_limbo()))
}

/// `IsToDisplay`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_is_to_display(handle: *const Radio) -> i32 {
    handle.as_ref().map_or(0, |r| i32::from(r.is_to_display()))
}

/// The recorded `Mark` calls.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_mark_calls(handle: *const Radio) -> u32 {
    handle.as_ref().map_or(0, |r| r.mark_calls())
}

/// `Receive_Message`, with `param` passed in and out by pointer.
///
/// # Safety
/// `handle` must be live; `from` null or live; `param` non-null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_receive(
    handle: *mut Radio,
    from: *mut Radio,
    message: i32,
    param: *mut i64,
) -> i32 {
    let Some(r) = handle.as_mut() else { return 0 };
    let Some(p) = param.as_mut() else { return 0 };
    r.receive_message(from, message as u8, p) as i32
}

/// `Transmit_Message(message, param, to)`.
///
/// # Safety
/// `handle` must be live; `to` null or live; `param` non-null.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_transmit(
    handle: *mut Radio,
    message: i32,
    param: *mut i64,
    to: *mut Radio,
) -> i32 {
    let Some(r) = handle.as_mut() else { return 0 };
    let Some(p) = param.as_mut() else { return 0 };
    r.transmit_message(message as u8, p, to) as i32
}

/// `Transmit_Message(message, to)`, through the global `LParam`.
///
/// # Safety
/// `handle` must be live; `to` null or live.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_transmit_with_lparam(
    handle: *mut Radio,
    message: i32,
    to: *mut Radio,
) -> i32 {
    match handle.as_mut() {
        Some(r) => r.transmit_message_with_lparam(message as u8, to) as i32,
        None => 0,
    }
}

/// `Limbo`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_limbo(handle: *mut Radio) -> i32 {
    match handle.as_mut() {
        Some(r) => i32::from(r.limbo()),
        None => 0,
    }
}

/// `RADIO_COUNT`, the table's bound.
#[no_mangle]
pub extern "C" fn cnc_radio_message_count() -> u32 {
    RADIO_COUNT as u32
}

/// `Messages[index]`, null past the bound.
///
/// # Safety
/// The returned pointer is static; nothing frees it.
#[no_mangle]
pub unsafe extern "C" fn cnc_radio_message(index: i32) -> *const std::ffi::c_char {
    if index < 0 {
        return std::ptr::null();
    }
    message(index as usize)
}

/// `GameActive`.
#[no_mangle]
pub extern "C" fn cnc_radio_set_game_active(active: i32) {
    set_game_active(active != 0);
}

/// `LParam`.
#[no_mangle]
pub extern "C" fn cnc_radio_set_lparam(value: i64) {
    set_lparam(value);
}

/// `LParam`.
#[no_mangle]
pub extern "C" fn cnc_radio_lparam() -> i64 {
    lparam()
}
