//! `DoorClass` — `TIBERIANDAWN/DOOR.CPP`, translated.
//!
//! A door is a state machine: closed, opening, open, closing. It is driven by a
//! `StageClass` that counts frames. Every transition is checked from `AI()`,
//! which the game calls once per frame.
//!
//! The interesting part is the arithmetic the door does to answer "which
//! animation frame is showing?". While opening, the frame climbs from zero to
//! `Stages - 1`; while closing it descends, because `Door_Stage()` subtracts the
//! stage count from `Stages - 1`. On the way up the door is blacked out when the
//! stage runs out (`AI()` calls `Set_Rate(0)`); on the way down the same thing
//! happens, so a door never moves past its last full frame.
//!
//! **This is the Tiberian Dawn twin, and its stage clock is not Red Alert's.**
//! TD's `STAGE.H` carries `unsigned short Stage`, `unsigned char StageTimer` and
//! `unsigned char Rate`, and `Graphic_Logic()` decrements `StageTimer` once per
//! frame. Red Alert's stage drives a `CDTimerClass<FrameTimerClass>` whose clock
//! is the game-wide `Frame` counter. Carrying that machinery here would compile
//! and answer a different animation on every frame, so the pre-pass asserts it
//! is absent and the post-pass asserts the shipped widths:
//!
//! * `Stage` is 16 bits, so the stage counter wraps at 65535.
//! * `StageTimer`, `Rate` and `Stages` are 8 bits, so `Open_Door(rate, stages)`
//!   truncates the rate and `Stages` (which is `stages - 1`) the way the shipped
//!   C++ assignment does.
//! * `Set_Rate` takes an `unsigned char`, which is where that truncation lives.
//!
//! The one vocabulary note: `Graphic_Logic()` advances on the frame the byte
//! timer reaches zero, so a rate of `N` advances the stage once every `N`
//! frames -- the same cadence as Red Alert, by a different mechanism.
//!
//! The module was blocked only by the umbrella: `door.cpp` includes
//! `function.h`, which pulls in the whole object model, and the only name its
//! live lines reach is `StageClass`. The stub supplies `STAGE.H` and nothing
//! else. Unlike Red Alert's `FTIMER.H`, the TD copy has no dependent-base
//! defect: it is 88 lines and declares only `TCountDownTimerClass` with direct
//! member access. Measured: 0 compile errors before and after, 0 of Red Alert's
//! 16 qualification sites in range.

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

/// A door, with its stage driver and byte clock.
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
        unsafe {
            DoorClass::construct_0(&raw mut d.inner);
        }
        d
    }

    /// The stage the driver has counted to.
    pub fn stage(&self) -> i32 {
        unsafe { StageClass::Fetch_Stage(&raw const self.inner.Control) }
    }

    /// Seed the stage counter, which is how the game re-syncs a door after a
    /// load (`StageClass::Set_Stage`).
    pub fn set_stage(&mut self, stage: i32) {
        unsafe { StageClass::Set_Stage(&raw mut self.inner.Control, stage) }
    }

    /// The raw byte countdown, so a caller can see the TD clock directly.
    pub fn stage_timer(&self) -> i32 {
        self.inner.Control.StageTimer as i32
    }

    /// The rate the door is currently advancing at, in frames per stage.
    pub fn rate(&self) -> i32 {
        unsafe { StageClass::Fetch_Rate(&raw const self.inner.Control) }
    }

    /// The shipped `unsigned char Stages`, which is `stages - 1` from a request.
    pub fn stages(&self) -> i32 {
        self.inner.Stages as i32
    }

    /// Is a redraw requested? `AI()` sets this every frame the stage changed,
    /// and the caller clears it.
    pub fn time_to_redraw(&mut self) -> bool {
        unsafe { DoorClass::Time_To_Redraw(&raw mut self.inner) }
    }

    /// Clear the redraw request, the way the renderer does before drawing.
    pub fn clear_redraw_flag(&mut self) {
        unsafe { DoorClass::Clear_Redraw_Flag(&raw mut self.inner) }
    }

    /// Is the door opening?
    pub fn is_door_opening(&mut self) -> bool {
        unsafe { DoorClass::Is_Door_Opening(&raw mut self.inner) }
    }

    /// Is the door closing?
    pub fn is_door_closing(&mut self) -> bool {
        unsafe { DoorClass::Is_Door_Closing(&raw mut self.inner) }
    }

    /// Is the door fully open?
    pub fn is_door_open(&mut self) -> bool {
        unsafe { DoorClass::Is_Door_Open(&raw mut self.inner) }
    }

    /// Is the door fully closed?
    pub fn is_door_closed(&mut self) -> bool {
        unsafe { DoorClass::Is_Door_Closed(&raw mut self.inner) }
    }

    /// Open the door: `rate` frames per stage, `stages` animation frames total.
    ///
    /// Returns whether the door actually started opening. A closed or a closing
    /// door does; an opening or an open one does not.
    pub fn open_door(&mut self, rate: i32, stages: i32) -> bool {
        unsafe { DoorClass::Open_Door(&raw mut self.inner, rate, stages) }
    }

    /// Close the door: the mirror of `open_door`.
    pub fn close_door(&mut self, rate: i32, stages: i32) -> bool {
        unsafe { DoorClass::Close_Door(&raw mut self.inner, rate, stages) }
    }

    /// The animation frame the door is currently showing.
    ///
    /// Opening it is the stage count; closing it is `Stages - 1 - stage`; a
    /// closed door is frame 0; an open door is `Stages - 1`.
    pub fn door_stage(&self) -> i32 {
        unsafe { DoorClass::Door_Stage(&raw const self.inner) }
    }

    /// Run one frame of the door's logic.
    pub fn ai(&mut self) {
        unsafe { DoorClass::AI(&raw mut self.inner) }
    }

    /// The stage driver on its own, so a test can inspect the byte clock.
    pub fn control(&self) -> &StageClass {
        &self.inner.Control
    }
}

impl Default for Door {
    fn default() -> Self {
        Self::new()
    }
}

/// Every `DoorClass` state the shipped `DOOR.H` carries, so a numbering change
/// shows up here rather than as a silently wrong animation frame.
pub mod state {
    use super::generated::*;
    pub const IS_CLOSED: anon_0 = anon_0_IS_CLOSED;
    pub const IS_OPENING: anon_0 = anon_0_IS_OPENING;
    pub const IS_OPEN: anon_0 = anon_0_IS_OPEN;
    pub const IS_CLOSING: anon_0 = anon_0_IS_CLOSING;
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_make_door() -> *mut Door {
    Box::into_raw(Box::new(Door::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_free_door(d: *mut Door) {
    if !d.is_null() {
        drop(Box::from_raw(d));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_stage(d: *const Door) -> i32 {
    (*d).stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_stage_timer(d: *const Door) -> i32 {
    (*d).stage_timer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_rate(d: *const Door) -> i32 {
    (*d).rate()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_stages(d: *const Door) -> i32 {
    (*d).stages()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_door_stage(d: *const Door) -> i32 {
    (*d).door_stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_is_opening(d: *mut Door) -> i32 {
    (*d).is_door_opening() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_is_closing(d: *mut Door) -> i32 {
    (*d).is_door_closing() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_is_open(d: *mut Door) -> i32 {
    (*d).is_door_open() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_is_closed(d: *mut Door) -> i32 {
    (*d).is_door_closed() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_ai(d: *mut Door) {
    (*d).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_time_to_redraw(d: *mut Door) -> i32 {
    (*d).time_to_redraw() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_clear_redraw_flag(d: *mut Door) {
    (*d).clear_redraw_flag()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_open_door(d: *mut Door, rate: i32, stages: i32) -> i32 {
    (*d).open_door(rate, stages) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_door_td_close_door(d: *mut Door, rate: i32, stages: i32) -> i32 {
    (*d).close_door(rate, stages) as i32
}

#[test]
fn the_crate_is_wired() {
    let mut d = Door::new();
    assert!(d.is_door_closed());
    assert!(d.open_door(2, 5));
    assert!(d.is_door_opening());
    assert_eq!(d.stages(), 4);
}
