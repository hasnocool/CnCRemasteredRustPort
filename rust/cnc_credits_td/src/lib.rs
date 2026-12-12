//! `CreditClass` from `TIBERIANDAWN/CREDITS.CPP` / `CREDITS.H`.
//!
//! `CREDITS.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **58 own live lines**, and the `*Class` set is `CreditClass` (the
//! module), `HouseClass` (the player the money is read from) and `TabClass`
//! (the tab the value is drawn into). Both foreign classes are reached through
//! one member each and are supplied by `creditsstub.h` as de-virtualised stubs:
//! `HouseClass::Available_Money` is the shipped sum `Tiberium + Credits`
//! (`HOUSE.CPP:1748-1752`), and `TabClass::Draw_Credits_Tab` is a display call.
//!
//! **The arithmetic is the module.** `AI` floors the player's money at zero,
//! returns when the display already agrees, snaps on `forced`, and otherwise
//! steps by `MAX(ABS(Credits-Current) >> 5, 1)` clamped to `71+72`, with a
//! one-tick countdown and the up/down sample flags. `Graphic_Logic` derives its
//! X origin from the seen page: `SeenBuff.Get_Width() - (120 << factor)`, where
//! `Get_Resolution_Factor` is the shipped `(width == 320) ? 0 : 1`
//! (`CONQUER.CPP:4205-4208`).
//!
//! The display, sound, tab and map calls are not this unit's arithmetic. They
//! are routed onto the recorders below, so the differential harness observes
//! the shipped arguments without a screen: the printer's `"%ld"`, the fore
//! `11` / back `TBLACK` / `TPF_GREEN12_GRAD|TPF_CENTER|TPF_USE_GRAD_PAL`
//! (= `0x4109`) flags, `VOC_UP` 69 / `VOC_DOWN` 70 at `VOL_1` 25, and the map
//! redraw flag.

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

pub use generated::{
    ColorType_BLACK, ColorType_BLUE, ColorType_TBLACK, CreditClass, HouseClass,
    TextPrintType_TPF_CENTER, TextPrintType_TPF_GREEN12_GRAD, TextPrintType_TPF_USE_GRAD_PAL,
    VocType_VOC_DOWN, VocType_VOC_UP, VolType_VOL_1,
};

use std::ffi::{c_char, CStr};

/// The shipped `ColorType` names this unit passes (`WWSTD.H:203-217`).
pub const TBLACK: u32 = 0;
pub const BLUE: u32 = 11;
pub const BLACK: u32 = 12;

/// `VOL_1` (`DEFINES.H:637`).
pub const VOL_1: u32 = 25;

/// The `VocType : char` samples (`DEFINES.H:2262-2263`).
pub const VOC_UP: i32 = 69;
pub const VOC_DOWN: i32 = 70;

/// The shipped step bounds: `Bound(adder, 1L, 71+72)` (`CREDITS.CPP:162`).
pub const ADDER_MIN: i32 = 1;
pub const ADDER_MAX: i32 = 71 + 72;

/// `TPF_GREEN12_GRAD|TPF_CENTER|TPF_USE_GRAD_PAL` (`DEFINES.H:1904-1914`).
pub const PRINT_FLAGS: u32 = 0x0009 | 0x0100 | 0x4000;

/// What the display closure was asked to do. The layout is identical to the
/// C++ recorder in `cpp/extracted/credits_td/creditsstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub SoundCalls: i32,
    pub SoundVoc: [i32; 4],
    pub SoundVolume: [i32; 4],
    pub SoundVariation: [i32; 4],

    pub TabCalls: i32,

    pub PrintCalls: i32,
    pub PrintText: [[u8; 16]; 4],
    pub PrintX: [i32; 4],
    pub PrintY: [i32; 4],
    pub PrintFore: [i32; 4],
    pub PrintBack: [i32; 4],
    pub PrintFlag: [i32; 4],
    pub PrintData: [i64; 4],

    pub MapCalls: i32,
    pub MapComplete: [i32; 4],

    pub ResolutionCalls: i32,
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    SoundCalls: 0,
    SoundVoc: [0; 4],
    SoundVolume: [0; 4],
    SoundVariation: [0; 4],

    TabCalls: 0,

    PrintCalls: 0,
    PrintText: [[0u8; 16]; 4],
    PrintX: [0; 4],
    PrintY: [0; 4],
    PrintFore: [0; 4],
    PrintBack: [0; 4],
    PrintFlag: [0; 4],
    PrintData: [0; 4],

    MapCalls: 0,
    MapComplete: [0; 4],

    ResolutionCalls: 0,
};

static mut SEEN_WIDTH: i32 = 640;

/// Clear the recorder. Every count starts at zero and every argument slot at
/// zero, so a stale call can never leak into the next scenario.
pub fn reset_draw_record() {
    unsafe {
        DRAW_RECORD = DrawRecord::default();
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

/// The shipped seen-page width (`EXTERNS.H:361`, `GBUFFER.H:244`).
pub fn seen_width() -> i32 {
    unsafe { SEEN_WIDTH }
}

pub fn set_seen_width(width: i32) {
    unsafe {
        SEEN_WIDTH = width;
    }
}

/// `CONQUER.CPP:4205-4208`: `(SeenBuff.Get_Width() == 320) ? 0 : 1`.
pub fn resolution_factor() -> i32 {
    unsafe {
        DRAW_RECORD.ResolutionCalls += 1;
    }
    if seen_width() == 320 {
        0
    } else {
        1
    }
}

/// `JSHELL.H:188`'s shipped clamp: order the pair, then clamp into it.
pub fn bound(original: i32, min: i32, max: i32) -> i32 {
    let (min, max) = if min > max { (max, min) } else { (min, max) };
    if original < min {
        min
    } else if original > max {
        max
    } else {
        original
    }
}

pub(crate) fn rec_sound_effect(voc: i32, volume: i32, variation: i32) {
    unsafe {
        let i = DRAW_RECORD.SoundCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.SoundVoc[i as usize] = voc;
            DRAW_RECORD.SoundVolume[i as usize] = volume;
            DRAW_RECORD.SoundVariation[i as usize] = variation;
        }
        DRAW_RECORD.SoundCalls += 1;
    }
}

pub(crate) fn rec_tab_draw() {
    unsafe {
        DRAW_RECORD.TabCalls += 1;
    }
}

pub(crate) fn rec_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    data: i64,
) {
    let mut bytes = [0u8; 16];
    if !text.is_null() {
        let source = unsafe { CStr::from_ptr(text) }.to_bytes();
        let n = source.len().min(15);
        bytes[..n].copy_from_slice(&source[..n]);
    }
    unsafe {
        let i = DRAW_RECORD.PrintCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.PrintText[i as usize] = bytes;
            DRAW_RECORD.PrintX[i as usize] = x as i32;
            DRAW_RECORD.PrintY[i as usize] = y as i32;
            DRAW_RECORD.PrintFore[i as usize] = fore as i32;
            DRAW_RECORD.PrintBack[i as usize] = back as i32;
            DRAW_RECORD.PrintFlag[i as usize] = flag as i32;
            DRAW_RECORD.PrintData[i as usize] = data;
        }
        DRAW_RECORD.PrintCalls += 1;
    }
}

pub(crate) fn rec_map_flag(complete: bool) {
    unsafe {
        let i = DRAW_RECORD.MapCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.MapComplete[i as usize] = complete as i32;
        }
        DRAW_RECORD.MapCalls += 1;
    }
}

/// The player the credits are read from: the shipped
/// `HouseClass::Available_Money` sum, with the release build's no-op
/// `Validate` left out.
pub struct House {
    raw: generated::HouseClass,
}

impl House {
    pub fn new(tiberium: i64, credits: i64) -> Self {
        Self {
            raw: generated::HouseClass {
                Tiberium: tiberium as i32,
                Credits: credits as i32,
            },
        }
    }

    pub fn available_money(&self) -> i64 {
        self.raw.Tiberium as i64 + self.raw.Credits as i64
    }
}

/// The credit display: the six shipped fields and the three shipped methods.
pub struct Credit {
    raw: generated::CreditClass,
}

impl Credit {
    /// `CreditClass::CreditClass(void)` (`CREDITS.CPP:54-61`): null display.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::CreditClass::construct(&mut raw) };
        Self { raw }
    }

    /// `Graphic_Logic(forced)`: redraw the running value when forced or
    /// flagged, sounding the stored up/down direction and clearing both flags.
    pub fn graphic_logic(&mut self, forced: bool) {
        unsafe { generated::CreditClass::Graphic_Logic(&mut self.raw, forced) };
    }

    /// `AI(forced, player, logic_only)`: read the player's money, floor it at
    /// zero, and step the displayed total toward it.
    pub fn ai(&mut self, forced: bool, house: Option<&mut House>, logic_only: bool) {
        let player = match house {
            Some(house) => &mut house.raw as *mut generated::HouseClass,
            None => std::ptr::null_mut(),
        };
        unsafe { generated::CreditClass::AI(&mut self.raw, forced, player, logic_only) };
    }

    pub fn credits(&self) -> i64 {
        self.raw.Credits as i64
    }

    pub fn set_credits(&mut self, value: i64) {
        self.raw.Credits = value as i32;
    }

    pub fn current(&self) -> i64 {
        self.raw.Current as i64
    }

    pub fn set_current(&mut self, value: i64) {
        self.raw.Current = value as i32;
    }

    pub fn is_to_redraw(&self) -> bool {
        self.raw.IsToRedraw != 0
    }

    pub fn set_to_redraw(&mut self, flag: bool) {
        self.raw.IsToRedraw = flag as u32;
    }

    pub fn is_up(&self) -> bool {
        self.raw.IsUp != 0
    }

    pub fn set_up(&mut self, flag: bool) {
        self.raw.IsUp = flag as u32;
    }

    pub fn is_audible(&self) -> bool {
        self.raw.IsAudible != 0
    }

    pub fn set_audible(&mut self, flag: bool) {
        self.raw.IsAudible = flag as u32;
    }

    pub fn countdown(&self) -> i32 {
        self.raw.Countdown
    }

    pub fn set_countdown(&mut self, value: i32) {
        self.raw.Countdown = value;
    }
}

impl Default for Credit {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_credits_td_create() -> *mut Credit {
    Box::into_raw(Box::new(Credit::new()))
}

/// # Safety
/// `credit` must come from `cnc_credits_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_destroy(credit: *mut Credit) {
    if !credit.is_null() {
        drop(Box::from_raw(credit));
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_graphic_logic(credit: *mut Credit, forced: i32) {
    if !credit.is_null() {
        (*credit).graphic_logic(forced != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_ai(
    credit: *mut Credit,
    forced: i32,
    tiberium: i64,
    credits: i64,
    has_player: i32,
    logic_only: i32,
) {
    if credit.is_null() {
        return;
    }
    let mut house = House::new(tiberium, credits);
    (*credit).ai(
        forced != 0,
        if has_player != 0 {
            Some(&mut house)
        } else {
            None
        },
        logic_only != 0,
    );
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_credits(credit: *mut Credit) -> i64 {
    if credit.is_null() {
        return 0;
    }
    (*credit).credits()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_credits(credit: *mut Credit, value: i64) {
    if !credit.is_null() {
        (*credit).set_credits(value);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_current(credit: *mut Credit) -> i64 {
    if credit.is_null() {
        return 0;
    }
    (*credit).current()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_current(credit: *mut Credit, value: i64) {
    if !credit.is_null() {
        (*credit).set_current(value);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_to_redraw(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_to_redraw() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_to_redraw(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_to_redraw(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_up(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_up() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_up(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_up(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_audible(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_audible() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_audible(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_audible(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_get_countdown(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).countdown()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_td_set_countdown(credit: *mut Credit, value: i32) {
    if !credit.is_null() {
        (*credit).set_countdown(value);
    }
}

#[no_mangle]
pub extern "C" fn cnc_credits_td_set_seen_width(width: i32) {
    set_seen_width(width);
}

#[no_mangle]
pub extern "C" fn cnc_credits_td_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_credits_td_draw_reset() {
    reset_draw_record();
}
