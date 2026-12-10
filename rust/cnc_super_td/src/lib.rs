//! `SuperClass` -- `TIBERIANDAWN/SUPER.CPP`, translated.
//!
//! Every super weapon is a countdown, a small state machine and four voices.
//! The state machine is the interesting part, and four of its rules are not the
//! natural reading:
//!
//! * **`Suspend` only works while the weapon is present, not ready and not
//!   one-time.** A one-time weapon (from a crate) can never be suspended, and a
//!   ready weapon can never be suspended either.
//! * **`Enable` fails while the weapon is present.** It is not idempotent, and
//!   the second `Enable` returns false without touching the countdown.
//! * **`Discharged` returns true only for the one-time weapon**, because that is
//!   the only path that calls `Remove`; the normal weapon recharges and reports
//!   false, so the sidebar is not rebuilt.
//! * **`AI` reports a state change, not "the weapon is ready".** The animation
//!   stage is the state, and the suspended case reports one change when
//!   `OldStage` is reset to `-1`.
//!
//! `Anim_Stage` is the unit's fixed-point arithmetic:
//! `Fixed_To_Cardinal(102, Cardinal_To_Fixed(RechargeTime, RechargeTime-time))`.
//! Both scalers are `JSHELL.H`'s inline assembly, transcribed in the stub, and
//! `Cardinal_To_Fixed`'s divide-by-zero guard returns the cardinal unchanged --
//! that is what makes a weapon with a zero recharge time report stage zero
//! instead of dividing by zero.
//!
//! The shipped constructor's parameter *names* disagree between the header and
//! the definition: the header spells the order `(recharge, charging, ready,
//! impatient, suspend)` and the `.cpp` names the same positions `(recharge,
//! ready, charging, impatient, suspend)`. C++ binds by position, and the body
//! assigns the second argument to `VoxRecharge` and the third to
//! `VoxCharging` -- so the header's names are swapped relative to the fields
//! they end up in. The wrapper therefore names its arguments after the stored
//! fields, not after the header's misleading names, and passes them positionally.
//!
//! The clock is the shipped four-byte `Frame`, pinned to `i32` on both sides.
//! The two externals the unit reaches -- the clock and `Speak` -- are the
//! fixture's here, exactly as `cpp/extracted/super_td/superstub.cpp` supplies
//! them for the C++ half.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::ffi::c_char;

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
    include!("generated.rs");
}

pub use generated::{
    SuperClass, TCountDownTimerClass, VoxType, VoxType_VOX_ACCOMPLISHED,
    VoxType_VOX_AIRSTRIKE_READY, VoxType_VOX_BASE_UNDER_ATTACK, VoxType_VOX_BUILDING,
    VoxType_VOX_CANCELED, VoxType_VOX_CONSTRUCTION, VoxType_VOX_CONTROL_EXIT, VoxType_VOX_COUNT,
    VoxType_VOX_DEAD_CIV, VoxType_VOX_DEAD_GDI, VoxType_VOX_DEAD_NOD, VoxType_VOX_DEPLOY,
    VoxType_VOX_ENEMY_PLANES, VoxType_VOX_ENEMY_STRUCTURE, VoxType_VOX_ENEMY_UNIT,
    VoxType_VOX_FAIL, VoxType_VOX_FIRST, VoxType_VOX_GDI_CAPTURED, VoxType_VOX_GDI_STRUCTURE,
    VoxType_VOX_INCOMING_MISSILE, VoxType_VOX_INCOMING_NUKE, VoxType_VOX_ION_CHARGING,
    VoxType_VOX_ION_READY, VoxType_VOX_LOW_POWER, VoxType_VOX_NEED_HARVESTER,
    VoxType_VOX_NEED_MO_CAPACITY, VoxType_VOX_NEED_MO_MONEY, VoxType_VOX_NEW_CONSTRUCT,
    VoxType_VOX_NOD_CAPTURED, VoxType_VOX_NOD_STRUCTURE, VoxType_VOX_NONE, VoxType_VOX_NOT_READY,
    VoxType_VOX_NO_CASH, VoxType_VOX_NO_FACTORY, VoxType_VOX_NO_POWER, VoxType_VOX_NUKE_AVAILABLE,
    VoxType_VOX_NUKE_LAUNCHED, VoxType_VOX_PREPARE, VoxType_VOX_PRIMARY_SELECTED,
    VoxType_VOX_REINFORCEMENTS, VoxType_VOX_REPAIRING, VoxType_VOX_SELECT_TARGET,
    VoxType_VOX_STRUCTURE_LOST, VoxType_VOX_SUSPENDED, VoxType_VOX_TRANSPORT_LOADED,
    VoxType_VOX_TRANSPORT_SIGHTED, VoxType_VOX_UNABLE_TO_BUILD, VoxType_VOX_UNIT_LOST,
    VoxType_VOX_UNIT_READY,
};

/// The shipped `ANIMATION_STAGES` (`SUPER.H`'s public anonymous enum).
pub const ANIMATION_STAGES: i32 = 102;

/// A voice id, as the shipped `VoxType` spells it (`DEFINES.H`, `: char`).
pub type Vox = VoxType;

/// The voice ids at their shipped `DEFINES.H` names.
pub const VOX_NONE: Vox = VoxType_VOX_NONE;
pub const VOX_FIRST: Vox = VoxType_VOX_FIRST;
pub const VOX_COUNT: Vox = VoxType_VOX_COUNT;
pub const VOX_ION_CHARGING: Vox = VoxType_VOX_ION_CHARGING;
pub const VOX_ION_READY: Vox = VoxType_VOX_ION_READY;
pub const VOX_NOT_READY: Vox = VoxType_VOX_NOT_READY;
pub const VOX_SUSPENDED: Vox = VoxType_VOX_SUSPENDED;

// ---------------------------------------------------------------------------
// The closure's external state: the game clock and the voice announcer. These
// are the fixture's, not the game's; the differential harness sets the clock
// and compares the announcements on both sides.
// ---------------------------------------------------------------------------

/// What the closure was asked to say. The layout is identical to the C++
/// recorder in `cpp/extracted/super_td/superstub.cpp`; the harness compares the
/// two field by field.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SuperRecord {
    pub SpeakCalls: i32,
    pub Speak: [i32; 32],
}

static mut RECORD: SuperRecord = SuperRecord {
    SpeakCalls: 0,
    Speak: [0; 32],
};

unsafe fn frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Frame_0))
}

pub(crate) unsafe fn fx_speak(voice: c_char) {
    if RECORD.SpeakCalls < 32 {
        RECORD.Speak[RECORD.SpeakCalls as usize] = i32::from(voice);
    }
    RECORD.SpeakCalls += 1;
}

/// The current value of the shipped `Frame` clock.
///
/// # Safety
/// Read-only.
pub unsafe fn frame() -> i32 {
    *frame_mut()
}

/// Set the game clock the timer counts against.
///
/// # Safety
/// Process-global, like the shipped `Frame`.
pub unsafe fn set_frame(value: i32) {
    *frame_mut() = value;
}

/// The recorded voice announcements.
pub fn record() -> *const SuperRecord {
    &raw const RECORD
}

/// Reset the clock and the recorder. The differential harness does this before
/// every case; the parity tests hold a process-wide lock while using it.
///
/// # Safety
/// Process-global state, like the shipped `Frame`.
pub unsafe fn reset_fixture() {
    *frame_mut() = 0;
    RECORD = SuperRecord {
        SpeakCalls: 0,
        Speak: [0; 32],
    };
}

// ---------------------------------------------------------------------------
// The class.
// ---------------------------------------------------------------------------

/// A super weapon: presence, charge state, countdown and four voice ids.
pub struct Super {
    raw: generated::SuperClass,
}

impl Super {
    /// `SuperClass(int recharge, VoxType ready, VoxType charging,
    /// VoxType impatient, VoxType suspend)`.
    ///
    /// The arguments are named after the fields the shipped body stores them
    /// in: the second is `VoxRecharge` and the third is `VoxCharging`. The
    /// header names those same positions `charging` and `ready`, in the other
    /// order -- see the module comment.
    pub fn new(
        recharge: i32,
        recharge_voice: Vox,
        charging_voice: Vox,
        impatient_voice: Vox,
        suspend_voice: Vox,
    ) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::SuperClass::construct(
                &raw mut raw,
                recharge,
                recharge_voice,
                charging_voice,
                impatient_voice,
                suspend_voice,
            )
        };
        Self { raw }
    }

    /// `Is_Ready`.
    pub fn is_ready(&self) -> bool {
        unsafe { generated::SuperClass::Is_Ready(&raw const self.raw) }
    }

    /// `Is_Present`.
    pub fn is_present(&self) -> bool {
        unsafe { generated::SuperClass::Is_Present(&raw const self.raw) }
    }

    /// `Is_One_Time`: the flag *and* presence.
    pub fn is_one_time(&self) -> bool {
        unsafe { generated::SuperClass::Is_One_Time(&raw const self.raw) }
    }

    /// `Get_Recharge_Time`, the tooltip accessor.
    pub fn recharge_time(&self) -> i32 {
        unsafe { generated::SuperClass::Get_Recharge_Time(&raw const self.raw) }
    }

    /// `IsSuspended`, published for the differential harness.
    pub fn is_suspended(&self) -> bool {
        unsafe { generated::SuperClass::Is_Suspended(&raw const self.raw) }
    }

    /// The stored `IsOneTime` bit, without the presence test `Is_One_Time`
    /// applies. Published for the differential harness, which compares the
    /// stored flag as well as the public answer.
    pub fn one_time_flag(&self) -> bool {
        unsafe { generated::SuperClass::One_Time_Flag(&raw const self.raw) }
    }

    /// `Control.Time()`: frames left on the countdown, clamped at zero.
    pub fn control_time(&self) -> i32 {
        unsafe { generated::SuperClass::Control_Time(&raw const self.raw) }
    }

    /// `OldStage`, the animation stage last reported by `AI`.
    pub fn old_stage(&self) -> i32 {
        unsafe { generated::SuperClass::Old_Stage(&raw const self.raw) }
    }

    /// `Suspend(bool)`: was the suspend state changed?
    ///
    /// It only works while present, not ready and not one-time. Suspending
    /// records the frames left; unsuspending restores them, starting a fresh
    /// frame base.
    pub fn suspend(&mut self, on: bool) -> bool {
        unsafe { generated::SuperClass::Suspend(&mut self.raw, on) }
    }

    /// `Enable(bool onetime, bool player, bool quiet)`: was the weapon enabled?
    ///
    /// A quiet enable starts the weapon suspended. `player` asks for the
    /// charging voice.
    pub fn enable(&mut self, onetime: bool, player: bool, quiet: bool) -> bool {
        unsafe { generated::SuperClass::Enable(&mut self.raw, onetime, player, quiet) }
    }

    /// `Remove(bool forced)`: was the weapon removed?
    ///
    /// A one-time weapon refuses unless `forced`.
    pub fn remove(&mut self, forced: bool) -> bool {
        unsafe { generated::SuperClass::Remove(&mut self.raw, forced) }
    }

    /// `Discharged(bool player)`: should the sidebar be reprocessed?
    ///
    /// True only for the one-time weapon, which is the only path that removes
    /// the weapon. The normal weapon recharges and answers false.
    pub fn discharged(&mut self, player: bool) -> bool {
        unsafe { generated::SuperClass::Discharged(&mut self.raw, player) }
    }

    /// `AI(bool player)`: did the weapon's state change?
    ///
    /// A suspended weapon reports one change when the recorded stage is reset;
    /// a charging weapon reports the expiry (and announces readiness to the
    /// player) or a stage change.
    pub fn ai(&mut self, player: bool) -> bool {
        unsafe { generated::SuperClass::AI(&mut self.raw, player) }
    }

    /// `Anim_Stage`: 0 while absent, 102 when ready, else the fixed-point
    /// fraction of the charge.
    pub fn anim_stage(&self) -> i32 {
        unsafe { generated::SuperClass::Anim_Stage(&raw const self.raw) }
    }

    /// `Impatient_Click`: the player clicked an unready icon.
    pub fn impatient_click(&self) {
        unsafe { generated::SuperClass::Impatient_Click(&raw const self.raw) }
    }

    /// `Forced_Charge`: instant full charge, clearing any suspension.
    pub fn forced_charge(&mut self, player: bool) {
        unsafe { generated::SuperClass::Forced_Charge(&mut self.raw, player) }
    }
}

impl Default for Super {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0)
    }
}

/// `JSHELL.H`'s `Fixed_To_Cardinal`, the shipped inline assembly.
pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { generated::Fixed_To_Cardinal_1(base, fixed) }
}

/// `JSHELL.H`'s `Cardinal_To_Fixed`, including the zero-base pass-through.
pub fn cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    unsafe { generated::Cardinal_To_Fixed_2(base, cardinal) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `SuperClass(recharge, charging, ready, impatient, suspend)`.
///
/// # Safety
/// All arguments are plain values.
#[no_mangle]
pub extern "C" fn cnc_super_td_create(
    recharge: i32,
    charging: i32,
    ready: i32,
    impatient: i32,
    suspend: i32,
) -> *mut Super {
    Box::into_raw(Box::new(Super::new(
        recharge,
        charging as Vox,
        ready as Vox,
        impatient as Vox,
        suspend as Vox,
    )))
}

/// # Safety
/// `handle` must come from `cnc_super_td_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_destroy(handle: *mut Super) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Is_Ready`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_is_ready(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.is_ready()))
}

/// `Is_Present`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_is_present(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.is_present()))
}

/// `Is_One_Time`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_is_one_time(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.is_one_time()))
}

/// The stored `IsOneTime` bit, without the presence test.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_one_time_flag(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.one_time_flag()))
}

/// `Get_Recharge_Time`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_recharge_time(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| s.recharge_time())
}

/// `IsSuspended`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_is_suspended(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| i32::from(s.is_suspended()))
}

/// `Control.Time()`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_control_time(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| s.control_time())
}

/// `OldStage`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_old_stage(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| s.old_stage())
}

/// `Anim_Stage`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_anim_stage(handle: *const Super) -> i32 {
    handle.as_ref().map_or(0, |s| s.anim_stage())
}

/// `Suspend`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_suspend(handle: *mut Super, on: i32) -> i32 {
    match handle.as_mut() {
        Some(s) => i32::from(s.suspend(on != 0)),
        None => 0,
    }
}

/// `Enable`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_enable(
    handle: *mut Super,
    onetime: i32,
    player: i32,
    quiet: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => i32::from(s.enable(onetime != 0, player != 0, quiet != 0)),
        None => 0,
    }
}

/// `Remove`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_remove(handle: *mut Super, forced: i32) -> i32 {
    match handle.as_mut() {
        Some(s) => i32::from(s.remove(forced != 0)),
        None => 0,
    }
}

/// `Discharged`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_discharged(handle: *mut Super, player: i32) -> i32 {
    match handle.as_mut() {
        Some(s) => i32::from(s.discharged(player != 0)),
        None => 0,
    }
}

/// `AI`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_ai(handle: *mut Super, player: i32) -> i32 {
    match handle.as_mut() {
        Some(s) => i32::from(s.ai(player != 0)),
        None => 0,
    }
}

/// `Impatient_Click`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_impatient_click(handle: *const Super) {
    if let Some(s) = handle.as_ref() {
        s.impatient_click();
    }
}

/// `Forced_Charge`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_super_td_forced_charge(handle: *mut Super, player: i32) {
    if let Some(s) = handle.as_mut() {
        s.forced_charge(player != 0);
    }
}

/// `Fixed_To_Cardinal`.
#[no_mangle]
pub extern "C" fn cnc_super_td_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    fixed_to_cardinal(base, fixed)
}

/// `Cardinal_To_Fixed`.
#[no_mangle]
pub extern "C" fn cnc_super_td_cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    cardinal_to_fixed(base, cardinal)
}

/// Set the fixture's `Frame` clock.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_super_td_set_frame(value: i32) {
    set_frame(value);
}

/// Reset the clock and the voice recorder.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_super_td_reset() {
    reset_fixture();
}

/// The recorded voice announcements.
#[no_mangle]
pub extern "C" fn cnc_super_td_record() -> *const SuperRecord {
    record()
}
