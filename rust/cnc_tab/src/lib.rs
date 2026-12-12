//! `TabClass` from `REDALERT/TAB.CPP` / `TAB.H` -- the Red Alert file-folder
//! tab strip.
//!
//! `TAB.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **90 own live lines**; the `*Class`
//! names it reaches are `TabClass` (the module), `SidebarClass` (its base) and
//! `RawFileClass` (the unused `tabs.shp` local). The base is supplied by
//! `tabstub.h` flattened to the five members the unit reaches -- `Draw_It`,
//! `AI`, `One_Time`, `Activate` and `Flag_To_Redraw` -- the way
//! `checkboxstub.h` flattens `ToggleClass`.
//!
//! **The shipped state is the whole risk.** `TabClass::TabClass`
//! (`TAB.CPP:60-65`) clears `IsToRedraw` and zeroes the two flash counters;
//! nothing else is initialised. `AI`'s outer gate is
//! `y >= 0 && y < TAB_HEIGHT * RESFACTOR && x < width-1 && x > 0`
//! (`TAB.CPP:216`), and with the shipped `WIN32` `RESFACTOR` of 2
//! (`DEFINES.H:221-222`) the strip is 16 pixels tall. The left tab is
//! `x < EVA_WIDTH * RESFACTOR` = 160 (`TAB.CPP:233`); the shipped `WIN32`
//! build excludes the right tab with `#ifndef WIN32` (`TAB.CPP:234-236`), so
//! only `Set_Active(0)` is reachable from `AI`. `KN_LMOUSE` is
//! `VK_LBUTTON | WWKEY_VK_BIT` = 0x1001 (`WIN32LIB/KEYBOARD.H:119,518,587`),
//! not the Tiberian Dawn 0x01.
//!
//! `Draw_It` calls the base `SidebarClass::Draw_It(complete)` first and then
//! returns early when `Debug_Map` is set, so the redraw flag is only cleared
//! on the non-debug path (`TAB.CPP:88-141`); the entire tab-bar painting block
//! is disabled with `#if (0)` (`TAB.CPP:97-139`). `Hilite_Tab` draws shape 1
//! at `tab ? (320-80)*2 : 0`, writes `MetalScheme.Color` 128+6, prints
//! `TXT_TAB_BUTTON_CONTROLS` = 142 at (80, 0) with that remap and
//! `TPF_METAL12|TPF_CENTER|TPF_USE_GRAD_PAL` = 0x4108, then restores the
//! color to 128 (`TAB.CPP:166-191`). `Draw_Credits_Tab` draws shape
//! `Map.MoneyFlashTimer > 1 ? 8 : 6` at `(320-80)*2` and, when the mission
//! timer is active, shape `light ? 4 : 2` at 320, where
//! `light = (int)Scen.MissionTimer < TICKS_PER_MINUTE * Rule.TimerWarning ||
//! Map.FlasherTimer > 0` (`TAB.CPP:144-163`). `Set_Active(0)` queues the
//! options dialog and `Set_Active(1)` activates the sidebar base
//! (`TAB.CPP:273-287`). `Flash_Money` sets the flag and the seven-tick
//! countdown (`TAB.CPP:313-318`).
//!
//! The display, dialog and clock calls are not this unit's arithmetic. They
//! are routed onto the recorders below, identical in layout to the C++
//! recorder in `cpp/extracted/tab/tabstub.cpp`, so the differential harness
//! observes every shipped argument without a screen.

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
    include!("generated.rs");
}

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering}; // cnc_long pin: timers u32

/// `WIN32LIB/KEYBOARD.H:119,518,587`: `KN_NONE` = 0 and `KN_LMOUSE` =
/// `KA_LMOUSE` = `VK_LBUTTON | WWKEY_VK_BIT` = 0x1001.
pub const KN_NONE: u32 = 0;
pub const KN_LMOUSE: u32 = 0x1001;

/// `DEFINES.H:2590-2592`: the first `MouseType` enumerator.
pub const MOUSE_NORMAL: i32 = 0;

/// `CONQUER.H:157-158`'s tab labels.
pub const TXT_TAB_SIDEBAR: i32 = 141;
pub const TXT_TAB_BUTTON_CONTROLS: i32 = 142;

/// `WIN32LIB/wwstd.h:321-322`'s `TBLACK`, the print background.
pub const TBLACK: u32 = 0;

/// `DEFINES.H:2862,2871,2875`'s print flags, and their shipped combination in
/// `Hilite_Tab` (`TAB.CPP:184`).
pub const TPF_METAL12: u32 = 0x0008;
pub const TPF_CENTER: u32 = 0x0100;
pub const TPF_USE_GRAD_PAL: u32 = 0x4000;
pub const HILITE_TEXT_FLAGS: u32 = TPF_METAL12 | TPF_CENTER | TPF_USE_GRAD_PAL;

/// `DEFINES.H:3015-3016`: `WINDOW_MAIN` = 0; `WIN32LIB/SHAPE.H:65`:
/// `SHAPE_NORMAL` = 0x0000.
pub const WINDOW_MAIN: u8 = 0;
pub const SHAPE_NORMAL: u32 = 0x0000;

/// `DEFINES.H:221-222` under the shipped `WIN32` define, and
/// `DEFINES.H:3123-3124`'s tick rate.
pub const RESFACTOR: i32 = 2;
pub const TICKS_PER_MINUTE: i32 = 15 * 60;

/// `TAB.CPP:86-87`: the shipped tab strip geometry.
pub const EVA_WIDTH: i32 = 80;
pub const TAB_HEIGHT: i32 = 8;

/// `TAB.CPP:150`: the credits-tab x on the shipped 640-pixel display.
pub const CREDITS_SHAPE_X: i32 = (320 - EVA_WIDTH) * RESFACTOR;

/// `RULES.CPP:204`: the shipped `TimerWarning` default (whole ticks).
pub const SHIPPED_TIMER_WARNING: i32 = 2;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/tab/tabstub.cpp`; the harness compares them
/// field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub BaseDrawItCalls: i32,
    pub BaseDrawItComplete: [i32; 4],

    pub ShapeCalls: i32,
    pub ShapeNum: [i32; 4],
    pub ShapeX: [i32; 4],
    pub ShapeY: [i32; 4],
    pub ShapeWindow: [i32; 4],
    pub ShapeFlags: [i32; 4],

    pub TextCalls: i32,
    pub TextNum: [i32; 4],
    pub TextX: [i32; 4],
    pub TextY: [i32; 4],
    pub TextForeColor: [i32; 4],
    pub TextBack: [i32; 4],
    pub TextFlag: [i32; 4],

    pub BaseAICalls: i32,
    pub BaseAIInput: [i32; 4],
    pub BaseAIX: [i32; 4],
    pub BaseAIY: [i32; 4],

    pub CreditsAICalls: i32,
    pub OneTimeCalls: i32,

    pub QueueOptionsCalls: i32,

    pub ActivateCalls: i32,
    pub ActivateControl: [i32; 4],

    pub MouseShapeCalls: i32,
    pub MouseShapeType: [i32; 4],
    pub MouseShapeSmall: [i32; 4],

    pub RetrieveCalls: i32,
    pub RetrieveName: [c_char; 32],

    pub RawFileCalls: i32,
    pub RawFileName: [c_char; 32],

    pub FlagToRedrawCalls: i32,
    pub FlagToRedrawComplete: [i32; 4],

    pub TheWidth: i32,
    pub MissionTimerActive: i32,
    pub MissionTimerValue: i32,
}

impl Default for DrawRecord {
    fn default() -> Self {
        DrawRecord {
            BaseDrawItCalls: 0,
            BaseDrawItComplete: [-1; 4],
            ShapeCalls: 0,
            ShapeNum: [-1; 4],
            ShapeX: [-1; 4],
            ShapeY: [-1; 4],
            ShapeWindow: [-1; 4],
            ShapeFlags: [-1; 4],
            TextCalls: 0,
            TextNum: [-1; 4],
            TextX: [-1; 4],
            TextY: [-1; 4],
            TextForeColor: [-1; 4],
            TextBack: [-1; 4],
            TextFlag: [-1; 4],
            BaseAICalls: 0,
            BaseAIInput: [-1; 4],
            BaseAIX: [-1; 4],
            BaseAIY: [-1; 4],
            CreditsAICalls: 0,
            OneTimeCalls: 0,
            QueueOptionsCalls: 0,
            ActivateCalls: 0,
            ActivateControl: [-1; 4],
            MouseShapeCalls: 0,
            MouseShapeType: [-1; 4],
            MouseShapeSmall: [-1; 4],
            RetrieveCalls: 0,
            RetrieveName: [0; 32],
            RawFileCalls: 0,
            RawFileName: [0; 32],
            FlagToRedrawCalls: 0,
            FlagToRedrawComplete: [-1; 4],
            TheWidth: 640,
            MissionTimerActive: 0,
            MissionTimerValue: 0,
        }
    }
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    BaseDrawItCalls: 0,
    BaseDrawItComplete: [-1; 4],
    ShapeCalls: 0,
    ShapeNum: [-1; 4],
    ShapeX: [-1; 4],
    ShapeY: [-1; 4],
    ShapeWindow: [-1; 4],
    ShapeFlags: [-1; 4],
    TextCalls: 0,
    TextNum: [-1; 4],
    TextX: [-1; 4],
    TextY: [-1; 4],
    TextForeColor: [-1; 4],
    TextBack: [-1; 4],
    TextFlag: [-1; 4],
    BaseAICalls: 0,
    BaseAIInput: [-1; 4],
    BaseAIX: [-1; 4],
    BaseAIY: [-1; 4],
    CreditsAICalls: 0,
    OneTimeCalls: 0,
    QueueOptionsCalls: 0,
    ActivateCalls: 0,
    ActivateControl: [-1; 4],
    MouseShapeCalls: 0,
    MouseShapeType: [-1; 4],
    MouseShapeSmall: [-1; 4],
    RetrieveCalls: 0,
    RetrieveName: [0; 32],
    RawFileCalls: 0,
    RawFileName: [0; 32],
    FlagToRedrawCalls: 0,
    FlagToRedrawComplete: [-1; 4],
    TheWidth: 640,
    MissionTimerActive: 0,
    MissionTimerValue: 0,
};

/// The closure inputs. The differential harness drives the C++ globals and
/// these statics with the same values.
static WIDTH: AtomicI32 = AtomicI32::new(640);
static DEBUG_MAP: AtomicI32 = AtomicI32::new(0);
static MISSION_TIMER_ACTIVE: AtomicI32 = AtomicI32::new(0);
static MISSION_TIMER_VALUE: AtomicI32 = AtomicI32::new(0);
static MAP_MONEY_FLASH_TIMER: AtomicU32 = AtomicU32::new(0);
static MAP_FLASHER_TIMER: AtomicU32 = AtomicU32::new(0);
static TIMER_WARNING: AtomicI32 = AtomicI32::new(SHIPPED_TIMER_WARNING);
static METAL_SCHEME_COLOR: AtomicU32 = AtomicU32::new(0);

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero. The inputs keep
/// their current values; the two in-record inputs are copied in.
pub fn reset_draw_record() {
    let blank = DrawRecord {
        TheWidth: WIDTH.load(Ordering::Relaxed),
        MissionTimerActive: MISSION_TIMER_ACTIVE.load(Ordering::Relaxed),
        MissionTimerValue: MISSION_TIMER_VALUE.load(Ordering::Relaxed),
        ..Default::default()
    };
    METAL_SCHEME_COLOR.store(0, Ordering::Relaxed);
    unsafe {
        DRAW_RECORD = blank;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

pub fn set_width(width: i32) {
    WIDTH.store(width, Ordering::Relaxed);
    unsafe {
        DRAW_RECORD.TheWidth = width;
    }
}

pub fn width() -> i32 {
    WIDTH.load(Ordering::Relaxed)
}

pub fn set_debug_map(on: bool) {
    DEBUG_MAP.store(on as i32, Ordering::Relaxed);
}

pub fn set_mission_timer(value: i32, active: bool) {
    MISSION_TIMER_VALUE.store(value, Ordering::Relaxed);
    MISSION_TIMER_ACTIVE.store(active as i32, Ordering::Relaxed);
    unsafe {
        DRAW_RECORD.MissionTimerValue = value;
        DRAW_RECORD.MissionTimerActive = active as i32;
    }
}

pub fn set_map_money_flash_timer(value: u32) {
    MAP_MONEY_FLASH_TIMER.store(value, Ordering::Relaxed);
}

pub fn set_map_flasher_timer(value: u32) {
    MAP_FLASHER_TIMER.store(value, Ordering::Relaxed);
}

pub fn set_timer_warning(value: i32) {
    TIMER_WARNING.store(value, Ordering::Relaxed);
}

pub(crate) fn debug_map() -> i32 {
    DEBUG_MAP.load(Ordering::Relaxed)
}

pub(crate) fn seen_buff_width() -> i32 {
    WIDTH.load(Ordering::Relaxed)
}

pub(crate) fn mission_timer_active() -> bool {
    MISSION_TIMER_ACTIVE.load(Ordering::Relaxed) != 0
}

pub(crate) fn mission_timer_value() -> u32 {
    MISSION_TIMER_VALUE.load(Ordering::Relaxed) as u32
}

pub(crate) fn map_money_flash_timer() -> u32 {
    MAP_MONEY_FLASH_TIMER.load(Ordering::Relaxed)
}

pub(crate) fn map_flasher_timer() -> u32 {
    MAP_FLASHER_TIMER.load(Ordering::Relaxed)
}

pub(crate) fn timer_warning() -> i32 {
    TIMER_WARNING.load(Ordering::Relaxed)
}

/// The `MetalScheme.Color` writes around the print (`TAB.CPP:183,185`).
pub(crate) fn set_metal_scheme_color(color: u8) {
    METAL_SCHEME_COLOR.store(color as u32, Ordering::Relaxed);
}

/// The current `MetalScheme.Color`, observed at the print site.
pub fn metal_scheme_color() -> u8 {
    METAL_SCHEME_COLOR.load(Ordering::Relaxed) as u8
}

pub(crate) fn rec_base_draw_it(complete: bool) {
    unsafe {
        let i = DRAW_RECORD.BaseDrawItCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.BaseDrawItComplete[i as usize] = complete as i32;
        }
        DRAW_RECORD.BaseDrawItCalls += 1;
    }
}

pub(crate) fn rec_draw_shape(shapenum: i32, x: i32, y: i32, window: u8, flags: u32) {
    unsafe {
        let i = DRAW_RECORD.ShapeCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.ShapeNum[i as usize] = shapenum;
            DRAW_RECORD.ShapeX[i as usize] = x;
            DRAW_RECORD.ShapeY[i as usize] = y;
            DRAW_RECORD.ShapeWindow[i as usize] = window as i32;
            DRAW_RECORD.ShapeFlags[i as usize] = flags as i32;
        }
        DRAW_RECORD.ShapeCalls += 1;
    }
}

pub(crate) fn rec_fancy_text_print(text: i32, x: u32, y: u32, fore: u32, back: u32, flag: u16) {
    unsafe {
        let i = DRAW_RECORD.TextCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.TextNum[i as usize] = text;
            DRAW_RECORD.TextX[i as usize] = x as i32;
            DRAW_RECORD.TextY[i as usize] = y as i32;
            DRAW_RECORD.TextForeColor[i as usize] = fore as i32;
            DRAW_RECORD.TextBack[i as usize] = back as i32;
            DRAW_RECORD.TextFlag[i as usize] = flag as i32;
        }
        DRAW_RECORD.TextCalls += 1;
    }
}

pub(crate) fn rec_base_ai(input: u32, x: i32, y: i32) {
    unsafe {
        let i = DRAW_RECORD.BaseAICalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.BaseAIInput[i as usize] = input as i32;
            DRAW_RECORD.BaseAIX[i as usize] = x;
            DRAW_RECORD.BaseAIY[i as usize] = y;
        }
        DRAW_RECORD.BaseAICalls += 1;
    }
}

pub(crate) fn rec_credits_ai() {
    unsafe {
        DRAW_RECORD.CreditsAICalls += 1;
    }
}

pub(crate) fn rec_one_time() {
    unsafe {
        DRAW_RECORD.OneTimeCalls += 1;
    }
}

pub(crate) fn rec_queue_options() -> bool {
    unsafe {
        DRAW_RECORD.QueueOptionsCalls += 1;
    }
    true
}

pub(crate) fn rec_activate(control: i32) {
    unsafe {
        let i = DRAW_RECORD.ActivateCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.ActivateControl[i as usize] = control;
        }
        DRAW_RECORD.ActivateCalls += 1;
    }
}

pub(crate) fn rec_override_mouse_shape(mouse: i32, wwsmall: bool) {
    unsafe {
        let i = DRAW_RECORD.MouseShapeCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.MouseShapeType[i as usize] = mouse;
            DRAW_RECORD.MouseShapeSmall[i as usize] = wwsmall as i32;
        }
        DRAW_RECORD.MouseShapeCalls += 1;
    }
}

fn copy_name(name: &[u8], slot: &mut [c_char; 32]) {
    for (to, from) in slot.iter_mut().zip(name.iter()) {
        *to = *from as c_char;
    }
    for to in slot.iter_mut().skip(name.len()) {
        *to = 0;
    }
}

/// The unused `RawFileClass file("tabs.shp")` local (`TAB.CPP:308`), recorded
/// rather than opened.
pub(crate) fn rec_raw_file() {
    const NAME: &[u8] = b"tabs.shp";
    unsafe {
        let i = DRAW_RECORD.RawFileCalls;
        if (0..4).contains(&i) {
            copy_name(NAME, &mut *std::ptr::addr_of_mut!(DRAW_RECORD.RawFileName));
        }
        DRAW_RECORD.RawFileCalls += 1;
    }
}

/// `MFCD::Retrieve("TABS.SHP")` (`TAB.CPP:309`). The retrieved pointer is a
/// shape record the recorder never dereferences; a non-null sentinel is
/// returned so the generated `TabShape` keeps its "retrieved" state.
pub(crate) fn rec_mfcd_retrieve() -> *const c_void {
    const NAME: &[u8] = b"TABS.SHP";
    unsafe {
        let i = DRAW_RECORD.RetrieveCalls;
        if (0..4).contains(&i) {
            copy_name(NAME, &mut *std::ptr::addr_of_mut!(DRAW_RECORD.RetrieveName));
        }
        DRAW_RECORD.RetrieveCalls += 1;
    }
    std::ptr::dangling::<c_void>()
}

pub(crate) fn rec_flag_to_redraw(complete: bool) {
    unsafe {
        let i = DRAW_RECORD.FlagToRedrawCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.FlagToRedrawComplete[i as usize] = complete as i32;
        }
        DRAW_RECORD.FlagToRedrawCalls += 1;
    }
}

/// A tab strip: the shipped constructor's state and the seven shipped
/// entries.
pub struct Tab {
    raw: generated::TabClass,
}

impl Tab {
    /// `TabClass::TabClass` (`TAB.CPP:60-65`): the redraw flag cleared and
    /// the two flash counters zeroed.
    pub fn new() -> Self {
        Self {
            raw: generated::TabClass::default(),
        }
    }

    /// `Draw_It(complete)`: the base draw first, then the `Debug_Map` early
    /// return, then the redraw flag cleared.
    pub fn draw_it(&mut self, complete: bool) {
        unsafe { generated::TabClass::Draw_It(&mut self.raw, complete) }
    }

    /// `Draw_Credits_Tab()`: the credits shape and the mission-timer warning.
    pub fn draw_credits_tab() {
        unsafe { generated::TabClass::Draw_Credits_Tab() }
    }

    /// `Hilite_Tab(tab)`: shape 1 and the controls label.
    pub fn hilite_tab(tab: i32) {
        unsafe { generated::TabClass::Hilite_Tab(tab) }
    }

    /// `AI(input, x, y)`: the tab hit test and the input rewrite.
    pub fn ai(&mut self, input: u32, x: i32, y: i32) -> u32 {
        let mut key = input;
        unsafe { generated::TabClass::AI(&mut self.raw, &mut key, x, y) };
        key
    }

    /// `One_Time()`: the base init, the unused `tabs.shp` local and the
    /// `TABS.SHP` retrieval.
    pub fn one_time(&mut self) {
        unsafe { generated::TabClass::One_Time(&mut self.raw) }
    }

    /// `Redraw_Tab()`: flag the next draw.
    pub fn redraw_tab(&mut self) {
        unsafe { generated::TabClass::Redraw_Tab(&mut self.raw) }
    }

    /// `Flash_Money()`: flag the redraw and start the seven-tick countdown.
    pub fn flash_money(&mut self) {
        unsafe { generated::TabClass::Flash_Money(&mut self.raw) }
    }

    /// `Set_Active(select)`: 0 queues the options dialog, 1 activates the
    /// sidebar base. Private in the shipped class; the harness drives both
    /// arms because the shipped `WIN32` `AI` only reaches 0.
    pub fn set_active(&mut self, select: i32) {
        unsafe { generated::TabClass::Set_Active(&mut self.raw, select) }
    }

    pub fn is_to_redraw(&self) -> bool {
        self.raw.IsToRedraw != 0
    }

    pub fn money_flash_timer(&self) -> u32 {
        self.raw.MoneyFlashTimer
    }

    pub fn flasher_timer(&self) -> u32 {
        self.raw.FlasherTimer
    }

    /// The AI's `MoneyFlashTimer == 1` branch is an input to the
    /// differential because the shipped game reaches 1 through the tick.
    pub fn set_money_flash_timer(&mut self, value: u32) {
        self.raw.MoneyFlashTimer = value;
    }

    pub fn set_flasher_timer(&mut self, value: u32) {
        self.raw.FlasherTimer = value;
    }
}

impl Default for Tab {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_tab_create() -> *mut Tab {
    Box::into_raw(Box::new(Tab::new()))
}

/// # Safety
/// `tab` must come from `cnc_tab_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_destroy(tab: *mut Tab) {
    if !tab.is_null() {
        drop(Box::from_raw(tab));
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_draw_it(tab: *mut Tab, complete: i32) {
    if !tab.is_null() {
        (*tab).draw_it(complete != 0);
    }
}

#[no_mangle]
pub extern "C" fn cnc_tab_draw_credits_tab() {
    Tab::draw_credits_tab();
}

#[no_mangle]
pub extern "C" fn cnc_tab_hilite_tab(tab: i32) {
    Tab::hilite_tab(tab);
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_ai(tab: *mut Tab, input: u32, x: i32, y: i32) -> u32 {
    if tab.is_null() {
        return input;
    }
    (*tab).ai(input, x, y)
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_one_time(tab: *mut Tab) {
    if !tab.is_null() {
        (*tab).one_time();
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_redraw_tab(tab: *mut Tab) {
    if !tab.is_null() {
        (*tab).redraw_tab();
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_flash_money(tab: *mut Tab) {
    if !tab.is_null() {
        (*tab).flash_money();
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_set_active(tab: *mut Tab, select: i32) {
    if !tab.is_null() {
        (*tab).set_active(select);
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_get_to_redraw(tab: *mut Tab) -> i32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).is_to_redraw() as i32
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_get_money_flash_timer(tab: *mut Tab) -> u32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).money_flash_timer()
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_get_flasher_timer(tab: *mut Tab) -> u32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).flasher_timer()
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_set_money_flash_timer(tab: *mut Tab, value: u32) {
    if !tab.is_null() {
        (*tab).set_money_flash_timer(value);
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_set_flasher_timer(tab: *mut Tab, value: u32) {
    if !tab.is_null() {
        (*tab).set_flasher_timer(value);
    }
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_width(width: i32) {
    set_width(width);
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_debug_map(on: i32) {
    set_debug_map(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_mission_timer(value: i32, active: i32) {
    set_mission_timer(value, active != 0);
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_timer_warning(value: i32) {
    set_timer_warning(value);
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_map_money_flash_timer(value: u32) {
    set_map_money_flash_timer(value);
}

#[no_mangle]
pub extern "C" fn cnc_tab_set_map_flasher_timer(value: u32) {
    set_map_flasher_timer(value);
}

#[no_mangle]
pub extern "C" fn cnc_tab_metal_scheme_color() -> u8 {
    metal_scheme_color()
}

#[no_mangle]
pub extern "C" fn cnc_tab_draw_reset() {
    reset_draw_record();
}

#[no_mangle]
pub extern "C" fn cnc_tab_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}
