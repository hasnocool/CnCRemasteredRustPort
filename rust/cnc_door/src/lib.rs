//! `DoorClass` — `REDALERT/DOOR.CPP`, translated.
//!
//! A door is a state machine: closed, opening, open, closing. It is driven by a
//! `StageClass` that counts frames, which in turn is driven by a countdown timer
//! whose clock is the game's frame counter. Every transition is checked from
//! `AI()`, which the game calls once per frame.
//!
//! The interesting part is the arithmetic the door does to answer "which
//! animation frame is showing?". While opening, the frame climbs from zero to
//! `Stages - 1`; while closing it descends, because `Door_Stage()` subtracts the
//! stage count from `Stages - 1`. On the way up the door is blacked out when the
//! stage runs out (`AI()` calls `Set_Rate(0)`); on the way down the same thing
//! happens, so a door never moves past its last full frame.
//!
//! This module was blocked by two things, both measured and both solved:
//!
//! 1. **A C++ defect in the vendor header.** `FTIMER.H`'s `TTimerClass<T>` and
//!    `CDTimerClass<T>` derive from `BasicTimerClass<T>` and reach its
//!    `Started` and `Timer` members unqualified. A dependent base's members
//!    must be reached through `this->`, and no conforming compiler accepts the
//!    shipped spelling — clang reported 18 errors, all of the same shape:
//!    `ftimer.h:317:6: error: use of undeclared identifier 'Started'`. The
//!    pre-pass qualifies exactly the 16 lines the compiler names.
//! 2. **`<conio.h>`, the DOS console header.** `JSHELL.H` reaches it for the
//!    `getch`/`kbhit` its keyboard class uses, and `DOOR.CPP` uses neither. So
//!    the closure stub supplies `FrameTimerClass` and the `Frame` global
//!    instead — two spellings, the way `facingstub.h` supplies `ABS`.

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

/// The game's frame counter, which `CONQUER.CPP` increments once per frame and
/// every timer is measured against.
///
/// cpp2rust lowers the shipped `extern long Frame` into a `OnceLock`-held
/// static, so the wrapper reads and writes it there rather than keeping a second
/// copy -- which would leave the timers counting against a clock nobody is
/// advancing.
pub fn frame() -> i64 {
    unsafe { (*generated::Frame_0_get()).into() }
}

/// Advance the game's frame counter, the way `CONQUER.CPP` does.
pub fn set_frame(frame: i64) {
    unsafe { *generated::Frame_0_get_mut() = frame as i32 }
}

/// A door, with its stage and its clock.
#[derive(Clone)]
pub struct Door {
    inner: DoorClass,
}

impl Door {
    /// A brand-new closed door: no stages, redraw not requested.
    pub fn new() -> Self {
        let mut d = Door {
            inner: unsafe { std::mem::zeroed() },
        };
        // The shipped default constructor, not the no-init one: the no-init one
        // leaves `State`, `Stages` and `IsToRedraw` uninitialised, and a door
        // whose state is uninitialised neither opens nor answers a stage.
        unsafe {
            DoorClass::construct_0(&raw mut d.inner);
        }
        d
    }

    /// The door's stage driver, so a caller can reset the clock by hand.
    pub fn stage(&self) -> i32 {
        unsafe { StageClass::Fetch_Stage(&raw const self.inner.Control) }
    }

    /// Set the stage driver's clock, which is how the game re-syncs a door
    /// after a load.
    pub fn set_stage(&mut self, stage: i32) {
        unsafe { StageClass::Set_Stage(&raw mut self.inner.Control, stage) }
    }

    /// The rate the door is currently advancing at, in frames per stage.
    pub fn rate(&self) -> i32 {
        unsafe { StageClass::Fetch_Rate(&raw const self.inner.Control) }
    }

    /// Is the door redraw requested? `AI()` sets this every frame the stage
    /// changed, and the caller clears it by `clear_redraw_flag()`.
    pub fn time_to_redraw(&mut self) -> bool {
        unsafe { DoorClass::Time_To_Redraw(&raw mut self.inner) }
    }

    /// Clear the redraw request, the way the renderer does before drawing.
    pub fn clear_redraw_flag(&mut self) {
        unsafe { DoorClass::Clear_Redraw_Flag(&raw mut self.inner) }
    }

    /// Is the door opening?
    pub fn is_door_opening(&self) -> bool {
        unsafe { DoorClass::Is_Door_Opening(&raw const self.inner) }
    }

    /// Is the door closing?
    pub fn is_door_closing(&self) -> bool {
        unsafe { DoorClass::Is_Door_Closing(&raw const self.inner) }
    }

    /// Is the door fully open?
    pub fn is_door_open(&self) -> bool {
        unsafe { DoorClass::Is_Door_Open(&raw const self.inner) }
    }

    /// Is the door fully closed?
    pub fn is_door_closed(&self) -> bool {
        unsafe { DoorClass::Is_Door_Closed(&raw const self.inner) }
    }

    /// Open the door: `rate` frames per stage, `stages` animation frames total.
    ///
    /// Returns whether the door actually started opening. A closed or a closing
    /// door does; an opening or an open one does not, which is what stops a
    /// second request from restarting a door that is already on its way.
    pub fn open_door(&mut self, rate: i32, stages: i32) -> bool {
        unsafe { DoorClass::Open_Door(&raw mut self.inner, rate, stages) }
    }

    /// Close the door: the mirror of `open_door`.
    pub fn close_door(&mut self, rate: i32, stages: i32) -> bool {
        unsafe { DoorClass::Close_Door(&raw mut self.inner, rate, stages) }
    }

    /// The animation frame the door is currently showing.
    ///
    /// This is the number the game indexes its door artwork with, and it is
    /// where the two directions differ: opening climbs `0..stages-1`, closing
    /// descends by subtracting the stage count from `stages - 1`. A closed door
    /// is always frame 0.
    pub fn door_stage(&self) -> i32 {
        unsafe { DoorClass::Door_Stage(&raw const self.inner) }
    }

    /// Run one frame of the door's logic, which the game does once per frame.
    ///
    /// The stage may or may not have advanced — `Graphic_Logic()` only fires
    /// when the countdown timer has expired and the rate is non-zero — and when
    /// it does, the door may reach its last frame and stop.
    pub fn ai(&mut self) {
        unsafe { DoorClass::AI(&raw mut self.inner) }
    }

    /// The stage driver on its own, so a test can drive the clock directly.
    pub fn control(&self) -> &StageClass {
        &self.inner.Control
    }
}

/// Every `DoorClass` state the shipped `DOOR.H` carries, so a numbering change
/// shows up here rather than as a silently wrong animation frame.
pub mod state {
    use super::generated::*;
    pub const IS_CLOSED: anon_1 = anon_1_IS_CLOSED;
    pub const IS_OPENING: anon_1 = anon_1_IS_OPENING;
    pub const IS_OPEN: anon_1 = anon_1_IS_OPEN;
    pub const IS_CLOSING: anon_1 = anon_1_IS_CLOSING;
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// The frame counter the timers are measured against. The harness advances it
/// the way `CONQUER.CPP` does.
#[no_mangle]
pub unsafe extern "C" fn cnc_door_set_frame(frame: i64) {
    set_frame(frame)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_make_door() -> *mut Door {
    Box::into_raw(Box::new(Door::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_free_door(d: *mut Door) {
    if !d.is_null() {
        drop(Box::from_raw(d));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_stage(d: *const Door) -> i32 {
    (*d).stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_rate(d: *const Door) -> i32 {
    (*d).rate()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_door_stage(d: *const Door) -> i32 {
    (*d).door_stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_is_opening(d: *const Door) -> i32 {
    (*d).is_door_opening() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_is_closing(d: *const Door) -> i32 {
    (*d).is_door_closing() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_is_open(d: *const Door) -> i32 {
    (*d).is_door_open() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_is_closed(d: *const Door) -> i32 {
    (*d).is_door_closed() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_ai(d: *mut Door) {
    (*d).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_time_to_redraw(d: *mut Door) -> i32 {
    (*d).time_to_redraw() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_clear_redraw_flag(d: *mut Door) {
    (*d).clear_redraw_flag()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_open_door(d: *mut Door, rate: i32, stages: i32) -> i32 {
    (*d).open_door(rate, stages) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_close_door(d: *mut Door, rate: i32, stages: i32) -> i32 {
    (*d).close_door(rate, stages) as i32
}

#[test]
fn the_crate_is_wired() {
    let mut d = Door::new();
    assert!(d.is_door_closed());
    assert!(d.open_door(2, 5));
    assert!(d.is_door_opening());
}
