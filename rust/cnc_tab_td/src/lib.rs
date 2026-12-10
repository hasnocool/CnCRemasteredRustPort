//! `TabClass` from `TIBERIANDAWN/TAB.CPP` / `TAB.H` -- the Tiberian Dawn
//! file-folder tab strip.
//!
//! `TAB.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **70 own live lines**; the two
//! `*Class` names it reaches are `TabClass` (the module) and `SidebarClass`
//! (its base). The base is supplied by `tabstub.h` flattened to the five
//! members the unit reaches -- `Draw_It`, `AI`, `One_Time`, `Activate` and
//! `Flag_To_Redraw` -- the way `checkboxstub.h` flattens `ToggleClass`.
//!
//! **The shipped state is the whole risk.** `TabClass::TabClass`
//! (`TAB.CPP:59-62`) only clears `IsToRedraw`; `one_time` is what sizes the
//! tab: `Eva_Width = 80 * (width == 320 ? 1 : 2)` and `Tab_Height = 0`
//! (`TAB.CPP:254-257`). With the shipped `Tab_Height` of 0 the tab hit test in
//! `AI` never passes its first row, so the harness drives the test with the
//! tab height it sets and pins the shipped 0 separately.
//!
//! `Draw_It` calls the base `SidebarClass::Draw_It(complete)` first and then
//! returns early when `Debug_Map` is set, so the redraw flag is only cleared
//! on the non-debug path (`TAB.CPP:84-94,128`). `Hilite_Tab` draws shape 1 and
//! prints `TXT_TAB_BUTTON_CONTROLS` = 179 at (80, 0) with foreground 11 and
//! `TPF_GREEN12|TPF_CENTER|TPF_USE_GRAD_PAL` = 0x4108 (`TAB.CPP:153-161`).
//! `Set_Active(0)` queues the options dialog; `Set_Active(1)` activates the
//! sidebar base (`TAB.CPP:236-247`).
//!
//! The display and dialog calls are not this unit's arithmetic. They are
//! routed onto the recorders below, identical in layout to the C++ recorder in
//! `cpp/extracted/tab_td/tabstub.cpp`, so the differential harness observes
//! every shipped argument without a screen.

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

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, Ordering};

/// `WIN32LIB/KEYBOARD.H:119,587`: `KN_NONE` = 0, `KN_LMOUSE` = `VK_LBUTTON`
/// = 0x01.
pub const KN_NONE: u32 = 0;
pub const KN_LMOUSE: u32 = 0x01;

/// `DEFINES.H:1708-1710`: the first `MouseType` enumerator.
pub const MOUSE_NORMAL: i32 = 0;

/// `CONQUER.H:195`'s `TXT_TAB_BUTTON_CONTROLS`, printed as the left tab's
/// label.
pub const TXT_TAB_BUTTON_CONTROLS: i32 = 179;

/// `WIN32LIB/WWSTD.H:203`'s `TBLACK`, the print background.
pub const TBLACK: u32 = 0;

/// `DEFINES.H:1903,1910,1914`'s print flags, and their shipped combination in
/// `Hilite_Tab` (`TAB.CPP:160`).
pub const TPF_GREEN12: u32 = 0x0008;
pub const TPF_CENTER: u32 = 0x0100;
pub const TPF_USE_GRAD_PAL: u32 = 0x4000;
pub const HILITE_TEXT_FLAGS: u32 = TPF_GREEN12 | TPF_CENTER | TPF_USE_GRAD_PAL;

/// `DEFINES.H:2056`: `WINDOW_MAIN` = 0; `WIN32LIB/SHAPE.H:66`:
/// `SHAPE_NORMAL` = 0x0000.
pub const WINDOW_MAIN: u8 = 0;
pub const SHAPE_NORMAL: u32 = 0x0000;

/// `TAB.CPP:254-255`: the tab's width on the 320-pixel and the wide display.
pub const EVA_WIDTH_NARROW: i32 = 80;
pub const EVA_WIDTH_WIDE: i32 = 160;

/// The shipped one-time tab height (`TAB.CPP:257`), drawing disabled since
/// 3/1/2019.
pub const SHIPPED_TAB_HEIGHT: i32 = 0;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/tab_td/tabstub.cpp`; the harness compares them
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
    pub TextFore: [i32; 4],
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

    pub HiresRetrieveCalls: i32,
    pub HiresRetrieveName: [c_char; 32],

    pub TheWidth: i32,
}

impl Default for DrawRecord {
    fn default() -> Self {
        let mut blank = DrawRecord {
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
            TextFore: [-1; 4],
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
            HiresRetrieveCalls: 0,
            HiresRetrieveName: [0; 32],
            TheWidth: 640,
        };
        blank.HiresRetrieveName[0] = 0;
        blank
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
    TextFore: [-1; 4],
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
    HiresRetrieveCalls: 0,
    HiresRetrieveName: [0; 32],
    TheWidth: 640,
};

/// The seen buffer's width input, defaulting to the shipped 640.
static WIDTH: AtomicI32 = AtomicI32::new(640);
/// `Debug_Map`'s input.
static DEBUG_MAP: AtomicI32 = AtomicI32::new(0);
/// `Special.IsScrollMod`'s input.
static SCROLL_MOD: AtomicI32 = AtomicI32::new(0);

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    let blank = DrawRecord {
        TheWidth: WIDTH.load(Ordering::Relaxed),
        ..Default::default()
    };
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
}

pub fn width() -> i32 {
    WIDTH.load(Ordering::Relaxed)
}

pub fn set_debug_map(on: bool) {
    DEBUG_MAP.store(on as i32, Ordering::Relaxed);
}

pub fn set_scroll_mod(on: bool) {
    SCROLL_MOD.store(on as i32, Ordering::Relaxed);
}

pub(crate) fn debug_map() -> i32 {
    DEBUG_MAP.load(Ordering::Relaxed)
}

pub(crate) fn special_is_scroll_mod() -> i32 {
    SCROLL_MOD.load(Ordering::Relaxed)
}

pub(crate) fn seen_buff_width() -> i32 {
    WIDTH.load(Ordering::Relaxed)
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
            DRAW_RECORD.TextFore[i as usize] = fore as i32;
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

/// `Hires_Retrieve("TABS.SHP")` (`TAB.CPP:260`). The retrieved pointer is a
/// shape record the recorder never dereferences; a non-null sentinel is
/// returned so the generated `TabShape` keeps its "retrieved" state.
pub(crate) fn rec_hires_retrieve() -> *const c_void {
    const NAME: &[u8] = b"TABS.SHP";
    unsafe {
        let i = DRAW_RECORD.HiresRetrieveCalls;
        if (0..4).contains(&i) {
            for (slot, byte) in (*std::ptr::addr_of_mut!(DRAW_RECORD))
                .HiresRetrieveName
                .iter_mut()
                .zip(NAME.iter())
            {
                *slot = *byte as c_char;
            }
            for slot in (*std::ptr::addr_of_mut!(DRAW_RECORD))
                .HiresRetrieveName
                .iter_mut()
                .skip(NAME.len())
            {
                *slot = 0;
            }
        }
        DRAW_RECORD.HiresRetrieveCalls += 1;
    }
    std::ptr::dangling::<c_void>()
}

pub(crate) fn rec_flag_to_redraw(complete: bool) {
    let _ = complete;
}

/// A tab strip: the shipped constructor's flag state and the six shipped
/// entries.
pub struct Tab {
    raw: generated::TabClass,
}

impl Tab {
    /// `TabClass::TabClass` (`TAB.CPP:59-62`): the redraw flag cleared, and
    /// nothing else touched.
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

    /// `Draw_Credits_Tab()`: shape 0 at (320, 0) in the main window.
    pub fn draw_credits_tab() {
        unsafe { generated::TabClass::Draw_Credits_Tab() }
    }

    /// `Hilite_Tab(tab)`: shape 1 at (0, 0) and the controls label at (80, 0).
    pub fn hilite_tab(tab: i32) {
        unsafe { generated::TabClass::Hilite_Tab(tab) }
    }

    /// `AI(input, x, y)`: the tab hit test and the input rewrite.
    pub fn ai(&mut self, input: u32, x: i32, y: i32) -> u32 {
        let mut key = input;
        unsafe { generated::TabClass::AI(&mut self.raw, &mut key, x, y) };
        key
    }

    /// `One_Time()`: `Eva_Width` from the display width, `Tab_Height` disabled,
    /// then the base init and the shape retrieval.
    pub fn one_time(&mut self) {
        unsafe { generated::TabClass::One_Time(&mut self.raw) }
    }

    /// `Redraw_Tab()`: flag the next draw.
    pub fn redraw_tab(&mut self) {
        unsafe { generated::TabClass::Redraw_Tab(&mut self.raw) }
    }

    pub fn is_to_redraw(&self) -> bool {
        self.raw.IsToRedraw != 0
    }

    pub fn eva_width(&self) -> i32 {
        self.raw.Eva_Width
    }

    pub fn tab_height(&self) -> i32 {
        self.raw.Tab_Height
    }

    /// The tab height is an input to the hit test: the shipped `One_Time`
    /// disables tab drawing by setting it to 0, so the harness restores the
    /// pre-disable height to exercise the shipped `AI` body.
    pub fn set_tab_height(&mut self, height: i32) {
        self.raw.Tab_Height = height;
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
pub extern "C" fn cnc_tab_td_create() -> *mut Tab {
    Box::into_raw(Box::new(Tab::new()))
}

/// # Safety
/// `tab` must come from `cnc_tab_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_destroy(tab: *mut Tab) {
    if !tab.is_null() {
        drop(Box::from_raw(tab));
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_draw_it(tab: *mut Tab, complete: i32) {
    if !tab.is_null() {
        (*tab).draw_it(complete != 0);
    }
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_draw_credits_tab() {
    Tab::draw_credits_tab();
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_hilite_tab(tab: i32) {
    Tab::hilite_tab(tab);
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_ai(tab: *mut Tab, input: u32, x: i32, y: i32) -> u32 {
    if tab.is_null() {
        return input;
    }
    (*tab).ai(input, x, y)
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_one_time(tab: *mut Tab) {
    if !tab.is_null() {
        (*tab).one_time();
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_redraw_tab(tab: *mut Tab) {
    if !tab.is_null() {
        (*tab).redraw_tab();
    }
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_get_tab_height(tab: *mut Tab) -> i32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).tab_height()
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_get_eva_width(tab: *mut Tab) -> i32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).eva_width()
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_get_to_redraw(tab: *mut Tab) -> i32 {
    if tab.is_null() {
        return 0;
    }
    (*tab).is_to_redraw() as i32
}

/// # Safety
/// `tab` must be a live pointer from `cnc_tab_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tab_td_set_tab_height(tab: *mut Tab, height: i32) {
    if !tab.is_null() {
        (*tab).set_tab_height(height);
    }
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_set_width(width: i32) {
    set_width(width);
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_set_debug_map(on: i32) {
    set_debug_map(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_set_scroll_mod(on: i32) {
    set_scroll_mod(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_draw_reset() {
    reset_draw_record();
}

#[no_mangle]
pub extern "C" fn cnc_tab_td_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}
