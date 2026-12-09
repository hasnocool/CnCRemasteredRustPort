//! `special` -- `REDALERT/SPECIAL.CPP`, translated.
//!
//! The Red Alert special-options unit owns four live definitions: the
//! `SpecialClass::Init` defaults, `PWEditClass::Draw_Text`'s obscured paint,
//! `Fetch_Password` and `Fetch_Difficulty`. `Special_Dialog` is compiled out
//! by `#if (0)//PG` in the shipped source, so the translation keeps it as an
//! empty function.
//!
//! **The closure is the gadget chain.** `GadgetClass` (with the flattened
//! `LinkClass` fields and `Add` from `LINK.CPP:280-306`), `ControlClass`,
//! `TextButtonClass`, `EditClass`, `PWEditClass` and `SliderClass` are
//! supplied by `cpp/extracted/special/specialstub.h` with the shipped
//! constructor and method bodies. cpp2rust emits no base markers for that
//! shape, so `tools/patch_special_output.py` performs the same flatten at the
//! Rust level and restores the base initialisers.
//!
//! The window layer, the display surface, the text/font lookups, the
//! fine-difficulty rule and the scripted input source are recorders below; the
//! differential harness compares the record field by field with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim from
// `cpp/extracted/special/specialstub.cpp` and `cpp/harness/special_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialRecord {
    pub InitCalls: i32,
    pub InitFlags: [i32; 13],

    pub ConquerCalls: i32,
    pub ConquerHash: [i32; 8],
    pub ConquerX: [i32; 8],
    pub ConquerY: [i32; 8],
    pub ConquerFore: [i32; 8],
    pub ConquerBack: [i32; 8],
    pub ConquerFlag: [i32; 8],
    pub ConquerWidth: [i32; 8],

    pub TextButtonCalls: i32,
    pub TbID: [i32; 8],
    pub TbText: [i32; 8],
    pub TbX: [i32; 8],
    pub TbY: [i32; 8],
    pub TbW: [i32; 8],
    pub TbH: [i32; 8],

    pub PWEditCalls: i32,
    pub PwID: [i32; 4],
    pub PwMaxLen: [i32; 4],
    pub PwX: [i32; 4],
    pub PwY: [i32; 4],
    pub PwW: [i32; 4],
    pub PwH: [i32; 4],

    pub SliderCalls: i32,
    pub SliderID: [i32; 4],
    pub SliderX: [i32; 4],
    pub SliderY: [i32; 4],
    pub SliderW: [i32; 4],
    pub SliderH: [i32; 4],

    pub SliderOpCalls: i32,
    pub SliderOp: [i32; 16],
    pub SliderValue: [i32; 16],
    pub SliderCur: [i32; 16],
    pub SliderMax: [i32; 16],
    pub SliderThumb: [i32; 16],
    pub SliderThumbSize: [i32; 16],
    pub SliderThumbStart: [i32; 16],

    pub AddCalls: i32,
    pub AddThis: [i32; 16],
    pub AddList: [i32; 16],

    pub FocusCalls: i32,
    pub FocusID: [i32; 8],

    pub InputCalls: i32,
    pub InputKeys: [i32; 16],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub VisitKind: [i32; 32],
    pub VisitID: [i32; 32],
    pub VisitX: [i32; 32],
    pub VisitY: [i32; 32],
    pub VisitW: [i32; 32],
    pub VisitH: [i32; 32],
    pub VisitRedrew: [i32; 32],

    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub DialogCalls: i32,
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
    pub PrintText: [i32; 32],
    pub PrintX: [i32; 32],
    pub PrintY: [i32; 32],
    pub PrintFore: [i32; 32],
    pub PrintBack: [i32; 32],
    pub PrintFlag: [i32; 32],

    pub FormatCalls: i32,
    pub FormatMaxWidth: [i32; 8],
    pub FormatWidth: [i32; 8],
    pub FormatHeight: [i32; 8],

    pub PasswordCalls: i32,
    pub PasswordHash: [i32; 4],

    pub DifficultyCalls: i32,
    pub DifficultyValue: [i32; 4],

    pub FineDifficulty: i32,
}

// ---------------------------------------------------------------------------
// The closure's process-global state (the C++ side keeps the same objects in
// `specialstub.cpp`).
// ---------------------------------------------------------------------------

const ZERO_RECORD: SpecialRecord = unsafe { std::mem::zeroed() };
const ZERO_SPECIAL: SpecialClass = unsafe { std::mem::zeroed() };
const ZERO_REMAP: RemapControlType = unsafe { std::mem::zeroed() };

static mut RECORD: SpecialRecord = ZERO_RECORD;
static mut SPECIAL: SpecialClass = ZERO_SPECIAL;
static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
static mut RULE: RuleClass = RuleClass { IsFineDifficulty: 0 };
static mut COLOR_REMAPS: [RemapControlType; 11] = [ZERO_REMAP; 11];
static mut FONT_PTR: *const c_void = std::ptr::null();
static mut GRAD_FONT6_PTR: *const c_void = std::ptr::null();
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_Y_SPACING: i32 = 2;
static mut FONT_X_SPACING: i32 = 6;
static mut FOCUSED: *mut GadgetClass = std::ptr::null_mut();
static mut COLOR_SCHEME: *mut RemapControlType = std::ptr::null_mut();

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;

pub fn record() -> &'static mut SpecialRecord {
    unsafe { &mut *(&raw mut RECORD) }
}

pub fn special() -> *mut SpecialClass {
    unsafe { &raw mut SPECIAL }
}

pub fn seen_buff() -> &'static mut GraphicViewPortClass {
    unsafe { &mut *(&raw mut SEEN_BUFF) }
}

pub fn all_surfaces() -> &'static mut SurfaceMonitorClass {
    unsafe { &mut *(&raw mut ALL_SURFACES) }
}

pub fn rule() -> &'static mut RuleClass {
    unsafe { &mut *(&raw mut RULE) }
}

pub fn color_remaps() -> &'static mut [RemapControlType; 11] {
    unsafe { &mut *(&raw mut COLOR_REMAPS) }
}

pub fn font_ptr() -> &'static mut *const c_void {
    unsafe { &mut *(&raw mut FONT_PTR) }
}

pub fn grad_font6_ptr() -> &'static mut *const c_void {
    unsafe { &mut *(&raw mut GRAD_FONT6_PTR) }
}

pub fn font_height() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_HEIGHT) }
}

pub fn font_y_spacing() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_Y_SPACING) }
}

pub fn font_x_spacing() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_X_SPACING) }
}

pub fn focused() -> &'static mut *mut GadgetClass {
    unsafe { &mut *(&raw mut FOCUSED) }
}

pub fn color_scheme() -> &'static mut *mut RemapControlType {
    unsafe { &mut *(&raw mut COLOR_SCHEME) }
}

// ---------------------------------------------------------------------------
// The closure's recorders.
// ---------------------------------------------------------------------------

fn text_hash(text: *const c_char) -> i32 {
    let mut hash: u32 = 2166136261;
    if !text.is_null() {
        unsafe {
            let mut at = 0;
            while *text.add(at) != 0 {
                hash ^= (*text.add(at) as u8) as u32;
                hash = hash.wrapping_mul(16777619);
                at += 1;
            }
        }
    }
    hash as i32
}

fn fore_index(fore: *mut RemapControlType) -> i32 {
    let base = unsafe { &raw mut COLOR_REMAPS[0] };
    let index = fore as isize - base as isize;
    let index = index / std::mem::size_of::<RemapControlType>() as isize;
    if index >= 0 && index < 11 {
        index as i32
    } else {
        -1
    }
}

/// `COORDA.ASM:71-118`, statement for statement.
pub fn cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    if base == 0 {
        0xFFFF
    } else {
        (cardinal << 8) / base
    }
}

pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    let mut product = base.wrapping_mul(fixed);
    product = product.wrapping_add(0x80);
    if product & 0xFF000000 != 0 {
        0xFFFF
    } else {
        product >> 8
    }
}

pub unsafe fn rec_init(flags: &SpecialClass) {
    let record = record();
    if record.InitCalls < 4 {
        record.InitFlags = [
            flags.IsShadowGrow as i32,
            flags.IsSpeedBuild as i32,
            flags.IsFromInstall as i32,
            flags.IsCaptureTheFlag as i32,
            flags.IsInert as i32,
            flags.IsThreePoint as i32,
            flags.IsTGrowth as i32,
            flags.IsTSpread as i32,
            flags.IsFromWChat as i32,
            flags.UseMCVDeploy as i32,
            flags.IsMCVDeploy as i32,
            flags.IsEarlyWin as i32,
            flags.ModernBalance as i32,
        ];
    }
    record.InitCalls += 1;
}

pub unsafe fn rec_conquer(
    text_hash: i32,
    x: i32,
    y: i32,
    fore: i32,
    back: i32,
    flag: i32,
    width: i32,
) {
    let record = record();
    let i = record.ConquerCalls;
    if i >= 0 && (i as usize) < record.ConquerHash.len() {
        let i = i as usize;
        record.ConquerHash[i] = text_hash;
        record.ConquerX[i] = x;
        record.ConquerY[i] = y;
        record.ConquerFore[i] = fore;
        record.ConquerBack[i] = back;
        record.ConquerFlag[i] = flag;
        record.ConquerWidth[i] = width;
    }
    record.ConquerCalls += 1;
}

pub unsafe fn rec_text_button(id: i32, text: i32, x: i32, y: i32, w: i32, h: i32) {
    let record = record();
    let i = record.TextButtonCalls;
    if i >= 0 && (i as usize) < record.TbID.len() {
        let i = i as usize;
        record.TbID[i] = id;
        record.TbText[i] = text;
        record.TbX[i] = x;
        record.TbY[i] = y;
        record.TbW[i] = w;
        record.TbH[i] = h;
    }
    record.TextButtonCalls += 1;
}

pub unsafe fn rec_pwedit(id: i32, max_len: i32, x: i32, y: i32, w: i32, h: i32) {
    let record = record();
    let i = record.PWEditCalls;
    if i >= 0 && (i as usize) < record.PwID.len() {
        let i = i as usize;
        record.PwID[i] = id;
        record.PwMaxLen[i] = max_len;
        record.PwX[i] = x;
        record.PwY[i] = y;
        record.PwW[i] = w;
        record.PwH[i] = h;
    }
    record.PWEditCalls += 1;
}

pub unsafe fn rec_slider(id: i32, x: i32, y: i32, w: i32, h: i32) {
    let record = record();
    let i = record.SliderCalls;
    if i >= 0 && (i as usize) < record.SliderID.len() {
        let i = i as usize;
        record.SliderID[i] = id;
        record.SliderX[i] = x;
        record.SliderY[i] = y;
        record.SliderW[i] = w;
        record.SliderH[i] = h;
    }
    record.SliderCalls += 1;
}

pub unsafe fn rec_slider_op(
    op: i32,
    value: i32,
    cur: i32,
    max: i32,
    thumb: i32,
    thumb_size: i32,
    thumb_start: i32,
) {
    let record = record();
    let i = record.SliderOpCalls;
    if i >= 0 && (i as usize) < record.SliderOp.len() {
        let i = i as usize;
        record.SliderOp[i] = op;
        record.SliderValue[i] = value;
        record.SliderCur[i] = cur;
        record.SliderMax[i] = max;
        record.SliderThumb[i] = thumb;
        record.SliderThumbSize[i] = thumb_size;
        record.SliderThumbStart[i] = thumb_start;
    }
    record.SliderOpCalls += 1;
}

pub unsafe fn rec_add(this_id: i32, list_id: i32) {
    let record = record();
    let i = record.AddCalls;
    if i >= 0 && (i as usize) < record.AddThis.len() {
        record.AddThis[i as usize] = this_id;
        record.AddList[i as usize] = list_id;
    }
    record.AddCalls += 1;
}

pub unsafe fn rec_focus(id: i32) {
    let record = record();
    let i = record.FocusCalls;
    if i >= 0 && (i as usize) < record.FocusID.len() {
        record.FocusID[i as usize] = id;
    }
    record.FocusCalls += 1;
}

pub unsafe fn rec_input(key: i32) {
    let record = record();
    let i = record.InputCalls;
    if i >= 0 && (i as usize) < record.InputKeys.len() {
        record.InputKeys[i as usize] = key;
    }
    record.InputCalls += 1;
}

pub unsafe fn rec_draw_all(forced: i32) {
    let record = record();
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
    _repaint: i32,
) {
    let record = record();
    let i = record.VisitCalls;
    if i >= 0 && (i as usize) < record.VisitKind.len() {
        let i = i as usize;
        record.VisitKind[i] = kind;
        record.VisitID[i] = id;
        record.VisitX[i] = x;
        record.VisitY[i] = y;
        record.VisitW[i] = w;
        record.VisitH[i] = h;
        record.VisitRedrew[i] = redrew;
    }
    let calls = record.DrawAllCalls;
    if calls > 0 && calls <= 8 {
        record.DrawAllVisits[(calls - 1) as usize] += 1;
    }
    record.VisitCalls += 1;
}

pub unsafe fn rec_logic_page() {
    record().LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    record().CallBacks += 1;
}

pub unsafe fn rec_hide_mouse() {
    record().HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    record().ShowMouse += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    let record = record();
    if record.DialogCalls == 0 {
        record.DialogX = x;
        record.DialogY = y;
        record.DialogW = w;
        record.DialogH = h;
    }
    record.DialogCalls += 1;
}

pub unsafe fn rec_caption(id: i32, x: i32, y: i32, w: i32) {
    let record = record();
    if record.CaptionCalls == 0 {
        record.CaptionID = id;
        record.CaptionX = x;
        record.CaptionY = y;
        record.CaptionW = w;
    }
    record.CaptionCalls += 1;
}

pub unsafe fn rec_print(text: i32, x: i32, y: i32, fore: i32, back: i32, flag: i32) {
    let record = record();
    let i = record.PrintCalls;
    if i >= 0 && (i as usize) < record.PrintText.len() {
        let i = i as usize;
        record.PrintText[i] = text;
        record.PrintX[i] = x;
        record.PrintY[i] = y;
        record.PrintFore[i] = fore;
        record.PrintBack[i] = back;
        record.PrintFlag[i] = flag;
    }
    record.PrintCalls += 1;
}

pub unsafe fn rec_format(maxwidth: i32, width: i32, height: i32) {
    let record = record();
    let i = record.FormatCalls;
    if i >= 0 && (i as usize) < record.FormatMaxWidth.len() {
        let i = i as usize;
        record.FormatMaxWidth[i] = maxwidth;
        record.FormatWidth[i] = width;
        record.FormatHeight[i] = height;
    }
    record.FormatCalls += 1;
}

pub unsafe fn rec_password(text: *const c_char) {
    let record = record();
    let i = record.PasswordCalls;
    if i >= 0 && (i as usize) < record.PasswordHash.len() {
        record.PasswordHash[i as usize] = text_hash(text);
    }
    record.PasswordCalls += 1;
}

pub unsafe fn rec_difficulty(value: i32) {
    let record = record();
    let i = record.DifficultyCalls;
    if i >= 0 && (i as usize) < record.DifficultyValue.len() {
        record.DifficultyValue[i as usize] = value;
    }
    record.DifficultyCalls += 1;
}

// ---------------------------------------------------------------------------
// The text/font/window seam the translated call sites use.
// ---------------------------------------------------------------------------

pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        23 => b"OK\0".as_ptr() as *const c_char,
        19 => b"Cancel\0".as_ptr() as *const c_char,
        472 => b"Select a difficulty level.\0".as_ptr() as *const c_char,
        470 => b"Hard\0".as_ptr() as *const c_char,
        469 => b"Easy\0".as_ptr() as *const c_char,
        471 => b"Normal\0".as_ptr() as *const c_char,
        _ => b"\0".as_ptr() as *const c_char,
    }
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        0
    } else {
        6 * libcshim::cnc_strlen(text) as i32
    }
}

pub unsafe fn char_pixel_width(_chr: c_char) -> i32 {
    6
}

pub unsafe fn format_window_string(
    _text: *mut c_char,
    maxwidth: i32,
    width: *mut i32,
    height: *mut i32,
) {
    *width = maxwidth;
    *height = FONT_HEIGHT + FONT_Y_SPACING;
    rec_format(maxwidth, *width, *height);
}

pub unsafe fn conquer_clip_text_print(
    text: *const c_char,
    x: i32,
    y: i32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
    width: i32,
    _tabs: *const i32,
) {
    rec_conquer(
        text_hash(text),
        x,
        y,
        fore_index(fore),
        back as i32,
        flag as i32,
        width,
    );
}

pub unsafe fn fancy_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    rec_print(
        text_hash(text),
        x as i32,
        y as i32,
        fore_index(fore),
        back as i32,
        flag as i32,
    );
}

pub unsafe fn fancy_text_print_int(
    text: i32,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    rec_print(
        text,
        x as i32,
        y as i32,
        fore_index(fore),
        back as i32,
        flag as i32,
    );
}

pub unsafe fn rec_set_logic_page(_page: &mut GraphicViewPortClass) {
    rec_logic_page();
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 16];
    INPUT_HEAD += 1;

    if key == 0x5EED {
        ALL_SURFACES.SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_special_record() -> *const SpecialRecord {
    &raw const RECORD
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_record_reset(fine_difficulty: i32) {
    RECORD = std::mem::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    ALL_SURFACES.SurfacesRestored = 0;
    RULE.IsFineDifficulty = if fine_difficulty != 0 { 1 } else { 0 };
    FONT_PTR = std::ptr::null();
    GRAD_FONT6_PTR = std::ptr::null();
    FOCUSED = std::ptr::null_mut();
    COLOR_SCHEME = &raw mut COLOR_REMAPS[5];
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_set_fonts(grad: i32) {
    FONT_PTR = &raw const FONT_HEIGHT as *const c_void;
    if grad != 0 {
        GRAD_FONT6_PTR = FONT_PTR;
    } else {
        GRAD_FONT6_PTR = std::ptr::null();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_init() {
    SpecialClass::Init(special());
    rec_init(&*special());
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_draw_text(
    text: *const c_char,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    max_len: i32,
    focus: i32,
) {
    let mut edit: PWEditClass = std::mem::zeroed();
    let mut buffer: [c_char; 45] = [0; 45];
    PWEditClass::construct(
        &raw mut edit,
        2,
        buffer.as_mut_ptr(),
        max_len,
        TextPrintType_TPF_6PT_GRAD | TextPrintType_TPF_NOSHADOW,
        x,
        y,
        width,
        height,
    );
    if focus != 0 {
        GadgetClass::Set_Focus(&raw mut edit as *mut PWEditClass as *mut GadgetClass);
    }
    PWEditClass::Draw_Text(&mut edit, text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_fetch_password(
    caption: i32,
    message: i32,
    btext: i32,
) -> *const c_char {
    let text = Fetch_Password(caption, message, btext);
    rec_password(text);
    text
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_fetch_difficulty() -> i32 {
    let value = Fetch_Difficulty();
    rec_difficulty(value);
    value
}
