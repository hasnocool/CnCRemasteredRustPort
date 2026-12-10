//! `HelpClass` — `TIBERIANDAWN/HELP.CPP`, translated.
//!
//! The help processor is the pop-up tooltip: it remembers a text number and the
//! cursor position, waits out `HELP_DELAY` ticks, and then prints the text next
//! to the mouse with an optional second line showing an item's cost.
//!
//! **The shipped state is the whole risk.** `HelpClass::HelpClass`
//! (`HELP.CPP:83-93`) starts `Color` at `LTGREY` (14), `Text` at `TXT_NONE`
//! (0) and the pop-up timer at 0; `Draw_It` prints only when there is text and
//! either the draw is forced or the timer has expired (`HELP.CPP:265-269`).
//! `Set_Text` recomputes the width and the draw position, right-justifying when
//! the text was requested with an explicit position and otherwise offsetting by
//! `(X_OFFSET, Y_OFFSET)` = (10, 0) and clamping to the tactical-map edges
//! (`HELP.CPP:311-345`). The cost line adds `$<cost>` under the text and draws
//! the underline at `MIN(width+1, Width) - 1` (`HELP.CPP:283-291`).
//!
//! **This is the Tiberian Dawn twin.** Its base chain is
//! `HelpClass : TabClass : SidebarClass : PowerClass : RadarClass :
//! DisplayClass`; `cpp/extracted/help_td/helpstub.h` flattens the reached part
//! of that chain (the `DisplayClass` fields and the five `TabClass` entries the
//! module calls) into a single base, because cpp2rust cannot translate concrete
//! inheritance. The translator emits the base fields as a prefix? No — it drops
//! them; `tools/patch_help_td_output.py` asserts the flattened field set, makes
//! it public, and rebinds every base call onto the recorders below.
//!
//! The display, timer and string calls are not this unit's arithmetic. They are
//! recorded here in the same layout as `cpp/extracted/help_td/helpstub.cpp`, so
//! the differential harness observes every shipped argument without a screen.
//!
//! Pinned widths: `COORDINATE` is 4 bytes (`DEFINES.H:1648`'s Win32 `unsigned
//! long`), `CELL` is 2, `CountDownTimerClass`'s `long` is 4.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_char;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::LazyLock;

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

/// `CONQUER.H:16`.
pub const TXT_NONE: i32 = 0;
/// `DEFINES.H:279`.
pub const REFRESH_EOL: i16 = 32767;
/// `DEFINES.H:2149`'s `TIMER_SECOND`, and the class enum's `HELP_DELAY`.
pub const TIMER_SECOND: i32 = 60;
pub const HELP_DELAY: i32 = TIMER_SECOND;
/// `HELP.H:129-131`'s class enum.
pub const Y_OFFSET: i32 = 0;
pub const X_OFFSET: i32 = 10;
/// `WIN32LIB/WWSTD.H:203-218`'s `ColorType` entries the unit passes.
pub const LTGREY: i32 = 14;
pub const BLACK: i32 = 12;
/// `DEFINES.H:1902,1906`'s print flags, combined.
pub const TPF_MAP: u16 = 0x0007;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const HELP_TEXT_FLAGS: u16 = TPF_MAP | TPF_NOSHADOW;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/help_td/helpstub.cpp`; the harness compares them
/// field by field.
#[repr(C)]
pub struct HelpRecord {
    pub BaseInitClearCalls: i32,
    pub BaseAICalls: i32,
    pub BaseAIInput: [i32; 4],
    pub BaseAIX: [i32; 4],
    pub BaseAIY: [i32; 4],
    pub BaseDrawItCalls: i32,
    pub BaseDrawItComplete: [i32; 4],
    pub BaseScrollMapCalls: i32,
    pub BaseScrollFacing: [i32; 4],
    pub BaseScrollDistance: [i32; 4],
    pub BaseScrollReally: [i32; 4],
    pub BaseSetTacticalCalls: i32,
    pub BaseSetTacticalCoord: [u32; 4],

    pub TimerSetCalls: i32,
    pub TimerSetValue: [i32; 4],
    pub TimerSetStart: [i32; 4],
    pub TimerStartCalls: i32,
    pub TimerTimeCalls: i32,
    pub TimerTime: i32,
    pub ShippedDelay: i32,

    pub MouseX: i32,
    pub MouseY: i32,

    pub RefreshCalls: i32,
    pub RefreshCell: [i32; 4],
    pub RefreshList: [[i32; 4]; 4],

    pub OverlapListCalls: i32,
    pub OverlapText: [[i8; 32]; 4],
    pub OverlapX: [i32; 4],
    pub OverlapY: [i32; 4],
    pub OverlapLines: [i32; 4],

    pub WidthCalls: i32,
    pub WidthString: [[i8; 32]; 4],
    pub WidthResult: [u32; 4],

    pub FancyCalls: i32,
    pub FancyKind: [i32; 4],
    pub FancyTextNum: [i32; 4],
    pub FancyString: [[i8; 32]; 4],
    pub FancyX: [u32; 4],
    pub FancyY: [u32; 4],
    pub FancyFore: [u32; 4],
    pub FancyBack: [u32; 4],
    pub FancyFlag: [u32; 4],

    pub LockCalls: i32,
    pub UnlockCalls: i32,
    pub LockResult: i32,

    pub RectCalls: i32,
    pub RectSX: [i32; 4],
    pub RectSY: [i32; 4],
    pub RectDX: [i32; 4],
    pub RectDY: [i32; 4],
    pub RectColor: [i32; 4],

    pub LineCalls: i32,
    pub LineSX: [i32; 4],
    pub LineSY: [i32; 4],
    pub LineDX: [i32; 4],
    pub LineDY: [i32; 4],
    pub LineColor: [i32; 4],

    pub TextStringCalls: i32,
    pub TextStringBuf: [i8; 64],
}

static RECORD: LazyLock<HelpRecord> = LazyLock::new(|| unsafe { std::mem::zeroed() });

/// The font height is a display global in the shipped code
/// (`WIN32LIB/FONT.H:106`); the harness supplies it.
static FONT_HEIGHT: AtomicI32 = AtomicI32::new(8);

fn record() -> *mut HelpRecord {
    &*RECORD as *const HelpRecord as *mut HelpRecord
}

unsafe fn record_ref() -> &'static mut HelpRecord {
    &mut *record()
}

fn copy_into(dest: &mut [i8; 32], src: *const c_char) {
    dest.fill(0);
    if src.is_null() {
        return;
    }
    let mut i = 0;
    while i < 31 {
        let ch = unsafe { *src.add(i) };
        if ch == 0 {
            break;
        }
        dest[i] = ch;
        i += 1;
    }
}

fn text_string_into(n: i32) -> *const c_char {
    let rec = unsafe { record_ref() };
    rec.TextStringCalls += 1;
    rec.TextStringBuf.fill(0);
    let mut i = 0usize;
    rec.TextStringBuf[i] = b'T' as i8;
    i += 1;
    rec.TextStringBuf[i] = b'#' as i8;
    i += 1;
    let mut value = n;
    if value < 0 {
        rec.TextStringBuf[i] = b'-' as i8;
        i += 1;
        value = -value;
    }
    let mut digits = [0u8; 16];
    let mut count = 0usize;
    if value == 0 {
        digits[count] = b'0';
        count += 1;
    }
    while value > 0 && count < 15 {
        digits[count] = b'0' + (value % 10) as u8;
        count += 1;
        value /= 10;
    }
    while count > 0 {
        count -= 1;
        rec.TextStringBuf[i] = digits[count] as i8;
        i += 1;
    }
    rec.TextStringBuf[i] = 0;
    rec.TextStringBuf.as_ptr()
}

static mut OVERLAP: [i16; 30] = [0; 30];

// ---------------------------------------------------------------------------
// The recorders the patched translation calls.
// ---------------------------------------------------------------------------

pub(crate) fn rec_base_init_clear() {
    unsafe { record_ref() }.BaseInitClearCalls += 1;
}

pub(crate) fn rec_base_ai(input: u32, x: i32, y: i32) {
    let rec = unsafe { record_ref() };
    let i = rec.BaseAICalls;
    if i < 4 {
        rec.BaseAIInput[i as usize] = input as i32;
        rec.BaseAIX[i as usize] = x;
        rec.BaseAIY[i as usize] = y;
    }
    rec.BaseAICalls += 1;
}

pub(crate) fn rec_base_draw_it(complete: bool) {
    let rec = unsafe { record_ref() };
    let i = rec.BaseDrawItCalls;
    if i < 4 {
        rec.BaseDrawItComplete[i as usize] = complete as i32;
    }
    rec.BaseDrawItCalls += 1;
}

pub(crate) fn rec_base_scroll_map(facing: i32, distance: i32, really: bool) -> bool {
    let rec = unsafe { record_ref() };
    let i = rec.BaseScrollMapCalls;
    if i < 4 {
        rec.BaseScrollFacing[i as usize] = facing;
        rec.BaseScrollDistance[i as usize] = distance;
        rec.BaseScrollReally[i as usize] = really as i32;
    }
    rec.BaseScrollMapCalls += 1;
    true
}

pub(crate) fn rec_base_set_tactical_position(coord: u32) {
    let rec = unsafe { record_ref() };
    let i = rec.BaseSetTacticalCalls;
    if i < 4 {
        rec.BaseSetTacticalCoord[i as usize] = coord;
    }
    rec.BaseSetTacticalCalls += 1;
}

pub(crate) fn rec_timer_set(set: i32, start: i32) {
    let rec = unsafe { record_ref() };
    let i = rec.TimerSetCalls;
    if i < 4 {
        rec.TimerSetValue[i as usize] = set;
        rec.TimerSetStart[i as usize] = start;
    }
    rec.TimerSetCalls += 1;
}

pub(crate) fn rec_timer_start() -> i32 {
    unsafe { record_ref() }.TimerStartCalls += 1;
    unsafe { record_ref() }.TimerTime
}

pub(crate) fn rec_timer_time() -> i32 {
    let rec = unsafe { record_ref() };
    rec.TimerTimeCalls += 1;
    rec.TimerTime
}

pub(crate) fn rec_lock() -> bool {
    let rec = unsafe { record_ref() };
    rec.LockCalls += 1;
    rec.LockResult != 0
}

pub(crate) fn rec_unlock() -> bool {
    unsafe { record_ref() }.UnlockCalls += 1;
    true
}

pub(crate) fn rec_draw_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    let rec = unsafe { record_ref() };
    let i = rec.RectCalls;
    if i < 4 {
        rec.RectSX[i as usize] = sx;
        rec.RectSY[i as usize] = sy;
        rec.RectDX[i as usize] = dx;
        rec.RectDY[i as usize] = dy;
        rec.RectColor[i as usize] = color as i32;
    }
    rec.RectCalls += 1;
}

pub(crate) fn rec_draw_line(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    let rec = unsafe { record_ref() };
    let i = rec.LineCalls;
    if i < 4 {
        rec.LineSX[i as usize] = sx;
        rec.LineSY[i as usize] = sy;
        rec.LineDX[i as usize] = dx;
        rec.LineDY[i as usize] = dy;
        rec.LineColor[i as usize] = color as i32;
    }
    rec.LineCalls += 1;
}

pub(crate) fn rec_fancy_text_number(num: i32, x: u32, y: u32, fore: u32, back: u32, flag: u16) {
    let rec = unsafe { record_ref() };
    let i = rec.FancyCalls;
    if i < 4 {
        rec.FancyKind[i as usize] = 0;
        rec.FancyTextNum[i as usize] = num;
        rec.FancyString[i as usize] = [0; 32];
        rec.FancyX[i as usize] = x;
        rec.FancyY[i as usize] = y;
        rec.FancyFore[i as usize] = fore;
        rec.FancyBack[i as usize] = back;
        rec.FancyFlag[i as usize] = flag as u32;
    }
    rec.FancyCalls += 1;
}

pub(crate) fn rec_fancy_text_string(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
) {
    let rec = unsafe { record_ref() };
    let i = rec.FancyCalls;
    if i < 4 {
        rec.FancyKind[i as usize] = 1;
        rec.FancyTextNum[i as usize] = -1;
        copy_into(&mut rec.FancyString[i as usize], text);
        rec.FancyX[i as usize] = x;
        rec.FancyY[i as usize] = y;
        rec.FancyFore[i as usize] = fore;
        rec.FancyBack[i as usize] = back;
        rec.FancyFlag[i as usize] = flag as u32;
    }
    rec.FancyCalls += 1;
}

pub(crate) fn rec_string_pixel_width(text: *const c_char) -> u32 {
    let rec = unsafe { record_ref() };
    let i = rec.WidthCalls;
    if i < 4 {
        copy_into(&mut rec.WidthString[i as usize], text);
    }
    rec.WidthCalls += 1;
    let mut len = 0u32;
    if !text.is_null() {
        while unsafe { *text.add(len as usize) } != 0 {
            len += 1;
        }
    }
    if i < 4 {
        rec.WidthResult[i as usize] = len * 7;
    }
    len * 7
}

pub(crate) fn rec_text_string(n: i32) -> *const c_char {
    text_string_into(n)
}

pub(crate) fn coord_cell(coord: u32) -> i16 {
    /* `FUNCTION.H:199`'s shipped expression, on the 32-bit coordinate. */
    let high = coord >> 16;
    (((high & 0xFF00) >> 2) | ((coord >> 8) & 0xFF)) as i16
}

pub(crate) fn rec_mouse_x() -> i32 {
    unsafe { record_ref() }.MouseX
}

pub(crate) fn rec_mouse_y() -> i32 {
    unsafe { record_ref() }.MouseY
}

pub(crate) fn rec_refresh_cells(cell: i16, list: *const i16) {
    let rec = unsafe { record_ref() };
    let i = rec.RefreshCalls;
    if i < 4 {
        rec.RefreshCell[i as usize] = cell as i32;
        for j in 0..4 {
            rec.RefreshList[i as usize][j] = if list.is_null() {
                -1
            } else {
                (unsafe { *list.add(j) }) as i32
            };
        }
    }
    rec.RefreshCalls += 1;
}

pub(crate) fn rec_text_overlap_list(text: *const c_char, x: i32, y: i32, lines: i32) -> *const i16 {
    let rec = unsafe { record_ref() };
    let i = rec.OverlapListCalls;
    if i < 4 {
        copy_into(&mut rec.OverlapText[i as usize], text);
        rec.OverlapX[i as usize] = x;
        rec.OverlapY[i as usize] = y;
        rec.OverlapLines[i as usize] = lines;
    }
    rec.OverlapListCalls += 1;

    let mut len = 0usize;
    if !text.is_null() {
        while unsafe { *text.add(len) } != 0 {
            len += 1;
        }
    }
    if len == 0 {
        len = 1;
    }
    unsafe {
        for j in 0..30 {
            let ch = if text.is_null() {
                0u8
            } else {
                (*text.add(j % len)) as u8
            };
            OVERLAP[j] = ((j as i32 * 37 + x * 3 + y * 5 + lines * 11 + ch as i32) & 0x7FFF) as i16;
        }
        (*std::ptr::addr_of_mut!(OVERLAP)).as_ptr()
    }
}

pub(crate) fn font_height() -> i32 {
    FONT_HEIGHT.load(Ordering::Relaxed)
}

/// Reset the recorder to the harness's starting inputs. The C++ side's
/// `CNC_Help_Record_Reset` performs the same reset.
pub fn reset_records() {
    let rec = unsafe { record_ref() };
    unsafe { std::ptr::write(rec, std::mem::zeroed()) };
    for i in 0..4 {
        rec.BaseAIInput[i] = -1;
        rec.BaseAIX[i] = -1;
        rec.BaseAIY[i] = -1;
        rec.BaseDrawItComplete[i] = -1;
        rec.BaseScrollFacing[i] = -1;
        rec.BaseScrollDistance[i] = -1;
        rec.BaseScrollReally[i] = -1;
        rec.BaseSetTacticalCoord[i] = 0xFFFF_FFFF;
        rec.TimerSetValue[i] = -1;
        rec.TimerSetStart[i] = -1;
        rec.RefreshCell[i] = -1;
        for j in 0..4 {
            rec.RefreshList[i][j] = -1;
        }
        rec.OverlapX[i] = -1;
        rec.OverlapY[i] = -1;
        rec.OverlapLines[i] = -1;
        rec.FancyKind[i] = -1;
        rec.FancyTextNum[i] = -1;
        rec.RectSX[i] = -1;
        rec.RectSY[i] = -1;
        rec.RectDX[i] = -1;
        rec.RectDY[i] = -1;
        rec.RectColor[i] = -1;
        rec.LineSX[i] = -1;
        rec.LineSY[i] = -1;
        rec.LineDX[i] = -1;
        rec.LineDY[i] = -1;
        rec.LineColor[i] = -1;
    }
    rec.ShippedDelay = HELP_DELAY;
    rec.MouseX = -7;
    rec.MouseY = -9;
    rec.LockResult = 1;
    rec.TimerTime = 0;
    FONT_HEIGHT.store(8, Ordering::Relaxed);
}

// ---------------------------------------------------------------------------
// The wrapper.
// ---------------------------------------------------------------------------

/// The help processor, with the flattened `TabClass`/`DisplayClass` prefix.
#[derive(Clone)]
pub struct Help {
    inner: HelpClass,
}

impl Default for Help {
    fn default() -> Self {
        Self::new()
    }
}

impl Help {
    /// The shipped constructor (`HELP.CPP:83-93`), including the `LTGREY`
    /// foreground and the timer start that the translator's default drops.
    pub fn new() -> Self {
        let mut help = Help {
            inner: HelpClass::default(),
        };
        // The translated default restores `Color = LTGREY` and the timer start
        // through the patched `Default` impl.
        let _ = &mut help.inner;
        help
    }

    /// `Init_Clear`: the base clear, then `Set_Text(TXT_NONE)`.
    pub fn init_clear(&mut self) {
        unsafe { self.inner.Init_Clear() }
    }

    /// `Help_Text`: record the new text, position and timer delay.
    pub fn help_text(&mut self, text: i32, x: i32, y: i32, color: i32, quick: bool, cost: i32) {
        unsafe { HelpClass::Help_Text(&raw mut self.inner, text, x, y, color, quick, cost) }
    }

    /// `AI`: the pop-up delay and the mouse-move reset.
    pub fn ai(&mut self, key: &mut u32, x: i32, y: i32) {
        unsafe { self.inner.AI(key, x, y) }
    }

    /// `Draw_It`: print when forced or when the timer has expired.
    pub fn draw_it(&mut self, forced: bool) {
        unsafe { self.inner.Draw_It(forced) }
    }

    /// `Set_Text`: recompute the width and the clamped draw position.
    pub fn set_text(&mut self, text: i32) {
        unsafe { HelpClass::Set_Text(&raw mut self.inner, text) }
    }

    /// `Overlap_List`: the refresh list for the cells under the text.
    pub fn overlap_list(&self) -> *const i16 {
        unsafe { HelpClass::Overlap_List(&raw const self.inner) }
    }

    /// `Scroll_Map`: reset the text when the map really scrolls.
    pub fn scroll_map(&mut self, facing: u8, distance: &mut i32, really: bool) -> bool {
        unsafe { self.inner.Scroll_Map(facing, distance, really) }
    }

    /// `Set_Cost`: the optional second line's cost.
    pub fn set_cost(&mut self, cost: i32) {
        unsafe { HelpClass::Set_Cost(&raw mut self.inner, cost) }
    }

    /// `Set_Tactical_Position`: reset the text when the map jumps.
    pub fn set_tactical_position(&mut self, coord: u32) {
        unsafe { self.inner.Set_Tactical_Position(coord) }
    }

    pub fn text(&self) -> i32 {
        self.inner.Text
    }
    pub fn x(&self) -> i32 {
        self.inner.X
    }
    pub fn y(&self) -> i32 {
        self.inner.Y
    }
    pub fn draw_x(&self) -> i32 {
        self.inner.DrawX
    }
    pub fn draw_y(&self) -> i32 {
        self.inner.DrawY
    }
    pub fn width(&self) -> i32 {
        self.inner.Width
    }
    pub fn color(&self) -> i32 {
        self.inner.Color
    }
    pub fn cost(&self) -> i32 {
        self.inner.Cost
    }
    pub fn is_right(&self) -> bool {
        self.inner.IsRight != 0
    }
    pub fn tactical_coord(&self) -> u32 {
        self.inner.TacticalCoord
    }

    pub fn set_text_number(&mut self, text: i32) {
        self.inner.Text = text;
    }
    pub fn set_x(&mut self, x: i32) {
        self.inner.X = x;
    }
    pub fn set_y(&mut self, y: i32) {
        self.inner.Y = y;
    }
    pub fn set_color(&mut self, color: i32) {
        self.inner.Color = color;
    }
    pub fn set_tactical_coord(&mut self, coord: u32) {
        self.inner.TacticalCoord = coord;
    }
    pub fn set_tac_pixel(&mut self, x: i32, y: i32) {
        self.inner.TacPixelX = x;
        self.inner.TacPixelY = y;
    }
    pub fn set_tac_lepton(&mut self, width: i32, height: i32) {
        self.inner.TacLeptonWidth = width;
        self.inner.TacLeptonHeight = height;
    }
    pub fn set_is_right(&mut self, flag: bool) {
        self.inner.IsRight = flag as u32;
    }

    /// The 30-entry refresh list, for the harness and the parity tests.
    pub fn overlap_list_values(&self) -> [i16; 30] {
        unsafe { *OverlapList_7_get() }
    }
}

pub fn set_inputs(
    timer_time: i32,
    mouse_x: i32,
    mouse_y: i32,
    font_height_value: i32,
    lock_result: i32,
) {
    let rec = unsafe { record_ref() };
    rec.TimerTime = timer_time;
    rec.MouseX = mouse_x;
    rec.MouseY = mouse_y;
    rec.LockResult = lock_result;
    FONT_HEIGHT.store(font_height_value, Ordering::Relaxed);
}

pub fn record_ptr() -> *const HelpRecord {
    record()
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_create() -> *mut Help {
    Box::into_raw(Box::new(Help::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_destroy(help: *mut Help) {
    if !help.is_null() {
        drop(Box::from_raw(help));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_init_clear(help: *mut Help) {
    (*help).init_clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_help_text(
    help: *mut Help,
    text: i32,
    x: i32,
    y: i32,
    color: i32,
    quick: i32,
    cost: i32,
) {
    (*help).help_text(text, x, y, color, quick != 0, cost);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_ai(help: *mut Help, key: u32, x: i32, y: i32) -> u32 {
    let mut k = key;
    (*help).ai(&mut k, x, y);
    k
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_draw_it(help: *mut Help, forced: i32) {
    (*help).draw_it(forced != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_text(help: *mut Help, text: i32) {
    (*help).set_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_cost(help: *mut Help, cost: i32) {
    (*help).set_cost(cost);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_scroll_map(
    help: *mut Help,
    facing: u8,
    distance: *mut i32,
    really: i32,
) -> i32 {
    (*help).scroll_map(facing, &mut *distance, really != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_tactical_position(help: *mut Help, coord: u32) {
    (*help).set_tactical_position(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_text(help: *const Help) -> i32 {
    (*help).text()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_x(help: *const Help) -> i32 {
    (*help).x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_y(help: *const Help) -> i32 {
    (*help).y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_draw_x(help: *const Help) -> i32 {
    (*help).draw_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_draw_y(help: *const Help) -> i32 {
    (*help).draw_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_width(help: *const Help) -> i32 {
    (*help).width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_color(help: *const Help) -> i32 {
    (*help).color()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_cost(help: *const Help) -> i32 {
    (*help).cost()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_is_right(help: *const Help) -> i32 {
    (*help).is_right() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_tactical_coord(help: *const Help) -> u32 {
    (*help).tactical_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_text_number(help: *mut Help, text: i32) {
    (*help).set_text_number(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_x(help: *mut Help, x: i32) {
    (*help).set_x(x);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_y(help: *mut Help, y: i32) {
    (*help).set_y(y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_color(help: *mut Help, color: i32) {
    (*help).set_color(color);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_tactical_coord(help: *mut Help, coord: u32) {
    (*help).set_tactical_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_tac_pixel(help: *mut Help, x: i32, y: i32) {
    (*help).set_tac_pixel(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_tac_lepton(help: *mut Help, w: i32, h: i32) {
    (*help).set_tac_lepton(w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_is_right(help: *mut Help, flag: i32) {
    (*help).set_is_right(flag != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_overlap_list_value(help: *const Help, index: i32) -> i32 {
    (*help).overlap_list_values()[index as usize] as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_overlap_list_ptr(help: *const Help) -> *const i16 {
    (*help).overlap_list()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_reset() {
    reset_records();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_set_inputs(
    timer_time: i32,
    mouse_x: i32,
    mouse_y: i32,
    font_height_value: i32,
    lock_result: i32,
) {
    set_inputs(timer_time, mouse_x, mouse_y, font_height_value, lock_result);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_td_record() -> *const HelpRecord {
    record_ptr()
}

#[test]
fn the_crate_is_wired() {
    reset_records();
    let mut help = Help::new();
    // `HELP.CPP:83-93`: TEXT none, the LTGREY foreground, no position yet.
    assert_eq!(help.text(), TXT_NONE);
    assert_eq!(help.color(), LTGREY);
    assert_eq!(help.x(), 0);
    assert_eq!(help.y(), 0);
    assert_eq!(help.width(), 0);
    assert_eq!(help.cost(), 0);
    assert!(!help.is_right());
    // `CountDownTimer.Set(0)` in the constructor is the first recorded set.
    assert_eq!(unsafe { (*record_ptr()).TimerSetValue[0] }, 0);
    assert_eq!(unsafe { (*record_ptr()).TimerSetStart[0] }, 1);

    // `Help_Text` records the text and starts the delay.
    help.help_text(1234, 40, 50, BLACK, false, 0);
    assert_eq!(help.text(), 1234);
    assert_eq!(help.x(), 40);
    assert_eq!(help.y(), 50);
    assert_eq!(help.color(), BLACK);
    assert!(help.is_right(), "explicit coordinates are right-justified");
    assert_eq!(unsafe { (*record_ptr()).TimerSetValue[1] }, HELP_DELAY);
    assert_eq!(unsafe { (*record_ptr()).TimerSetStart[1] }, 1);
}
