//! `SuperClass` — `REDALERT/SUPER.CPP`, translated.
//!
//! One super weapon's charge state. The object holds a countdown timer, the
//! four flags that say whether the weapon exists, is charged, and is a
//! one-time (crate) weapon; the four EVA voices; the recharge delay; and the
//! animation stage the sidebar last showed. The unit's job is to move between
//! those states:
//!
//! * `Enable` makes the weapon present and arms the countdown; `quiet` arms it
//!   suspended, which is how the game builds a weapon without an announcement.
//! * `Suspend` pauses and resumes the countdown, but only while the requested
//!   state differs from the timer's — a second `Suspend(true)` is a no-op, and
//!   `Suspend` never touches a ready or one-time weapon.
//! * `AI`, called once per frame, turns expiry into "ready" (`Control == 0`),
//!   and reports a state change whenever the animation stage moves. The
//!   animation stage is built from what is left of the countdown:
//!   `54 * fixed(remaining, recharge)`, clamped to 53 so a weapon does not look
//!   ready before it is.
//! * `Discharged` starts a new charge cycle, or — for a one-time weapon —
//!   removes the weapon entirely.
//! * `Forced_Charge` puts the weapon at full charge immediately (the airstrike
//!   path), which is a timer of zero, not a special ready flag.
//!
//! The closure this unit needs is small and it is carried by
//! `cpp/extracted/super/superstub.h`: the frame clock, a countdown timer with
//! the shipped bodies and the shipped Win32 widths, `VoxType`, the `fixed`
//! arithmetic `Anim_Stage` depends on, `min`, and the EVA voice sink. The unit
//! itself is translated unchanged; the only rewrites are the recorder seam and
//! the copy the shipped `fixed` multiplication makes (see
//! `tools/patch_super_output.py`).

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

/// The game's frame counter, which the timer is measured against.
///
/// cpp2rust lowers the stub's `extern int Frame` into a `OnceLock`-held static,
/// so the crate's clock lives here and nowhere else: a second copy would leave
/// the countdown measured against a clock nobody advances.
pub fn frame() -> i32 {
    unsafe { *generated::Frame_0_get() }
}

/// Advance the game's frame counter, the way the game's own loop does.
pub fn set_frame(frame: i32) {
    unsafe { *generated::Frame_0_get_mut() = frame }
}

/// The value "nothing has been spoken yet": outside every `VoxType`.
pub const NO_SPEAK: i32 = -128;

static mut LAST_SPEAK: i32 = NO_SPEAK;

/// The Rust half's recorder for `Speak`. The shipped `Speak` hands the voice to
/// the audio system; what this unit is responsible for is which voice, so the
/// recorder keeps exactly that.
///
/// # Safety
/// Writes a process-wide record. Only the differential wiring and single-tested
/// callers use it, as with the other recorders in this workspace.
pub unsafe fn speak(voice: i8) {
    LAST_SPEAK = voice as i32;
}

/// The last voice the translated unit asked for.
pub fn last_speak() -> i32 {
    unsafe { LAST_SPEAK }
}

/// Reset the recorder to `NO_SPEAK`.
pub fn reset_speak() {
    unsafe { LAST_SPEAK = NO_SPEAK }
}

/// A super weapon, with its countdown, its stage and its flags.
#[derive(Clone)]
pub struct Super {
    inner: SuperClass,
}

impl Super {
    /// The shipped six-argument constructor, `SUPER.CPP:71-84`.
    ///
    /// `powered` is the current power state, the weapon starts absent, not
    /// ready and not one-time, the countdown is armed at zero, the stage is
    /// `-1` ("nothing drawn yet"), and the voices are the caller's.
    pub fn new(
        recharge: i32,
        powered: bool,
        charging: i8,
        ready: i8,
        impatient: i8,
        suspend: i8,
    ) -> Self {
        let mut s = Super {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            SuperClass::construct_2(
                &raw mut s.inner,
                recharge,
                powered,
                charging,
                ready,
                impatient,
                suspend,
            );
        }
        s
    }

    /// The header's `SuperClass(void) : Control(NoInitClass()) {}`.
    ///
    /// The stub's no-init constructor is deterministic, so this is the
    /// zeroed state `construct_1` writes — not an indeterminate one.
    pub fn no_init() -> Self {
        Super {
            inner: SuperClass::default(),
        }
    }

    /// `SuperClass::Suspend` — pause the countdown (`on`) or resume it.
    ///
    /// Only a present, not-ready, not-one-time weapon whose requested state
    /// differs from the timer's is changed; the answer says whether it was.
    pub fn suspend(&mut self, on: bool) -> bool {
        unsafe { SuperClass::Suspend(&raw mut self.inner, on) }
    }

    /// `SuperClass::Enable` — make the weapon present and arm the countdown.
    ///
    /// A weapon that is already present is not re-armed and answers `false`.
    pub fn enable(&mut self, onetime: bool, player: bool, quiet: bool) -> bool {
        unsafe { SuperClass::Enable(&raw mut self.inner, onetime, player, quiet) }
    }

    /// `SuperClass::Remove` — remove the weapon, unless it is one-time and the
    /// removal is not forced.
    pub fn remove(&mut self, forced: bool) -> bool {
        unsafe { SuperClass::Remove(&raw mut self.inner, forced) }
    }

    /// `SuperClass::Recharge` — start a new charge cycle.
    pub fn recharge(&mut self, player: bool) -> bool {
        unsafe { SuperClass::Recharge(&raw mut self.inner, player) }
    }

    /// `SuperClass::Discharged` — the weapon was used.
    ///
    /// Answers `true` only when a one-time weapon was removed; an ordinary
    /// weapon quietly starts recharging and answers `false`.
    pub fn discharged(&mut self, player: bool) -> bool {
        unsafe { SuperClass::Discharged(&raw mut self.inner, player) }
    }

    /// `SuperClass::AI` — one frame of charge logic. `true` means the sidebar
    /// should redraw.
    pub fn ai(&mut self, player: bool) -> bool {
        unsafe { SuperClass::AI(&raw mut self.inner, player) }
    }

    /// `SuperClass::Anim_Stage` — the sidebar animation stage, 0..=53.
    pub fn anim_stage(&self) -> i32 {
        unsafe { SuperClass::Anim_Stage(&raw const self.inner) }
    }

    /// `SuperClass::Impatient_Click` — the voice for a click on an unfinished
    /// weapon: "on hold" when the countdown is paused, the impatient voice
    /// otherwise.
    pub fn impatient_click(&self) {
        unsafe { SuperClass::Impatient_Click(&raw const self.inner) }
    }

    /// `SuperClass::Forced_Charge` — jump to full charge.
    pub fn forced_charge(&mut self, player: bool) {
        unsafe { SuperClass::Forced_Charge(&raw mut self.inner, player) }
    }

    pub fn is_ready(&self) -> bool {
        unsafe { SuperClass::Is_Ready(&raw const self.inner) }
    }

    pub fn is_present(&self) -> bool {
        unsafe { SuperClass::Is_Present(&raw const self.inner) }
    }

    pub fn is_one_time(&self) -> bool {
        unsafe { SuperClass::Is_One_Time(&raw const self.inner) }
    }

    pub fn is_powered(&self) -> bool {
        unsafe { SuperClass::Is_Powered(&raw const self.inner) }
    }

    /// The recharge delay the weapon was built with, in frames.
    pub fn recharge_time(&self) -> i32 {
        unsafe { SuperClass::Get_Recharge_Time(&raw const self.inner) }
    }

    /// The stage `AI` last reported, or `-1` when it has not moved.
    pub fn old_stage(&self) -> i32 {
        self.inner.OldStage
    }

    /// What is left of the countdown, in frames.
    pub fn control_value(&self) -> u32 {
        unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const self.inner.Control) }
    }

    /// Is the countdown running (as opposed to paused)?
    pub fn control_active(&self) -> bool {
        unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const self.inner.Control) }
    }

    pub fn charging_voice(&self) -> i8 {
        self.inner.VoxCharging
    }

    pub fn ready_voice(&self) -> i8 {
        self.inner.VoxRecharge
    }

    pub fn impatient_voice(&self) -> i8 {
        self.inner.VoxImpatient
    }

    pub fn suspend_voice(&self) -> i8 {
        self.inner.VoxSuspend
    }
}

impl Default for Super {
    fn default() -> Self {
        Super::no_init()
    }
}

// ---------------------------------------------------------------------------
// C ABI, the shape `cpp/harness/super_diff.cpp` drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_super_make(
    recharge: i32,
    powered: i32,
    charging: i32,
    ready: i32,
    impatient: i32,
    suspend: i32,
) -> *mut Super {
    Box::into_raw(Box::new(Super::new(
        recharge,
        powered != 0,
        charging as i8,
        ready as i8,
        impatient as i8,
        suspend as i8,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_free(s: *mut Super) {
    if !s.is_null() {
        drop(Box::from_raw(s));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_frame() -> i32 {
    frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_set_frame(f: i32) {
    set_frame(f)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_suspend(s: *mut Super, on: i32) -> i32 {
    (*s).suspend(on != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_enable(
    s: *mut Super,
    onetime: i32,
    player: i32,
    quiet: i32,
) -> i32 {
    (*s).enable(onetime != 0, player != 0, quiet != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_remove(s: *mut Super, forced: i32) -> i32 {
    (*s).remove(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_recharge(s: *mut Super, player: i32) -> i32 {
    (*s).recharge(player != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_discharged(s: *mut Super, player: i32) -> i32 {
    (*s).discharged(player != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_ai(s: *mut Super, player: i32) -> i32 {
    (*s).ai(player != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_anim_stage(s: *const Super) -> i32 {
    (*s).anim_stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_impatient_click(s: *const Super) {
    (*s).impatient_click()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_forced_charge(s: *mut Super, player: i32) {
    (*s).forced_charge(player != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_is_ready(s: *const Super) -> i32 {
    (*s).is_ready() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_is_present(s: *const Super) -> i32 {
    (*s).is_present() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_is_one_time(s: *const Super) -> i32 {
    (*s).is_one_time() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_is_powered(s: *const Super) -> i32 {
    (*s).is_powered() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_recharge_time(s: *const Super) -> i32 {
    (*s).recharge_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_old_stage(s: *const Super) -> i32 {
    (*s).old_stage()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_control_value(s: *const Super) -> u32 {
    (*s).control_value()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_control_active(s: *const Super) -> i32 {
    (*s).control_active() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_charging_voice(s: *const Super) -> i32 {
    (*s).charging_voice() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_ready_voice(s: *const Super) -> i32 {
    (*s).ready_voice() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_impatient_voice(s: *const Super) -> i32 {
    (*s).impatient_voice() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_suspend_voice(s: *const Super) -> i32 {
    (*s).suspend_voice() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_last_speak() -> i32 {
    last_speak()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_super_reset_speak() {
    reset_speak()
}

#[test]
fn the_crate_is_wired() {
    set_frame(0);
    let mut s = Super::new(100, true, 1, 2, 3, 4);
    assert!(!s.is_present());
    assert!(s.enable(false, false, false));
    assert!(s.is_present());
    assert!(!s.is_ready());
    assert_eq!(s.anim_stage(), 0);
}
