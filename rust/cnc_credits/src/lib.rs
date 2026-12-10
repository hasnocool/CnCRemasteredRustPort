//! `CreditClass` from `REDALERT/CREDITS.CPP` / `CREDITS.H` -- the Red Alert
//! credit display.
//!
//! `CREDITS.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **78 own live lines**, and the `*Class` set is `CreditClass` (the
//! module) and `HouseClass` (the player the money is read from). The foreign
//! class is reached through one member and is supplied by `creditsstub.h` as a
//! de-virtualised stub: `HouseClass::Available_Money` is the shipped sum
//! `Credits + Tiberium` (`HOUSE.CPP:1758-1762`).
//!
//! **The arithmetic is the module.** `AI` floors the player's money at zero,
//! returns while the frame has not advanced (unless forced or logic-only),
//! returns when the display already agrees, snaps on `forced`, and otherwise
//! steps by `ABS(Credits-Current) >> 3` clamped by the shipped `Bound` into
//! `[1, 71+72]`, with a one- or three-tick countdown and the up/down sample
//! flags. `Graphic_Logic` derives its X origin from the seen page:
//! `SeenBuff.Get_Width() - 120*RESFACTOR + 80*RESFACTOR` (`RESFACTOR` is 2
//! under the shipped `WIN32`, `DEFINES.H:222`), and prints the running value
//! with `TPF_NOSHADOW|TPF_6PT_GRAD|TPF_CENTER|TPF_BRIGHT_COLOR` (= `0x2116`)
//! beside the mission timer, whose `CDTimerClass` reads the harness-driven
//! `Frame`.
//!
//! The display, sound, timer and map calls are not this unit's arithmetic.
//! They are routed onto the recorders and inputs below, so the differential
//! harness observes the shipped arguments without a screen: the printer's
//! `"%ld"`, the fore `&ColorRemaps[PCOLOR_GREY]` / back `TBLACK` / `0x2116`
//! flags, `VOC_MONEY_UP` 82 / `VOC_MONEY_DOWN` 83 at `fixed(1, 2)`'s raw
//! `0x8000`, and the map redraw flag.

pub use cnc_support::postfix;

mod generated {
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    ColorType_BLACK, ColorType_BLUE, ColorType_TBLACK, CreditClass, HouseClass,
    PlayerColorType_PCOLOR_GREY, TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_BRIGHT_COLOR,
    TextPrintType_TPF_CENTER, TextPrintType_TPF_NOSHADOW, VocType_VOC_MONEY_DOWN,
    VocType_VOC_MONEY_UP,
};

use std::ffi::{c_char, CStr};

/// The shipped `ColorType` names this unit passes (`WWSTD.H:318-340`).
pub const TBLACK: u32 = 0;
pub const BLUE: u32 = 11;
pub const BLACK: u32 = 12;

/// The `VocType : short` samples (`DEFINES.H:3240-3241`).
pub const VOC_MONEY_UP: i32 = 82;
pub const VOC_MONEY_DOWN: i32 = 83;

/// `PCOLOR_GREY` (`DEFINES.H:1234`).
pub const PCOLOR_GREY: i32 = 6;

/// The shipped step bounds: `Bound(adder, 1, 71+72)` (`CREDITS.CPP:180`).
pub const ADDER_MIN: i32 = 1;
pub const ADDER_MAX: i32 = 71 + 72;

/// `RESFACTOR` under the shipped `WIN32` (`DEFINES.H:222`).
pub const RESFACTOR: i32 = 2;

/// `TICKS_PER_SECOND` (`DEFINES.H:3123`).
pub const TICKS_PER_SECOND: u64 = 15;

/// `TPF_NOSHADOW|TPF_6PT_GRAD|TPF_CENTER|TPF_BRIGHT_COLOR`
/// (`DEFINES.H:2860-2874`).
pub const PRINT_FLAGS: u32 = 0x0010 | 0x0006 | 0x0100 | 0x2000;

/// `fixed(1, 2)`'s raw bits (`FIXED.H:83`'s `PRECISION = 1 << 16`).
pub const FIXED_1_2: i32 = 0x8000;

/// What the display closure was asked to do. The layout is identical to the
/// C++ recorder in `cpp/extracted/credits/creditsstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub SoundCalls: i32,
    pub SoundVoc: [i32; 4],
    pub SoundVolume: [i32; 4],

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
static mut FRAME: i64 = 0;
static mut TIMER_STARTED: u64 = 0;
static mut TIMER_DELAY: u64 = 0;
static mut TIMER_WAS_STARTED: bool = false;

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

/// The shipped seen-page width (`EXTERNS.H:127`, `GBUFFER.H:528`).
pub fn seen_width() -> i32 {
    unsafe { SEEN_WIDTH }
}

pub fn set_seen_width(width: i32) {
    unsafe {
        SEEN_WIDTH = width;
    }
}

/// `JSHELL.H:344`'s frame counter, driven by the harness.
pub fn frame() -> i64 {
    unsafe { FRAME }
}

pub fn set_frame(value: i64) {
    unsafe {
        FRAME = value;
    }
}

/// Clear `AI`'s shipped frame guard (`CREDITS.CPP:167`'s `static int _last`),
/// so a test starts with a fresh frame history.
pub fn reset_frame_guard() {
    unsafe {
        *generated::_last_10_get_mut() = 0;
    }
}

/// The mission timer's regulator input (`SCENARIO.H:92`, `FTIMER.H:460-476`).
pub fn set_timer(started: u64, delay: u64, was_started: bool) {
    unsafe {
        TIMER_STARTED = started;
        TIMER_DELAY = delay;
        TIMER_WAS_STARTED = was_started;
    }
}

fn timer_parts() -> (u64, u64) {
    unsafe { (TIMER_STARTED, TIMER_DELAY) }
}

/// `FTIMER.H`'s `CDTimerClass<FrameTimerClass>::Is_Active`:
/// `Started != 0xFFFFFFFFU`.
pub fn timer_is_active() -> bool {
    let (started, _) = timer_parts();
    started != 0xFFFFFFFF_u64
}

/// `FTIMER.H`'s `CDTimerClass<FrameTimerClass>` value: with the inherited
/// regulator's `Frame-Started` inlined, the countdown's
/// `remain`/`max(remain-value, 0)` shape.
pub fn timer_value() -> u64 {
    let (started, delay) = timer_parts();
    let remain = delay;
    if started != 0xFFFFFFFF_u64 {
        let value = frame() as u64;
        return if value < remain { remain - value } else { 0 };
    }
    remain
}

/// `JSHELL.H:173-178`'s shipped clamp: no ordering swap, the given argument
/// order.
pub fn bound(original: i32, min: i32, max: i32) -> i32 {
    if original < min {
        return min;
    }
    if original > max {
        return max;
    }
    original
}

pub(crate) fn rec_sound_effect(voc: i32, volume: i32) {
    unsafe {
        let i = DRAW_RECORD.SoundCalls;
        if i >= 0 && i < 4 {
            DRAW_RECORD.SoundVoc[i as usize] = voc;
            DRAW_RECORD.SoundVolume[i as usize] = volume;
        }
        DRAW_RECORD.SoundCalls += 1;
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
        if i >= 0 && i < 4 {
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
        if i >= 0 && i < 4 {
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
                Tiberium: tiberium,
                Credits: credits,
            },
        }
    }

    /// Rewrite the two fields `Available_Money` sums.
    pub fn set_money(&mut self, tiberium: i64, credits: i64) {
        self.raw.Tiberium = tiberium;
        self.raw.Credits = credits;
    }

    pub fn available_money(&self) -> i64 {
        self.raw.Credits + self.raw.Tiberium
    }
}

/// The credit display: the six shipped fields and the three shipped methods.
pub struct Credit {
    raw: generated::CreditClass,
}

impl Credit {
    /// `CreditClass::CreditClass(void)` (`CREDITS.CPP:56-63`): null display.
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
        self.raw.Credits
    }

    pub fn set_credits(&mut self, value: i64) {
        self.raw.Credits = value;
    }

    pub fn current(&self) -> i64 {
        self.raw.Current
    }

    pub fn set_current(&mut self, value: i64) {
        self.raw.Current = value;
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
pub extern "C" fn cnc_credits_create() -> *mut Credit {
    Box::into_raw(Box::new(Credit::new()))
}

/// # Safety
/// `credit` must come from `cnc_credits_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_destroy(credit: *mut Credit) {
    if !credit.is_null() {
        drop(Box::from_raw(credit));
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_graphic_logic(credit: *mut Credit, forced: i32) {
    if !credit.is_null() {
        (*credit).graphic_logic(forced != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_ai(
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
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_credits(credit: *mut Credit) -> i64 {
    if credit.is_null() {
        return 0;
    }
    (*credit).credits()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_credits(credit: *mut Credit, value: i64) {
    if !credit.is_null() {
        (*credit).set_credits(value);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_current(credit: *mut Credit) -> i64 {
    if credit.is_null() {
        return 0;
    }
    (*credit).current()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_current(credit: *mut Credit, value: i64) {
    if !credit.is_null() {
        (*credit).set_current(value);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_to_redraw(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_to_redraw() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_to_redraw(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_to_redraw(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_up(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_up() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_up(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_up(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_audible(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).is_audible() as i32
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_audible(credit: *mut Credit, flag: i32) {
    if !credit.is_null() {
        (*credit).set_audible(flag != 0);
    }
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_get_countdown(credit: *mut Credit) -> i32 {
    if credit.is_null() {
        return 0;
    }
    (*credit).countdown()
}

/// # Safety
/// `credit` must be a live pointer from `cnc_credits_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_credits_set_countdown(credit: *mut Credit, value: i32) {
    if !credit.is_null() {
        (*credit).set_countdown(value);
    }
}

#[no_mangle]
pub extern "C" fn cnc_credits_set_seen_width(width: i32) {
    set_seen_width(width);
}

#[no_mangle]
pub extern "C" fn cnc_credits_set_frame(frame: i64) {
    set_frame(frame);
}

#[no_mangle]
pub extern "C" fn cnc_credits_set_timer(started: u64, delay: u64, was_started: i32) {
    set_timer(started, delay, was_started != 0);
}

#[no_mangle]
pub extern "C" fn cnc_credits_draw_record() -> *const DrawRecord {
    unsafe { &raw const DRAW_RECORD }
}

#[no_mangle]
pub extern "C" fn cnc_credits_draw_reset() {
    reset_draw_record();
}
