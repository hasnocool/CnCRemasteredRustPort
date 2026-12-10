//! `Special_Dialog` — `TIBERIANDAWN/SPECIAL.CPP`, translated.
//!
//! The dialog is the game's special-options panel: a 236x162 box at (42, 19)
//! built from `OPTION_WIDTH` 236 / `OPTION_HEIGHT` 162, an OK button (id 200,
//! `TXT_OK` 37), a Cancel button (id 201, `TXT_CANCEL` 27), and ten check
//! boxes (ids 100..109) at `OPTION_X+7`, `OPTION_Y+20+(index*10)`. The option
//! table's ten text ids are 676, 601, 602, 603, 604, 606, 678, 609, 610 and
//! 654 (`SPECIAL.CPP:50-64`); each checkbox is seeded from the matching
//! `SpecialClass` bit, then the loop redraws, dispatches the input key, and
//! toggles a setting or posts the edited flags through
//! `EventClass(oldspecial)`.
//!
//! **Everything the live lines touch is the gadget list.** `GadgetClass`,
//! `ControlClass`, `ToggleClass`, `TextButtonClass`, `CheckBoxClass` and
//! `EventClass` are supplied by `cpp/extracted/special_td/specialstub.h` as a
//! de-virtualised closure: the shipped constructors, `Add`
//! (`LINK.CPP:280-306`), `Draw_All`, the `Draw_Me` gate, `Turn_On`/`Turn_Off`
//! and the checkbox paint (`CHECKBOX.CPP:58-67`). cpp2rust emits no base
//! markers for that shape, so `tools/patch_special_td_output.py` performs the
//! same flatten at the Rust level and restores the base initialisers. The
//! dialog's input loop is replaced by a scripted key source.
//!
//! The window layer, the display surface (including the restore flag), the map
//! restore, the hidden page, the event queue, the font measurements and the
//! text lookup are recorders below; the differential harness compares the
//! record field by field with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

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

pub use generated::*;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim from
// `cpp/extracted/special_td/specialstub.cpp` and
// `cpp/harness/special_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialAdd {
    pub this_kind: i32,
    pub this_id: i32,
    pub this_x: i32,
    pub this_y: i32,
    pub this_w: i32,
    pub this_h: i32,
    pub list_kind: i32,
    pub list_id: i32,
    pub list_x: i32,
    pub list_y: i32,
    pub list_w: i32,
    pub list_h: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialVisit {
    pub kind: i32,
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub redrew: i32,
    pub repaint: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialRecord {
    pub AddCalls: i32,
    pub Add: [SpecialAdd; 64],

    pub CheckBoxCalls: i32,
    pub CbxID: [i32; 32],
    pub CbxX: [i32; 32],
    pub CbxY: [i32; 32],
    pub CbxW: [i32; 32],
    pub CbxH: [i32; 32],

    pub ToggleCalls: i32,
    pub ToggleID: [i32; 64],
    pub ToggleOn: [i32; 64],

    pub InputCalls: i32,
    pub InputKeys: [i32; 32],

    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub MainLoops: i32,

    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub DialogBoxCalls: i32,
    pub DialogX: i32,
    pub DialogY: i32,
    pub DialogW: i32,
    pub DialogH: i32,

    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,

    pub PrintCalls: i32,
    pub PrintID: [i32; 64],
    pub PrintX: [i32; 64],
    pub PrintY: [i32; 64],
    pub PrintFore: [i32; 64],
    pub PrintBack: [i32; 64],
    pub PrintFlag: [i32; 64],

    pub MouseShapeCalls: i32,
    pub MouseShape: i32,

    pub MouseRevertCalls: i32,

    pub HiddenClearCalls: i32,

    pub MapFlagCalls: i32,
    pub MapFlagComplete: i32,

    pub MapRenderCalls: i32,

    pub EventCalls: i32,
    pub EventSpecial: [i32; 13],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub Visit: [SpecialVisit; 128],

    pub BoxCalls: i32,
    pub BoxX: [i32; 32],
    pub BoxY: [i32; 32],
    pub BoxW: [i32; 32],
    pub BoxH: [i32; 32],
    pub BoxStyle: [i32; 32],
    pub BoxFilled: [i32; 32],

    pub FillCalls: i32,
    pub FillX1: [i32; 64],
    pub FillY1: [i32; 64],
    pub FillX2: [i32; 64],
    pub FillY2: [i32; 64],
    pub FillColor: [i32; 64],

    pub LineCalls: i32,
    pub LineX1: [i32; 64],
    pub LineY1: [i32; 64],
    pub LineX2: [i32; 64],
    pub LineY2: [i32; 64],
    pub LineColor: [i32; 64],
}

// ---------------------------------------------------------------------------
// The closure's process-global state (the C++ side keeps the same objects in
// `specialstub.cpp`). Each is allocated on first use so the static initialiser
// stays a plain null pointer.
// ---------------------------------------------------------------------------

const ZERO_RECORD: SpecialRecord = unsafe { std::mem::zeroed() };
const ZERO_SPECIAL: SpecialClass = unsafe { std::mem::zeroed() };
const ZERO_CHECKBOX: CheckBoxClass = unsafe { std::mem::zeroed() };

static mut RECORD: SpecialRecord = ZERO_RECORD;
static mut SPECIAL: SpecialClass = ZERO_SPECIAL;
static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
static mut GAME_TO_PLAY: GameEnum = 0;
static mut MAP: DisplayClass = DisplayClass {};
static mut HIDDEN_PAGE: GraphicBufferClass = GraphicBufferClass {};
static mut OUT_LIST: OutListClass = OutListClass {};
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_Y_SPACING: i32 = 2;
static mut CHECKBOX_STORAGE: [CheckBoxClass; 10] = [ZERO_CHECKBOX; 10];

static mut INPUT_QUEUE: [i32; 32] = [0; 32];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;
static mut MAIN_LOOP_RESULT: i32 = 0;

pub fn record() -> *mut SpecialRecord {
    &raw mut RECORD
}

pub fn special() -> *mut SpecialClass {
    &raw mut SPECIAL
}

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

pub fn all_surfaces() -> *mut SurfaceMonitorClass {
    &raw mut ALL_SURFACES
}

pub fn game_to_play() -> *mut GameEnum {
    &raw mut GAME_TO_PLAY
}

pub fn map() -> *mut DisplayClass {
    &raw mut MAP
}

pub fn hidden_page() -> *mut GraphicBufferClass {
    &raw mut HIDDEN_PAGE
}

pub fn out_list() -> *mut OutListClass {
    &raw mut OUT_LIST
}

pub fn font_height() -> *mut i32 {
    &raw mut FONT_HEIGHT
}

pub fn font_y_spacing() -> *mut i32 {
    &raw mut FONT_Y_SPACING
}

/// The dialog's ten check boxes are the option table's ten entries; the
/// shipped `new CheckBoxClass` is a process-lifetime allocation, so the
/// translated dialog reuses the same storage by table index.
pub fn checkbox_storage(index: i32) -> *mut CheckBoxClass {
    unsafe { &raw mut CHECKBOX_STORAGE[index as usize] }
}

// ---------------------------------------------------------------------------
// The closure's recorders.
// ---------------------------------------------------------------------------

pub unsafe fn rec_add(
    this_kind: i32,
    this_id: i32,
    this_x: i32,
    this_y: i32,
    this_w: i32,
    this_h: i32,
    list_kind: i32,
    list_id: i32,
    list_x: i32,
    list_y: i32,
    list_w: i32,
    list_h: i32,
) {
    let record = &mut *record();
    let i = record.AddCalls;
    if i >= 0 && (i as usize) < record.Add.len() {
        record.Add[i as usize] = SpecialAdd {
            this_kind,
            this_id,
            this_x,
            this_y,
            this_w,
            this_h,
            list_kind,
            list_id,
            list_x,
            list_y,
            list_w,
            list_h,
        };
    }
    record.AddCalls += 1;
}

pub unsafe fn rec_check_box(id: i32, x: i32, y: i32, w: i32, h: i32) {
    let record = &mut *record();
    let i = record.CheckBoxCalls;
    if i >= 0 && (i as usize) < record.CbxID.len() {
        let i = i as usize;
        record.CbxID[i] = id;
        record.CbxX[i] = x;
        record.CbxY[i] = y;
        record.CbxW[i] = w;
        record.CbxH[i] = h;
    }
    record.CheckBoxCalls += 1;
}

pub unsafe fn rec_toggle(id: i32, on: i32) {
    let record = &mut *record();
    let i = record.ToggleCalls;
    if i >= 0 && (i as usize) < record.ToggleID.len() {
        let i = i as usize;
        record.ToggleID[i] = id;
        record.ToggleOn[i] = on;
    }
    record.ToggleCalls += 1;
}

pub unsafe fn rec_input(key: i32) {
    let record = &mut *record();
    let i = record.InputCalls;
    if i >= 0 && (i as usize) < record.InputKeys.len() {
        record.InputKeys[i as usize] = key;
    }
    record.InputCalls += 1;
}

pub unsafe fn rec_draw_all(forced: i32) {
    let record = &mut *record();
    let i = record.DrawAllCalls;
    if i >= 0 && (i as usize) < record.DrawAllForced.len() {
        let i = i as usize;
        record.DrawAllForced[i] = if forced != 0 { 1 } else { 0 };
        record.DrawAllVisits[i] = 0;
    }
    record.DrawAllCalls += 1;
}

pub unsafe fn rec_draw_visit(
    kind: i32,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    redrew: i32,
    repaint: i32,
) {
    let record = &mut *record();
    let i = record.VisitCalls;
    if i >= 0 && (i as usize) < record.Visit.len() {
        record.Visit[i as usize] = SpecialVisit {
            kind,
            id,
            x,
            y,
            w,
            h,
            redrew,
            repaint,
        };
    }
    let drawn = record.DrawAllCalls;
    if drawn > 0 && drawn <= record.DrawAllVisits.len() as i32 {
        record.DrawAllVisits[(drawn - 1) as usize] += 1;
    }
    record.VisitCalls += 1;
}

pub unsafe fn rec_logic_page() {
    (*record()).LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    (*record()).CallBacks += 1;
}

pub unsafe fn rec_main_loop() -> bool {
    (*record()).MainLoops += 1;
    MAIN_LOOP_RESULT != 0
}

pub unsafe fn rec_hide_mouse() {
    (*record()).HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    (*record()).ShowMouse += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    let record = &mut *record();
    if record.DialogBoxCalls == 0 {
        record.DialogX = x;
        record.DialogY = y;
        record.DialogW = w;
        record.DialogH = h;
    }
    record.DialogBoxCalls += 1;
}

pub unsafe fn rec_caption(id: i32, x: i32, y: i32, w: i32) {
    let record = &mut *record();
    if record.CaptionCalls == 0 {
        record.CaptionID = id;
        record.CaptionX = x;
        record.CaptionY = y;
        record.CaptionW = w;
    }
    record.CaptionCalls += 1;
}

pub unsafe fn rec_print(id: i32, x: u32, y: u32, fore: u32, back: u32, flag: TextPrintType) {
    let record = &mut *record();
    let i = record.PrintCalls;
    if i >= 0 && (i as usize) < record.PrintID.len() {
        let i = i as usize;
        record.PrintID[i] = id;
        record.PrintX[i] = x as i32;
        record.PrintY[i] = y as i32;
        record.PrintFore[i] = fore as i32;
        record.PrintBack[i] = back as i32;
        record.PrintFlag[i] = flag as i32;
    }
    record.PrintCalls += 1;
}

pub unsafe fn rec_mouse_shape(mouse: i32) {
    let record = &mut *record();
    if record.MouseShapeCalls == 0 {
        record.MouseShape = mouse;
    }
    record.MouseShapeCalls += 1;
}

pub unsafe fn rec_mouse_revert() {
    (*record()).MouseRevertCalls += 1;
}

pub unsafe fn rec_hidden_clear() {
    (*record()).HiddenClearCalls += 1;
}

pub unsafe fn rec_map_flag(complete: i32) {
    let record = &mut *record();
    if record.MapFlagCalls == 0 {
        record.MapFlagComplete = complete;
    }
    record.MapFlagCalls += 1;
}

pub unsafe fn rec_map_render() {
    (*record()).MapRenderCalls += 1;
}

pub unsafe fn rec_event(special: *const c_void) {
    let data = &*(special as *const SpecialClass);
    let record = &mut *record();
    record.EventSpecial = [
        data.IsSeparate as i32,
        data.IsNamed as i32,
        data.IsDefenderAdvantage as i32,
        data.IsVisibleTarget as i32,
        data.IsTreeTarget as i32,
        data.IsMCVDeploy as i32,
        data.IsSmartDefense as i32,
        data.IsThreePoint as i32,
        data.IsTGrowth as i32,
        data.IsTSpread as i32,
        data.IsTFast as i32,
        data.IsRoad as i32,
        data.IsScatter as i32,
    ];
    record.EventCalls += 1;
}

pub unsafe fn rec_box(x: i32, y: i32, w: i32, h: i32, style: i32, filled: i32) {
    let record = &mut *record();
    let i = record.BoxCalls;
    if i >= 0 && (i as usize) < record.BoxX.len() {
        let i = i as usize;
        record.BoxX[i] = x;
        record.BoxY[i] = y;
        record.BoxW[i] = w;
        record.BoxH[i] = h;
        record.BoxStyle[i] = style;
        record.BoxFilled[i] = filled;
    }
    record.BoxCalls += 1;
}

pub unsafe fn rec_fill(sx: i32, sy: i32, dx: i32, dy: i32, color: i32) {
    let record = &mut *record();
    let i = record.FillCalls;
    if i >= 0 && (i as usize) < record.FillX1.len() {
        let i = i as usize;
        record.FillX1[i] = sx;
        record.FillY1[i] = sy;
        record.FillX2[i] = dx;
        record.FillY2[i] = dy;
        record.FillColor[i] = color;
    }
    record.FillCalls += 1;
}

pub unsafe fn rec_line(sx: i32, sy: i32, dx: i32, dy: i32, color: i32) {
    let record = &mut *record();
    let i = record.LineCalls;
    if i >= 0 && (i as usize) < record.LineX1.len() {
        let i = i as usize;
        record.LineX1[i] = sx;
        record.LineY1[i] = sy;
        record.LineX2[i] = dx;
        record.LineY2[i] = dy;
        record.LineColor[i] = color;
    }
    record.LineCalls += 1;
}

pub unsafe fn rec_set_logic_page(_page: &mut GraphicViewPortClass) {
    rec_logic_page();
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 32];
    INPUT_HEAD += 1;

    if key == 0x5EED {
        (*all_surfaces()).SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        37 => b"OK\0".as_ptr() as *const c_char,
        27 => b"Cancel\0".as_ptr() as *const c_char,
        _ => b"#\0".as_ptr() as *const c_char,
    }
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        0
    } else {
        let mut len = 0;
        while *text.add(len) != 0 {
            len += 1;
        }
        6 * len as i32
    }
}

// The `DisplayClass`/`GraphicBufferClass` members the dialog reaches. They are
// declared in `specialstub.h` and defined in `specialstub.cpp`; here they are
// inherent methods on the generated types so the shipped call sites are
// unchanged.
impl DisplayClass {
    pub unsafe fn Override_Mouse_Shape(_this: *mut Self, mouse: MouseType, _wwsmall: bool) -> bool {
        rec_mouse_shape(mouse as i32);
        true
    }

    pub unsafe fn Revert_Mouse_Shape(_this: *mut Self) {
        rec_mouse_revert();
    }

    pub unsafe fn Flag_To_Redraw(_this: *mut Self, complete: bool) {
        rec_map_flag(complete as i32);
    }

    pub unsafe fn Render(_this: *mut Self) {
        rec_map_render();
    }
}

impl GraphicBufferClass {
    pub unsafe fn Clear(_this: *mut Self) {
        rec_hidden_clear();
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness and the parity tests drive.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_dialog() {
    generated::Special_Dialog_21();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_record() -> *const SpecialRecord {
    record()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_record_reset() {
    *record() = std::mem::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    (*all_surfaces()).SurfacesRestored = 0;
    *game_to_play() = 0;
    MAIN_LOOP_RESULT = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 32] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_set_game(game: i32) {
    *game_to_play() = game as GameEnum;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_set_main_loop(value: i32) {
    MAIN_LOOP_RESULT = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_td_set_flags(
    separate: i32,
    visible: i32,
    tree: i32,
    mcv: i32,
    smart: i32,
    three: i32,
    fast: i32,
    road: i32,
    scatter: i32,
    named: i32,
    defender: i32,
    growth: i32,
    spread: i32,
) {
    let special = &mut *special();
    special.IsSeparate = separate as u32;
    special.IsVisibleTarget = visible as u32;
    special.IsTreeTarget = tree as u32;
    special.IsMCVDeploy = mcv as u32;
    special.IsSmartDefense = smart as u32;
    special.IsThreePoint = three as u32;
    special.IsTFast = fast as u32;
    special.IsRoad = road as u32;
    special.IsScatter = scatter as u32;
    special.IsNamed = named as u32;
    special.IsDefenderAdvantage = defender as u32;
    special.IsTGrowth = growth as u32;
    special.IsTSpread = spread as u32;
    special.HealthBarDisplayMode = SpecialClass_eHealthBarDisplayMode_HB_SELECTED;
    special.ResourceBarDisplayMode = SpecialClass_eResourceBarDisplayMode_RB_SELECTED;
    special.ModernBalance = 0;
}
