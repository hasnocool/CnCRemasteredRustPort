//! `FlasherClass` from `TIBERIANDAWN/FLASHER.CPP` / `FLASHER.H` -- the Tiberian
//! Dawn twin.
//!
//! `FLASHER.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured, not assumed: after `clang++ -E -DTRUE_FALSE_DEFINED`
//! over the shipped file, the unit's live lines reach exactly **one** external
//! name, `HOUSE_COUNT`. `MonoClass`, which `Debug_Dump` needs, sits behind
//! `#ifdef CHEAT_KEYS`, which nothing defines, so it never reaches the
//! translation unit. The Red Alert twin's header also declares a
//! `FlasherClass(NoInitClass const &)` constructor, which is why *that* closure
//! carries `NoInitClass`; the Tiberian Dawn header does not, so this closure does
//! not either.
//!
//! **The constants are the whole risk.** `HOUSE_COUNT` is the count of
//! `HousesType`'s enumerators in `DEFINES.H`: Tiberian Dawn's enum runs
//! `HOUSE_GOOD=0` through `HOUSE_MULTI6=9`, so `HOUSE_COUNT` is **10**, not Red
//! Alert's 20. It is the array bound and both loop bounds, so a carried-over
//! value would change every answer. `patch_flasher_td_output.py` asserts the
//! shipped 10; the header also fixes the bit widths (`FlashCount:7`,
//! `IsBlushing:1`), and `set_flash_count` applies the 7-bit truncation the C++
//! bitfield applies, with the harness pinning the wrap on both sides.
//!
//! `Debug_Dump` is not here because it is not in the shipped build: it is behind
//! `#ifdef CHEAT_KEYS`, which no file and no project setting defines.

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

/// `HOUSE_COUNT`, from `DEFINES.H`'s `HousesType` -- Tiberian Dawn's is 10.
pub const HOUSE_COUNT: usize = 10;

/// `unsigned FlashCount:7`: an assignment to the shipped bitfield keeps the low
/// seven bits, so 128 becomes 0 and 127 is the largest count it can hold.
pub const FLASH_COUNT_MASK: u32 = 0x7F;

/// A flasher: a total count, a flag, and a count per player.
pub struct Flasher {
    raw: generated::FlasherClass,
}

impl Flasher {
    /// `FlasherClass(void)`: no count, not blushing, no player above zero.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FlasherClass::construct(&mut raw) };
        Self { raw }
    }

    /// The total count, which is what `Process` drives.
    pub fn flash_count(&self) -> u32 {
        self.raw.FlashCount
    }

    /// Set the total count through the shipped 7-bit field width.
    pub fn set_flash_count(&mut self, count: u32) {
        self.raw.FlashCount = count & FLASH_COUNT_MASK;
    }

    /// `IsBlushing`, which `Process` sets on the odd ticks.
    pub fn is_blushing(&self) -> bool {
        self.raw.IsBlushing != 0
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

    /// Set player `index`'s count. The shipped array holds `HOUSE_COUNT`
    /// entries; an index outside it is refused rather than written.
    pub fn set_count_for(&mut self, index: usize, count: u32) {
        if index < HOUSE_COUNT {
            self.raw.FlashCountPerPlayer[index] = count;
        }
    }

    /// `Process`: one tick. The per-player counts walk down first, then the total,
    /// and `IsBlushing` is set on the odd counts that follow a decrement.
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
pub extern "C" fn cnc_flasher_td_create() -> *mut Flasher {
    Box::into_raw(Box::new(Flasher::new()))
}

/// # Safety
/// `handle` must come from `cnc_flasher_td_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_td_destroy(handle: *mut Flasher) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FlashCount`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_td_flash_count(handle: *const Flasher) -> u32 {
    handle.as_ref().map_or(0, |f| f.flash_count())
}

/// Set `FlashCount`, through the shipped 7-bit width.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_td_set_flash_count(handle: *mut Flasher, count: u32) {
    if let Some(f) = handle.as_mut() {
        f.set_flash_count(count);
    }
}

/// `IsBlushing`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_td_is_blushing(handle: *const Flasher) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_blushing()))
}

/// Player `index`'s count.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_flasher_td_count_for(handle: *const Flasher, index: i32) -> u32 {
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
pub unsafe extern "C" fn cnc_flasher_td_set_count_for(
    handle: *mut Flasher,
    index: i32,
    count: u32,
) {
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
pub unsafe extern "C" fn cnc_flasher_td_process(handle: *mut Flasher) -> i32 {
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
pub unsafe extern "C" fn cnc_flasher_td_flashing_flags(handle: *const Flasher) -> u32 {
    handle.as_ref().map_or(0, |f| f.flashing_flags())
}

/// `HOUSE_COUNT`.
#[no_mangle]
pub extern "C" fn cnc_flasher_td_house_count() -> u32 {
    HOUSE_COUNT as u32
}
