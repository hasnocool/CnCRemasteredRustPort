//! `FlasherClass` from `REDALERT/FLASHER.CPP` / `FLASHER.H`.
//!
//! The first `function.h`-blocked unit this repository migrates, and it migrates
//! because the umbrella turned out to be doing less for it than the survey
//! recorded.
//!
//! `FLASHER.CPP` includes `function.h`, the header that pulls in the whole object
//! model and that accounts for 168 of the Red Alert files this repository has not
//! migrated. But measured, not assumed: after `clang++ -E -DTRUE_FALSE_DEFINED`
//! over the shipped file, `flasher.cpp` is 31 live lines whose only external
//! names are `HOUSE_COUNT` and `NoInitClass`. `MonoClass`, which `Debug_Dump`
//! needs, sits behind `#ifdef CHEAT_KEYS`, and that is not defined anywhere -- so
//! it never reaches the translation unit at all.
//!
//! So the closure is three symbols and the module is pure logic: a flasher with a
//! total count and a per-player count, and the flags they produce. This is the
//! same shape as `mixfilestub.h` and `bmp8stub.h` -- the module's own logic is
//! what the differential harness compares, and the two names it reaches for from
//! the object model are supplied rather than dragged in.
//!
//! One thing the patch asserts rather than trusts: `HOUSE_COUNT` is baked into the
//! array bound and both loops as 20, and 20 is the count of the `HousesType`
//! enumerators in `Defines.H`. A wrong number changes the module's answers, so
//! `patch_flasher_output.py` refuses a translation that spells anything else.
//!
//! `Debug_Dump` is not here because it is not in the shipped build: it is behind
//! `#ifdef CHEAT_KEYS`, which no file and no project setting defines. That is the
//! one path the closure does not carry, and it is recorded rather than stubbed.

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

/// `HOUSE_COUNT`, from `Defines.H`'s `HousesType`.
pub const HOUSE_COUNT: usize = 20;

/// A flasher: a total count, a flag, and a count per player.
pub struct Flasher {
    raw: generated::FlasherClass,
}

impl Flasher {
    /// `FlasherClass(void)`.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FlasherClass::construct(&mut raw) };
        Self { raw }
    }

    /// The total count, which is what `Process` drives.
    pub fn flash_count(&self) -> u32 {
        self.raw.get_FlashCount()
    }

    /// Set the total count. `Process` walks it down one tick at a time.
    pub fn set_flash_count(&mut self, count: u32) {
        self.raw.set_FlashCount(count);
    }

    /// `IsBlushing`, which `Process` sets on the odd ticks.
    pub fn is_blushing(&self) -> bool {
        self.raw.get_IsBlushing() != 0
    }

    /// Player `index`'s count, which the 2019 per-player change keeps separate
    /// from the total.
    pub fn count_for(&self, index: usize) -> u32 {
        self.raw
            .FlashCountPerPlayer
            .get(index)
            .copied()
            .unwrap_or(0)
    }

    /// Set player `index`'s count.
    pub fn set_count_for(&mut self, index: usize, count: u32) {
        if index < HOUSE_COUNT {
            self.raw.FlashCountPerPlayer[index] = count;
        }
    }

    /// `Process`: one tick. The per-player counts walk down first, then the total,
    /// and `IsBlushing` is set on the odd ticks that follow.
    pub fn process(&mut self) -> bool {
        unsafe { generated::FlasherClass::Process(&mut self.raw) }
    }

    /// `Get_Flashing_Flags`: one bit per player whose count is above zero.
    pub fn flashing_flags(&self) -> u32 {
        unsafe { generated::FlasherClass::Get_Flashing_Flags(&self.raw as *const _ as *mut _) }
    }
}

impl Default for Flasher {
    fn default() -> Self {
        Self::new()
    }
}

/// Walk the flasher to the end and report where it stopped: the count it had
/// reached and whether the last tick was a blushing one.
///
/// The shipped `Process` returns false once the count reaches zero, so the whole
/// run is `count` ticks, and the flag is what the final tick left behind.
pub fn run_to_the_end(flasher: &mut Flasher) -> (u32, bool) {
    while flasher.process() {}
    (flasher.flash_count(), flasher.is_blushing())
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `FlasherClass(void)`.
#[no_mangle]
pub extern "C" fn cnc_flasher_create() -> *mut Flasher {
    Box::into_raw(Box::new(Flasher::new()))
}

/// # Safety
/// `handle` must come from `cnc_flasher_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_destroy(handle: *mut Flasher) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FlashCount`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_flash_count(handle: *const Flasher) -> u32 {
    handle.as_ref().map_or(0, |f| f.flash_count())
}

/// Set `FlashCount`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_set_flash_count(handle: *mut Flasher, count: u32) {
    if let Some(f) = handle.as_mut() {
        f.set_flash_count(count);
    }
}

/// `IsBlushing`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_is_blushing(handle: *const Flasher) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_blushing()))
}

/// Player `index`'s count.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_count_for(handle: *const Flasher, index: i32) -> u32 {
    let Some(f) = handle.as_ref() else { return 0 };
    if index < 0 {
        return 0;
    }
    f.count_for(index as usize)
}

/// Set player `index`'s count.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_set_count_for(handle: *mut Flasher, index: i32, count: u32) {
    if let Some(f) = handle.as_mut() {
        if index >= 0 {
            f.set_count_for(index as usize, count);
        }
    }
}

/// `Process`: one tick, and what it returned.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_process(handle: *mut Flasher) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.process()),
        None => 0,
    }
}

/// `Get_Flashing_Flags`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_flashing_flags(handle: *const Flasher) -> u32 {
    handle.as_ref().map_or(0, |f| f.flashing_flags())
}

/// `HOUSE_COUNT`.
#[no_mangle]
pub extern "C" fn cnc_flasher_house_count() -> u32 {
    HOUSE_COUNT as u32
}
