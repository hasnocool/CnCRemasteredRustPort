//! The dialog text/box helpers from `REDALERT/DIALOG.CPP` -- thirteen free
//! functions.
//!
//! `DIALOG.CPP` includes `function.h` and `defines.h`, the umbrella and the
//! constant tables. Measured: the unit is **383 own live lines**, with no
//! class of its own. The functions are `Dialog_Box`, `Draw_Box`,
//! `Format_Window_String`, `Window_Box`, `Simple_Text_Print`, the two
//! `Fancy_Text_Print` overloads, `Conquer_Clip_Text_Print`, both
//! `Plain_Text_Print` overloads, `Font_Palette` and both `Draw_Caption`
//! overloads.
//!
//! **The arithmetic is the module.** `Draw_Box` picks one of six shipped
//! `ButtonColors` rows and draws the fill, the two shadow lines, the two
//! highlight lines and the two corner pixels; `Format_Window_String` walks the
//! fixed six-pixel metric and rewrites the breaks; `Simple_Text_Print` derives
//! the font palette from the flags, picks the font, adjusts the spacing and
//! prints only when inside the page. The page/shape/mouse layer and the
//! recorders below are the closure.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

pub use cnc_support::{libcshim, postfix};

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
    use crate::{cnc_vsprintf, VaArg, VaArgAccess};
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, c_void, CStr};

/// `RESFACTOR` under the shipped `WIN32` (`DEFINES.H:222`).
pub const RESFACTOR: i32 = 2;
/// `TXT_NONE` (`CONQUER.H:16`).
pub const TXT_NONE: i32 = 0;
/// `SHAPE_WIN_REL` (`SHAPE.H:70`).
pub const SHAPE_WIN_REL: i32 = 0x0010;
/// `TBLACK` (`WWSTD.H:322`).
pub const TBLACK: i32 = 0;
pub const BLACK: i32 = 12;
pub const DKGREY: i32 = 13;
pub const LTGREY: i32 = 14;
pub const WHITE: i32 = 15;
pub const PCOLOR_RED: i32 = 2;
pub const PCOLOR_COUNT: i32 = 11;

// ---------------------------------------------------------------------------
// C varargs, lowered by cpp2rust to a `Box<[VaArg]>`.
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

pub trait FromVaArg {
    /// # Safety
    /// `arg` must be the `VaArg` variant the shipped varargs call passes for this type.
    unsafe fn from_va(arg: &VaArg) -> Self;
}

impl FromVaArg for i32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as i32,
            VaArg::UInt(v) => v as i32,
            VaArg::Str(p) => p as i64 as i32,
            VaArg::Ptr(p) => p as i64 as i32,
            VaArg::Float(v) => v as i32,
        }
    }
}

impl FromVaArg for i64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v,
            VaArg::UInt(v) => v as i64,
            VaArg::Str(p) => p as i64,
            VaArg::Ptr(p) => p as i64,
            VaArg::Float(v) => v as i64,
        }
    }
}

impl FromVaArg for u32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as u32,
            VaArg::UInt(v) => v as u32,
            VaArg::Str(p) => p as u64 as u32,
            VaArg::Ptr(p) => p as u64 as u32,
            VaArg::Float(v) => v as u32,
        }
    }
}

impl FromVaArg for u64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as u64,
            VaArg::UInt(v) => v,
            VaArg::Str(p) => p as u64,
            VaArg::Ptr(p) => p as u64,
            VaArg::Float(v) => v as u64,
        }
    }
}

impl FromVaArg for usize {
    unsafe fn from_va(arg: &VaArg) -> Self {
        <u64 as FromVaArg>::from_va(arg) as usize
    }
}

impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}

impl FromVaArg for *mut c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        <*const c_char as FromVaArg>::from_va(arg) as *mut c_char
    }
}

pub trait VaArgAccess {
    fn arg<T: FromVaArg>(&self) -> T;
}

impl VaArgAccess for *const VaArg {
    fn arg<T: FromVaArg>(&self) -> T {
        unsafe { T::from_va(&**self) }
    }
}

unsafe fn out_write(out: *mut c_char, pos: &mut usize, byte: u8) {
    *out.add(*pos) = byte as c_char;
    *pos += 1;
}

/// The `vsprintf` the two `Fancy_Text_Print` overloads call. Supports the
/// integer/character/string conversions the dialog passes (`%d`, `%i`, `%u`,
/// `%x`, `%X`, `%c`, `%s`, `%ld`, `%lu`), with `%%` and ignored width/flags.
///
/// # Safety
/// `dest` must have room for the result; `fmt` NUL-terminated; `args` must
/// carry one `VaArg` per conversion.
#[no_mangle]
pub unsafe extern "C" fn cnc_vsprintf(
    dest: *mut c_char,
    fmt: *const c_char,
    args: *const VaArg,
) -> i32 {
    let mut pos = 0usize;
    let mut argi = 0usize;
    let mut i = 0usize;
    loop {
        let byte = *fmt.add(i) as u8;
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            out_write(dest, &mut pos, byte);
            i += 1;
            continue;
        }
        i += 1;
        if *fmt.add(i) as u8 == b'%' {
            out_write(dest, &mut pos, b'%');
            i += 1;
            continue;
        }
        let mut long = false;
        loop {
            let spec = *fmt.add(i) as u8;
            if spec == b'l' {
                long = true;
                i += 1;
            } else if spec.is_ascii_digit() || spec == b'+' || spec == b'-' || spec == b'#' {
                i += 1;
            } else {
                break;
            }
        }
        let spec = *fmt.add(i) as u8;
        i += 1;
        let arg = if args.is_null() {
            VaArg::Int(0)
        } else {
            *args.add(argi)
        };
        argi += 1;
        match spec {
            b'd' | b'i' => {
                let value = <i64 as FromVaArg>::from_va(&arg);
                write_signed(dest, &mut pos, value, long);
            }
            b'u' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                write_unsigned(dest, &mut pos, value, 10, false);
            }
            b'x' | b'X' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                write_unsigned(dest, &mut pos, value, 16, spec == b'X');
            }
            b'c' => {
                let value = <i32 as FromVaArg>::from_va(&arg) as u8;
                out_write(dest, &mut pos, value);
            }
            b's' => {
                let text = <*const c_char as FromVaArg>::from_va(&arg);
                if !text.is_null() {
                    let bytes = CStr::from_ptr(text).to_bytes();
                    for b in bytes {
                        out_write(dest, &mut pos, *b);
                    }
                }
            }
            _ => {
                out_write(dest, &mut pos, b'%');
                out_write(dest, &mut pos, spec);
            }
        }
    }
    *dest.add(pos) = 0;
    pos as i32
}

unsafe fn write_signed(out: *mut c_char, pos: &mut usize, value: i64, _long: bool) {
    if value < 0 {
        out_write(out, pos, b'-');
    }
    let magnitude = if value < 0 {
        (value as i128).unsigned_abs() as u64
    } else {
        value as u64
    };
    write_unsigned(out, pos, magnitude, 10, false);
}

unsafe fn write_unsigned(out: *mut c_char, pos: &mut usize, value: u64, base: u64, upper: bool) {
    let mut digits = [0u8; 24];
    let mut n = 0usize;
    if value == 0 {
        digits[0] = b'0';
        n = 1;
    }
    let mut v = value;
    while v != 0 {
        let d = (v % base) as u8;
        digits[n] = if d < 10 {
            b'0' + d
        } else if upper {
            b'A' + (d - 10)
        } else {
            b'a' + (d - 10)
        };
        n += 1;
        v /= base;
    }
    while n > 0 {
        n -= 1;
        out_write(out, pos, digits[n]);
    }
}

// ---------------------------------------------------------------------------
// The display state and recorders.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BoxCall {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub color: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TextCall {
    pub text: [u8; 64],
    pub x: u32,
    pub y: u32,
    pub fore: i32,
    pub back: i32,
}

impl Default for TextCall {
    fn default() -> Self {
        Self {
            text: [0; 64],
            x: 0,
            y: 0,
            fore: 0,
            back: 0,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BlitCall {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub w: i32,
    pub h: i32,
    pub has_source: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HideCall {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ShapeCall {
    pub shape_num: i32,
    pub x: i32,
    pub y: i32,
    pub window: i32,
    pub flags: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DialogRecord {
    pub Fill: [BoxCall; 64],
    pub FillCalls: i32,
    pub DrawRect: [BoxCall; 64],
    pub DrawRectCalls: i32,
    pub DrawLine: [BoxCall; 64],
    pub DrawLineCalls: i32,
    pub PutPixel: [BoxCall; 64],
    pub PutPixelCalls: i32,
    pub Print: [TextCall; 32],
    pub PrintCalls: i32,
    pub Blit: [BlitCall; 32],
    pub BlitCalls: i32,
    pub LogicPageCalls: i32,
    pub Hide: [HideCall; 16],
    pub HideCalls: i32,
    pub ShowMouseCalls: i32,
    pub RetrieveName: [u8; 64],
    pub RetrieveCalls: i32,
    pub Shape: [ShapeCall; 32],
    pub ShapeCalls: i32,
    pub DrawMouseCalls: i32,
    pub EraseMouseCalls: i32,
    pub SetFontCalls: i32,
    pub SetFontPaletteCalls: i32,
    pub FontPalette: [u8; 16],
}

impl Default for DialogRecord {
    fn default() -> Self {
        Self {
            Fill: [BoxCall::default(); 64],
            FillCalls: 0,
            DrawRect: [BoxCall::default(); 64],
            DrawRectCalls: 0,
            DrawLine: [BoxCall::default(); 64],
            DrawLineCalls: 0,
            PutPixel: [BoxCall::default(); 64],
            PutPixelCalls: 0,
            Print: [TextCall::default(); 32],
            PrintCalls: 0,
            Blit: [BlitCall::default(); 32],
            BlitCalls: 0,
            LogicPageCalls: 0,
            Hide: [HideCall::default(); 16],
            HideCalls: 0,
            ShowMouseCalls: 0,
            RetrieveName: [0; 64],
            RetrieveCalls: 0,
            Shape: [ShapeCall::default(); 32],
            ShapeCalls: 0,
            DrawMouseCalls: 0,
            EraseMouseCalls: 0,
            SetFontCalls: 0,
            SetFontPaletteCalls: 0,
            FontPalette: [0; 16],
        }
    }
}

static mut RECORD: DialogRecord = DialogRecord {
    Fill: [BoxCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
        color: 0,
    }; 64],
    FillCalls: 0,
    DrawRect: [BoxCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
        color: 0,
    }; 64],
    DrawRectCalls: 0,
    DrawLine: [BoxCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
        color: 0,
    }; 64],
    DrawLineCalls: 0,
    PutPixel: [BoxCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
        color: 0,
    }; 64],
    PutPixelCalls: 0,
    Print: [TextCall {
        text: [0; 64],
        x: 0,
        y: 0,
        fore: 0,
        back: 0,
    }; 32],
    PrintCalls: 0,
    Blit: [BlitCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
        w: 0,
        h: 0,
        has_source: 0,
    }; 32],
    BlitCalls: 0,
    LogicPageCalls: 0,
    Hide: [HideCall {
        x1: 0,
        y1: 0,
        x2: 0,
        y2: 0,
    }; 16],
    HideCalls: 0,
    ShowMouseCalls: 0,
    RetrieveName: [0; 64],
    RetrieveCalls: 0,
    Shape: [ShapeCall {
        shape_num: 0,
        x: 0,
        y: 0,
        window: 0,
        flags: 0,
    }; 32],
    ShapeCalls: 0,
    DrawMouseCalls: 0,
    EraseMouseCalls: 0,
    SetFontCalls: 0,
    SetFontPaletteCalls: 0,
    FontPalette: [0; 16],
};

static mut WINDOW_LIST: [[i32; 9]; 9] = [[0; 9]; 9];
static mut SEEN_BUFF: generated::GraphicViewPortClass = generated::GraphicViewPortClass {
    Width: 640,
    Height: 400,
};
static mut HID_PAGE: generated::GraphicViewPortClass = generated::GraphicViewPortClass {
    Width: 640,
    Height: 400,
};
static mut LOGIC_PAGE: *mut generated::GraphicViewPortClass = std::ptr::null_mut();
static mut WW_MOUSE: generated::WWMouseClass = generated::WWMouseClass {};
static mut COLOR_REMAPS: [generated::RemapControlType; 11] = [generated::RemapControlType {
    BrightColor: 0,
    Color: 0,
    RemapTable: [0; 256],
    FontRemap: [0; 16],
    Shadow: 0,
    Background: 0,
    Corners: 0,
    Highlight: 0,
    Box: 0,
    Bright: 0,
    Underline: 0,
    Bar: 0,
}; 11];
static mut DEBUG_MAP: bool = false;
static mut FONT_X_SPACING: i32 = 0;
static mut FONT_Y_SPACING: i32 = 0;
static mut FONT_HEIGHT: c_char = 10;
static FONT_TOKENS: [u8; 12] = [0; 12];

pub fn reset_record() {
    unsafe {
        RECORD = DialogRecord::default();
        LOGIC_PAGE = &raw mut SEEN_BUFF;
        DEBUG_MAP = false;
    }
}

pub fn record() -> DialogRecord {
    unsafe { RECORD }
}

pub fn window_list() -> *mut [[i32; 9]; 9] {
    &raw mut WINDOW_LIST
}

pub fn seen_buff() -> *mut generated::GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

pub fn hid_page() -> *mut generated::GraphicViewPortClass {
    &raw mut HID_PAGE
}

pub fn logic_page_slot() -> *mut *mut generated::GraphicViewPortClass {
    &raw mut LOGIC_PAGE
}

pub fn wwmouse() -> *mut generated::WWMouseClass {
    &raw mut WW_MOUSE
}

pub fn color_remaps() -> *mut [generated::RemapControlType; 11] {
    &raw mut COLOR_REMAPS
}

pub fn debug_map() -> bool {
    unsafe { DEBUG_MAP }
}

pub fn font_x_spacing() -> *mut i32 {
    &raw mut FONT_X_SPACING
}

pub fn font_y_spacing() -> *mut i32 {
    &raw mut FONT_Y_SPACING
}

pub fn font_height() -> *mut c_char {
    &raw mut FONT_HEIGHT
}

pub fn font_token(index: usize) -> *const c_void {
    &FONT_TOKENS[index] as *const u8 as *const c_void
}

fn copy_bytes(dest: &mut [u8; 64], source: *const c_char) {
    dest.fill(0);
    if source.is_null() {
        return;
    }
    let bytes = unsafe { CStr::from_ptr(source) }.to_bytes();
    let n = bytes.len().min(63);
    dest[..n].copy_from_slice(&bytes[..n]);
}

pub(crate) fn rec_fill_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
    unsafe {
        let index = RECORD.FillCalls;
        if (0..64).contains(&index) {
            RECORD.Fill[index as usize] = BoxCall {
                x1,
                y1,
                x2,
                y2,
                color,
            };
        }
        RECORD.FillCalls += 1;
    }
}

pub(crate) fn rec_draw_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
    unsafe {
        let index = RECORD.DrawRectCalls;
        if (0..64).contains(&index) {
            RECORD.DrawRect[index as usize] = BoxCall {
                x1,
                y1,
                x2,
                y2,
                color,
            };
        }
        RECORD.DrawRectCalls += 1;
    }
}

pub(crate) fn rec_draw_line(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
    unsafe {
        let index = RECORD.DrawLineCalls;
        if (0..64).contains(&index) {
            RECORD.DrawLine[index as usize] = BoxCall {
                x1,
                y1,
                x2,
                y2,
                color,
            };
        }
        RECORD.DrawLineCalls += 1;
    }
}

pub(crate) fn rec_put_pixel(x: i32, y: i32, color: i32) {
    unsafe {
        let index = RECORD.PutPixelCalls;
        if (0..64).contains(&index) {
            RECORD.PutPixel[index as usize] = BoxCall {
                x1: x,
                y1: y,
                x2: 0,
                y2: 0,
                color,
            };
        }
        RECORD.PutPixelCalls += 1;
    }
}

pub(crate) fn rec_print(text: *const c_char, x: u32, y: u32, fore: i32, back: i32) {
    unsafe {
        let index = RECORD.PrintCalls;
        if (0..32).contains(&index) {
            let mut call = TextCall {
                text: [0; 64],
                x,
                y,
                fore,
                back,
            };
            copy_bytes(&mut call.text, text);
            RECORD.Print[index as usize] = call;
        }
        RECORD.PrintCalls += 1;
    }
}

pub(crate) fn rec_blit(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32, has_source: i32) {
    unsafe {
        let index = RECORD.BlitCalls;
        if (0..32).contains(&index) {
            RECORD.Blit[index as usize] = BlitCall {
                x1,
                y1,
                x2,
                y2,
                w,
                h,
                has_source,
            };
        }
        RECORD.BlitCalls += 1;
    }
}

pub(crate) fn rec_logic_page() {
    unsafe {
        RECORD.LogicPageCalls += 1;
    }
}

pub(crate) fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        let index = RECORD.HideCalls;
        if (0..16).contains(&index) {
            RECORD.Hide[index as usize] = HideCall { x1, y1, x2, y2 };
        }
        RECORD.HideCalls += 1;
    }
}

pub(crate) fn rec_show_mouse() {
    unsafe {
        RECORD.ShowMouseCalls += 1;
    }
}

pub(crate) fn rec_retrieve(name: *const c_char) {
    unsafe {
        copy_bytes(&mut *std::ptr::addr_of_mut!(RECORD.RetrieveName), name);
        RECORD.RetrieveCalls += 1;
    }
}

pub(crate) fn rec_draw_shape(
    _shape: *const c_void,
    shape_num: i32,
    x: i32,
    y: i32,
    window: i32,
    flags: i32,
) {
    unsafe {
        let index = RECORD.ShapeCalls;
        if (0..32).contains(&index) {
            RECORD.Shape[index as usize] = ShapeCall {
                shape_num,
                x,
                y,
                window,
                flags,
            };
        }
        RECORD.ShapeCalls += 1;
    }
}

pub(crate) fn rec_draw_mouse() {
    unsafe {
        RECORD.DrawMouseCalls += 1;
    }
}

pub(crate) fn rec_erase_mouse(_forced: i32) {
    unsafe {
        RECORD.EraseMouseCalls += 1;
    }
}

pub(crate) fn rec_set_font(_font: *const c_void) {
    unsafe {
        RECORD.SetFontCalls += 1;
    }
}

pub(crate) fn rec_set_font_palette(palette: *const u8) {
    unsafe {
        if !palette.is_null() {
            let src = std::slice::from_raw_parts(palette, 16);
            for (i, s) in src.iter().enumerate() {
                RECORD.FontPalette[i] = *s;
            }
        }
        RECORD.SetFontPaletteCalls += 1;
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

fn empty_args() -> Box<[VaArg]> {
    Box::new([])
}

fn int_args(value: i64) -> Box<[VaArg]> {
    Box::new([VaArg::Int(value)])
}

fn str_args(value: *const c_char) -> Box<[VaArg]> {
    Box::new([VaArg::Str(value)])
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_dialog_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_dialog_record() -> *const DialogRecord {
    &raw const RECORD
}

#[no_mangle]
pub extern "C" fn cnc_dialog_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let index = window as usize;
        if index < 9 {
            WINDOW_LIST[index][0] = x;
            WINDOW_LIST[index][1] = y;
            WINDOW_LIST[index][2] = w;
            WINDOW_LIST[index][3] = h;
        }
    }
}

#[no_mangle]
pub extern "C" fn cnc_dialog_set_logic_page(page: i32) {
    unsafe {
        LOGIC_PAGE = if page == 1 {
            &raw mut SEEN_BUFF
        } else {
            &raw mut HID_PAGE
        };
    }
}

#[no_mangle]
pub extern "C" fn cnc_dialog_set_debug_map(value: i32) {
    unsafe {
        DEBUG_MAP = value != 0;
    }
}

#[no_mangle]
pub extern "C" fn cnc_dialog_set_font_metrics(height: i32, x: i32, y: i32) {
    unsafe {
        FONT_HEIGHT = height as c_char;
        FONT_X_SPACING = x;
        FONT_Y_SPACING = y;
    }
}

#[no_mangle]
pub extern "C" fn cnc_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::Dialog_Box_50(x, y, w, h) }
}

#[no_mangle]
pub extern "C" fn cnc_draw_box(x: i32, y: i32, w: i32, h: i32, up: u8, filled: i32) {
    unsafe { generated::Draw_Box_51(x, y, w, h, up, filled != 0) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_format_window_string(
    string: *mut c_char,
    maxlinelen: i32,
    width: *mut i32,
    height: *mut i32,
) -> i32 {
    generated::Format_Window_String_52(string, maxlinelen, width, height)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_window_box(window: u8, style: u8) {
    generated::Window_Box_53(window, style)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_simple_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
) {
    generated::Simple_Text_Print_54(text, x, y, fore, back, flag)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fancy_text_int(
    text: i32,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
    format: i32,
    value: i64,
) {
    let args = if format != 0 {
        int_args(value)
    } else {
        empty_args()
    };
    generated::Fancy_Text_Print_57(text, x, y, fore, back, flag, args)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fancy_text_str(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
    value: *const c_char,
) {
    let args = if value.is_null() {
        empty_args()
    } else {
        str_args(value)
    };
    generated::Fancy_Text_Print_59(text, x, y, fore, back, flag, args)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fancy_text_str_int(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
    value: i64,
) {
    generated::Fancy_Text_Print_59(text, x, y, fore, back, flag, int_args(value))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_clip_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
    width: i32,
    tabs: *const i32,
) {
    generated::Conquer_Clip_Text_Print_60(text, x, y, fore, back, flag, width, tabs)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_plain_text_int(
    text: i32,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    value: i64,
) {
    generated::Plain_Text_Print_63(text, x, y, fore, back, flag, int_args(value))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_plain_text_str(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    value: *const c_char,
) {
    generated::Plain_Text_Print_64(text, x, y, fore, back, flag, str_args(value))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_font_palette(color: i32) -> *const u8 {
    generated::Font_Palette_65(color)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_draw_caption_int(text: i32, x: i32, y: i32, w: i32) {
    generated::Draw_Caption_67(text, x, y, w)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_draw_caption_str(text: *const c_char, x: i32, y: i32, w: i32) {
    generated::Draw_Caption_68(text, x, y, w)
}

#[no_mangle]
pub extern "C" fn cnc_dialog_color_remaps() -> *mut [generated::RemapControlType; 11] {
    color_remaps()
}
