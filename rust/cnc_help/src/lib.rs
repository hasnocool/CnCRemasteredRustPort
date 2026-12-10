//! `HelpClass` — `REDALERT/HELP.CPP`, translated.
//!
//! The help processor is the pop-up tooltip: it remembers a text number and the
//! cursor position, waits out `HELP_DELAY` ticks, and then prints the text next
//! to the mouse with an optional second line showing an item's cost.
//!
//! **The shipped state is the whole risk.** `HelpClass::HelpClass`
//! (`HELP.CPP:77-91`) starts `Color` at `LTGREY` (14) and the pop-up timer at 0;
//! `Draw_It` sets `forced = false` and prints only when there is text and the
//! timer has expired (`HELP.CPP:265-291`). `Set_Text` recomputes the width and
//! the draw position, right-justifying when the text was requested with an
//! explicit position and otherwise offsetting by `(X_OFFSET, Y_OFFSET)` = (12, 0)
//! and clamping to the tactical-map edges, scaled by `RESFACTOR` 2
//! (`HELP.CPP:311-345`). The cost line adds `$<cost>` under the text and draws
//! the underline at `min(width+1, Width) - 1` (`HELP.CPP:283-291`).
//!
//! **Red Alert is not the Tiberian Dawn twin.** Its `Help_Text` has no cost
//! parameter and always sets `Color = HELP_TEXT_COLOR` (80), resetting `Cost`
//! to 0; its overlap buffer is 60 entries and `Text_Overlap_List` takes three
//! arguments; its timer is a member `CDTimerClass<SystemTimerClass>` whose
//! conversion and assignment are the shipped countdown surface.
//!
//! **The base closure.** Its chain is
//! `HelpClass : TabClass : SidebarClass : PowerClass : RadarClass :
//! DisplayClass`; `cpp/extracted/help/helpstub.h` flattens the reached part of
//! that chain (the `DisplayClass` fields and the five `TabClass` entries the
//! module calls) into a single base, because cpp2rust cannot translate concrete
//! inheritance. The translator drops the base fields; the normalizer hoists
//! them, and `tools/patch_help_output.py` asserts them, makes the module's
//! fields public, restores the constructor's foreground, and rebinds every base
//! and display call onto the recorders below.
//!
//! The display, timer and string calls are not this unit's arithmetic. They are
//! recorded here in the same layout as `cpp/extracted/help/helpstub.cpp`, so the
//! differential harness observes every shipped argument without a screen.
//!
//! Pinned widths: `COORDINATE` is 4 bytes (`DEFINES.H:1648`'s Win32 `unsigned
//! long`), `CELL` is 2, `LEPTON` is 2, and `CDTimerClass`'s `unsigned long` is
//! 4.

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
/// `DEFINES.H:518`.
pub const REFRESH_EOL: i16 = 32767;
/// `DEFINES.H:3116`'s `TIMER_SECOND`, and the class enum's `HELP_DELAY`.
pub const TIMER_SECOND: i32 = 60;
pub const HELP_DELAY: i32 = TIMER_SECOND;
/// `HELP.H:126-129`'s class enum.
pub const Y_OFFSET: i32 = 0;
pub const X_OFFSET: i32 = 12;
/// `HELP.H:40`.
pub const HELP_TEXT_COLOR: i32 = 80;
/// `WIN32LIB/wwstd.h:334,336`'s `ColorType` entries the unit passes.
pub const LTGREY: i32 = 14;
pub const BLACK: i32 = 12;
/// `DEFINES.H:2861,2867`'s print flags, combined.
pub const TPF_MAP: u16 = 0x0007;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const HELP_TEXT_FLAGS: u16 = TPF_MAP | TPF_NOSHADOW;

/// The size of the refresh buffer (`HELP.H:130`).
pub const OVERLAP_LIST_SIZE: usize = 60;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/help/helpstub.cpp`; the harness compares them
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

    pub MouseX: i32,
    pub MouseY: i32,

    pub RefreshCalls: i32,
    pub RefreshCell: [i32; 4],
    pub RefreshList: [[i32; 4]; 4],

    pub OverlapListCalls: i32,
    pub OverlapText: [[i8; 32]; 4],
    pub OverlapX: [i32; 4],
    pub OverlapY: [i32; 4],

    pub WidthCalls: i32,
    pub WidthString: [[i8; 32]; 4],
    pub WidthResult: [u32; 4],

    pub PrintCalls: i32,
    pub PrintKind: [i32; 4],
    pub PrintTextNum: [i32; 4],
    pub PrintString: [[i8; 32]; 4],
    pub PrintX: [u32; 4],
    pub PrintY: [u32; 4],
    pub PrintFore: [u32; 4],
    pub PrintBack: [u32; 4],
    pub PrintFlag: [u32; 4],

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

static mut OVERLAP: [i16; OVERLAP_LIST_SIZE] = [0; OVERLAP_LIST_SIZE];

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

pub(crate) fn rec_plain_text_number(num: i32, x: u32, y: u32, fore: u32, back: u32, flag: u16) {
    let rec = unsafe { record_ref() };
    let i = rec.PrintCalls;
    if i < 4 {
        rec.PrintKind[i as usize] = 0;
        rec.PrintTextNum[i as usize] = num;
        rec.PrintString[i as usize] = [0; 32];
        rec.PrintX[i as usize] = x;
        rec.PrintY[i as usize] = y;
        rec.PrintFore[i as usize] = fore;
        rec.PrintBack[i as usize] = back;
        rec.PrintFlag[i as usize] = flag as u32;
    }
    rec.PrintCalls += 1;
}

pub(crate) fn rec_plain_text_string(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
) {
    let rec = unsafe { record_ref() };
    let i = rec.PrintCalls;
    if i < 4 {
        rec.PrintKind[i as usize] = 1;
        rec.PrintTextNum[i as usize] = -1;
        copy_into(&mut rec.PrintString[i as usize], text);
        rec.PrintX[i as usize] = x;
        rec.PrintY[i as usize] = y;
        rec.PrintFore[i as usize] = fore;
        rec.PrintBack[i as usize] = back;
        rec.PrintFlag[i as usize] = flag as u32;
    }
    rec.PrintCalls += 1;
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
    /* The shipped composite's bitfields, on the 32-bit coordinate. */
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

pub(crate) fn rec_text_overlap_list(text: *const c_char, x: i32, y: i32) -> *const i16 {
    let rec = unsafe { record_ref() };
    let i = rec.OverlapListCalls;
    if i < 4 {
        copy_into(&mut rec.OverlapText[i as usize], text);
        rec.OverlapX[i as usize] = x;
        rec.OverlapY[i as usize] = y;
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
        for j in 0..OVERLAP_LIST_SIZE {
            let ch = if text.is_null() {
                0u8
            } else {
                (*text.add(j % len)) as u8
            };
            OVERLAP[j] = ((j as i32 * 37 + x * 3 + y * 5 + ch as i32) & 0x7FFF) as i16;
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
        rec.RefreshCell[i] = -1;
        for j in 0..4 {
            rec.RefreshList[i][j] = -1;
        }
        rec.OverlapX[i] = -1;
        rec.OverlapY[i] = -1;
        rec.PrintKind[i] = -1;
        rec.PrintTextNum[i] = -1;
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
    rec.MouseX = -7;
    rec.MouseY = -9;
    rec.LockResult = 1;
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
    /// The shipped constructor (`HELP.CPP:77-91`), including the `LTGREY`
    /// foreground that the translator's default drops. The timer member is
    /// zero, the shipped `CountDownTimer(0)`.
    pub fn new() -> Self {
        Help {
            inner: HelpClass::default(),
        }
    }

    /// `Init_Clear`: the base clear, then `Set_Text(TXT_NONE)`.
    pub fn init_clear(&mut self) {
        unsafe { self.inner.Init_Clear() }
    }

    /// `Help_Text`: record the new text, position and timer delay. The shipped
    /// Red Alert body ignores `color` and always stores `HELP_TEXT_COLOR`, and
    /// resets `Cost` to 0.
    pub fn help_text(&mut self, text: i32, x: i32, y: i32, color: i32, quick: bool) {
        unsafe { HelpClass::Help_Text(&raw mut self.inner, text, x, y, color, quick) }
    }

    /// `AI`: the pop-up delay and the mouse-move reset.
    pub fn ai(&mut self, key: &mut u32, x: i32, y: i32) {
        unsafe { self.inner.AI(key, x, y) }
    }

    /// `Draw_It`: print when the timer has expired. The shipped body sets
    /// `forced = false` before the test, so the argument never forces a draw.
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

    /// Set the pop-up timer directly; the harness's substitute for elapsed
    /// ticks. `0` is the expired state.
    pub fn set_timer(&mut self, value: u32) {
        unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_2(
                &raw mut self.inner.CountDownTimer,
                value,
            );
        }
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
    pub fn set_tac_lepton(&mut self, width: u16, height: u16) {
        self.inner.TacLeptonWidth = width;
        self.inner.TacLeptonHeight = height;
    }
    pub fn set_is_right(&mut self, flag: bool) {
        self.inner.IsRight = flag as u32;
    }

    /// The 60-entry refresh list, for the harness and the parity tests.
    pub fn overlap_list_values(&self) -> [i16; OVERLAP_LIST_SIZE] {
        unsafe { *OverlapList_6_get() }
    }
}

pub fn set_inputs(mouse_x: i32, mouse_y: i32, font_height_value: i32, lock_result: i32) {
    let rec = unsafe { record_ref() };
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
pub unsafe extern "C" fn cnc_help_create() -> *mut Help {
    Box::into_raw(Box::new(Help::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_destroy(help: *mut Help) {
    if !help.is_null() {
        drop(Box::from_raw(help));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_init_clear(help: *mut Help) {
    (*help).init_clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_help_text(
    help: *mut Help,
    text: i32,
    x: i32,
    y: i32,
    color: i32,
    quick: i32,
) {
    (*help).help_text(text, x, y, color, quick != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_ai(help: *mut Help, key: u32, x: i32, y: i32) -> u32 {
    let mut k = key;
    (*help).ai(&mut k, x, y);
    k
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_draw_it(help: *mut Help, forced: i32) {
    (*help).draw_it(forced != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_text(help: *mut Help, text: i32) {
    (*help).set_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_cost(help: *mut Help, cost: i32) {
    (*help).set_cost(cost);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_scroll_map(
    help: *mut Help,
    facing: u8,
    distance: *mut i32,
    really: i32,
) -> i32 {
    (*help).scroll_map(facing, &mut *distance, really != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_tactical_position(help: *mut Help, coord: u32) {
    (*help).set_tactical_position(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_timer(help: *mut Help, value: u32) {
    (*help).set_timer(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_text(help: *const Help) -> i32 {
    (*help).text()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_x(help: *const Help) -> i32 {
    (*help).x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_y(help: *const Help) -> i32 {
    (*help).y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_draw_x(help: *const Help) -> i32 {
    (*help).draw_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_draw_y(help: *const Help) -> i32 {
    (*help).draw_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_width(help: *const Help) -> i32 {
    (*help).width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_color(help: *const Help) -> i32 {
    (*help).color()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_cost(help: *const Help) -> i32 {
    (*help).cost()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_is_right(help: *const Help) -> i32 {
    (*help).is_right() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_tactical_coord(help: *const Help) -> u32 {
    (*help).tactical_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_text_number(help: *mut Help, text: i32) {
    (*help).set_text_number(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_x(help: *mut Help, x: i32) {
    (*help).set_x(x);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_y(help: *mut Help, y: i32) {
    (*help).set_y(y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_color(help: *mut Help, color: i32) {
    (*help).set_color(color);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_tactical_coord(help: *mut Help, coord: u32) {
    (*help).set_tactical_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_tac_pixel(help: *mut Help, x: i32, y: i32) {
    (*help).set_tac_pixel(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_tac_lepton(help: *mut Help, w: i32, h: i32) {
    (*help).set_tac_lepton(w as u16, h as u16);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_is_right(help: *mut Help, flag: i32) {
    (*help).set_is_right(flag != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_overlap_list_value(help: *const Help, index: i32) -> i32 {
    (*help).overlap_list_values()[index as usize] as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_overlap_list_ptr(help: *const Help) -> *const i16 {
    (*help).overlap_list()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_reset() {
    reset_records();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_set_inputs(
    mouse_x: i32,
    mouse_y: i32,
    font_height_value: i32,
    lock_result: i32,
) {
    set_inputs(mouse_x, mouse_y, font_height_value, lock_result);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_help_record() -> *const HelpRecord {
    record_ptr()
}
