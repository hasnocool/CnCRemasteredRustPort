//! `ColorListClass` from `REDALERT/COLRLIST.CPP` / `COLRLIST.H` -- the Red
//! Alert colour list box.
//!
//! `COLRLIST.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **77 own live lines**, and its live
//! bodies are the constructor, the destructor, both `Add_Item` overloads,
//! `Remove_Item`, `Set_Selected_Style` and `Draw_Entry`. The two `*Class` names
//! it reaches are `ColorListClass` (the module) and `ListClass` (its concrete
//! base). The base is supplied by `colrliststub.h` with the shipped
//! `ControlClass`/`ListClass` members flattened to the closure the unit
//! actually reaches: the `List` vector, `TextFlags`, `Tabs`, the line height
//! and the selected/top indices. The up/down/slider gadgets and the
//! font-derived line height are display state the unit never observes; the
//! line height is taken as an input instead.
//!
//! **The constants are the whole risk.** `Draw_Entry` prints unselected entries
//! in `Colors[index]`; the five `SelectStyleType` branches (0..4,
//! `COLRLIST.H:50-56`) spell `TPF_6PT_GRAD` = `0x0006` and
//! `TPF_BRIGHT_COLOR` = `0x2000` (`DEFINES.H:2860,2874`); the box and bar
//! rectangles are `width-2`/`LineHeight-2` (`width-1`/`LineHeight-1` for the
//! gradient bar and the inverted fill); the inverted style fills with
//! `Colors[index]->Color` rather than the selected style colour. The
//! differential harness pins every one on both sides.
//!
//! The display closure is not this unit's arithmetic: `Conquer_Clip_Text_Print`
//! and `LogicPage`'s `Draw_Rect`/`Fill_Rect` are routed onto the recorders
//! below so the harness observes the shipped arguments without a screen.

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

use std::ffi::c_char;
use std::sync::atomic::{AtomicI32, Ordering};

/// The five `SelectStyleType` enumerators (`COLRLIST.H:50-56`).
pub const SELECT_NORMAL: u32 = 0;
pub const SELECT_HIGHLIGHT: u32 = 1;
pub const SELECT_BOX: u32 = 2;
pub const SELECT_BAR: u32 = 3;
pub const SELECT_INVERT: u32 = 4;

/// `TPF_6PT_GRAD` = `0x0006`, `TPF_BRIGHT_COLOR` = `0x2000`
/// (`DEFINES.H:2860,2874`).
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_BRIGHT_COLOR: u16 = 0x2000;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/colrlist/colrliststub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub PrintCalls: i32,
    pub PrintX: [i32; 8],
    pub PrintY: [i32; 8],
    pub PrintText: [i32; 8],
    pub PrintLength: [i32; 8],
    pub PrintFore: [i32; 8],
    pub PrintBack: [i32; 8],
    pub PrintFlags: [i32; 8],
    pub PrintWidth: [i32; 8],

    pub DrawRectCalls: i32,
    pub DrawRectX1: [i32; 4],
    pub DrawRectY1: [i32; 4],
    pub DrawRectX2: [i32; 4],
    pub DrawRectY2: [i32; 4],
    pub DrawRectColor: [i32; 4],

    pub FillRectCalls: i32,
    pub FillRectX1: [i32; 4],
    pub FillRectY1: [i32; 4],
    pub FillRectX2: [i32; 4],
    pub FillRectY2: [i32; 4],
    pub FillRectColor: [i32; 4],

    pub TextStringCalls: i32,
    pub TextStringArg: [i32; 8],
    pub TextStringFirst: [i32; 8],
    pub TextStringLength: [i32; 8],
}

static mut RECORD: DrawRecord = DrawRecord {
    PrintCalls: 0,
    PrintX: [0; 8],
    PrintY: [0; 8],
    PrintText: [0; 8],
    PrintLength: [0; 8],
    PrintFore: [0; 8],
    PrintBack: [0; 8],
    PrintFlags: [0; 8],
    PrintWidth: [0; 8],
    DrawRectCalls: 0,
    DrawRectX1: [0; 4],
    DrawRectY1: [0; 4],
    DrawRectX2: [0; 4],
    DrawRectY2: [0; 4],
    DrawRectColor: [0; 4],
    FillRectCalls: 0,
    FillRectX1: [0; 4],
    FillRectY1: [0; 4],
    FillRectX2: [0; 4],
    FillRectY2: [0; 4],
    FillRectColor: [0; 4],
    TextStringCalls: 0,
    TextStringArg: [0; 8],
    TextStringFirst: [0; 8],
    TextStringLength: [0; 8],
};

/// The font-derived line height (`LIST.CPP:107`), an input to the constructor.
static LINE_HEIGHT: AtomicI32 = AtomicI32::new(10);

/// `LIST.CPP:107-108`'s font-derived line height, supplied by the harness.
pub fn set_line_height(height: i32) {
    LINE_HEIGHT.store(height, Ordering::Relaxed);
}

pub fn line_height() -> i32 {
    LINE_HEIGHT.load(Ordering::Relaxed)
}

/// The display surface pointer the module paints through; only its identity is
/// used, so the crate owns one value.
pub fn logic_page() -> *mut generated::GraphicViewPortClass {
    static mut PAGE: generated::GraphicViewPortClass = generated::GraphicViewPortClass {};
    &raw mut PAGE
}

/// `Conquer_Clip_Text_Print`, recorded (`FUNCTION.H:597`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn print_text(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut generated::RemapControlType,
    back: u32,
    flag: u16,
    width: i32,
    tabs: *const i32,
) {
    unsafe {
        let _ = tabs;
        let i = RECORD.PrintCalls;
        if i < 8 {
            RECORD.PrintX[i as usize] = x as i32;
            RECORD.PrintY[i as usize] = y as i32;
            let mut first = -1;
            let mut length = 0;
            if !text.is_null() {
                first = *text as u8 as i32;
                while *text.add(length as usize) != 0 {
                    length += 1;
                }
            }
            RECORD.PrintText[i as usize] = first;
            RECORD.PrintLength[i as usize] = length;
            RECORD.PrintFore[i as usize] = if fore.is_null() {
                -1
            } else {
                (*fore).Color as i32
            };
            RECORD.PrintBack[i as usize] = back as i32;
            RECORD.PrintFlags[i as usize] = flag as i32;
            RECORD.PrintWidth[i as usize] = width;
        }
        RECORD.PrintCalls += 1;
    }
}

/// `LogicPage->Draw_Rect` (`WIN32LIB/GBUFFER.H:298`), recorded.
pub fn draw_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = RECORD.DrawRectCalls;
        if i < 4 {
            RECORD.DrawRectX1[i as usize] = sx;
            RECORD.DrawRectY1[i as usize] = sy;
            RECORD.DrawRectX2[i as usize] = dx;
            RECORD.DrawRectY2[i as usize] = dy;
            RECORD.DrawRectColor[i as usize] = color as i32;
        }
        RECORD.DrawRectCalls += 1;
    }
}

/// `LogicPage->Fill_Rect` (`WIN32LIB/GBUFFER.H:299`), recorded.
pub fn fill_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = RECORD.FillRectCalls;
        if i < 4 {
            RECORD.FillRectX1[i as usize] = sx;
            RECORD.FillRectY1[i as usize] = sy;
            RECORD.FillRectX2[i as usize] = dx;
            RECORD.FillRectY2[i as usize] = dy;
            RECORD.FillRectColor[i as usize] = color as i32;
        }
        RECORD.FillRectCalls += 1;
    }
}

/// `INLINE.H:921`'s text-resource lookup, supplied as a stable per-call buffer
/// with the same `item<N>` contents as the C++ recorder.
pub fn text_string(value: i32) -> *const c_char {
    static mut BUFFERS: [[u8; 16]; 32] = [[0; 16]; 32];
    static mut NEXT: usize = 0;
    unsafe {
        let index = NEXT % 32;
        NEXT += 1;
        let buffer = &raw mut BUFFERS[index];
        let mut length = 0usize;
        for byte in b"item" {
            (*buffer)[length] = *byte;
            length += 1;
        }
        let original = value;
        let mut value = value;
        if value < 0 {
            (*buffer)[length] = b'-';
            length += 1;
            value = -value;
        }
        let mut digits = [0u8; 10];
        let mut count = 0usize;
        loop {
            digits[count] = b'0' + (value % 10) as u8;
            count += 1;
            value /= 10;
            if value == 0 || count == 10 {
                break;
            }
        }
        while count > 0 {
            count -= 1;
            (*buffer)[length] = digits[count];
            length += 1;
        }
        (*buffer)[length] = 0;

        let i = RECORD.TextStringCalls;
        if i < 8 {
            RECORD.TextStringArg[i as usize] = original;
            RECORD.TextStringFirst[i as usize] = (*buffer)[0] as i32;
            RECORD.TextStringLength[i as usize] = length as i32;
        }
        RECORD.TextStringCalls += 1;
        (*buffer).as_ptr() as *const c_char
    }
}

/// A colour list box: the shipped constructor state and the shipped methods.
pub struct ColorList {
    raw: generated::ColorListClass,
}

impl ColorList {
    /// `ColorListClass(int id, int x, int y, int w, int h, TextPrintType flags,
    /// void const * up, void const * down)` (`COLRLIST.CPP:63-69`).
    pub fn new(id: i32, x: i32, y: i32, w: i32, h: i32, flags: u16) -> Self {
        let mut raw: generated::ColorListClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::ColorListClass::construct(
                &mut raw,
                id,
                x,
                y,
                w,
                h,
                flags,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
        Self { raw }
    }

    /// `~ColorListClass` (`COLRLIST.CPP:87-91`): `Colors.Clear(); SelectColor = 0;`
    pub fn destroy(&mut self) {
        unsafe { generated::ColorListClass::destructor(&mut self.raw) }
    }

    /// `Add_Item(char const * text, RemapControlType * color)` -- append the
    /// colour, then the base item (`COLRLIST.CPP:110-116`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn add_item(&mut self, text: *const c_char, color: *mut RemapControlType) -> i32 {
        unsafe { generated::ColorListClass::Add_Item_3(&mut self.raw, text, color) }
    }

    /// `Add_Item(int text, RemapControlType * color)` (`COLRLIST.CPP:133-139`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn add_item_int(&mut self, text: i32, color: *mut RemapControlType) -> i32 {
        unsafe { generated::ColorListClass::Add_Item_4(&mut self.raw, text, color) }
    }

    /// `Remove_Item(char const * text)` (`COLRLIST.CPP:154-162`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn remove_item(&mut self, text: *const c_char) {
        unsafe { generated::ColorListClass::Remove_Item(&mut self.raw, text) }
    }

    /// `Set_Selected_Style` (`COLRLIST.CPP:180-184`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn set_selected_style(&mut self, style: u32, color: *mut RemapControlType) {
        unsafe { generated::ColorListClass::Set_Selected_Style(&mut self.raw, style, color) }
    }

    /// `Draw_Entry` (`COLRLIST.CPP:205-275`).
    pub fn draw_entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: bool) {
        unsafe {
            generated::ColorListClass::Draw_Entry(
                &mut self.raw,
                index,
                x,
                y,
                width,
                selected as i32,
            )
        }
    }

    pub fn item(&self, index: i32) -> *const c_char {
        unsafe {
            *generated::DynamicVectorClass_const_char_ptr_::operator_index_7(
                &raw const self.raw.List as *mut _,
                index,
            )
        }
    }

    pub fn count(&self) -> i32 {
        unsafe { generated::DynamicVectorClass_const_char_ptr_::Count(&raw const self.raw.List) }
    }

    pub fn color(&self, index: i32) -> *mut RemapControlType {
        unsafe {
            *generated::DynamicVectorClass_RemapControlType_ptr_::operator_index_7(
                &raw const self.raw.Colors as *mut _,
                index,
            )
        }
    }

    pub fn colors_count(&self) -> i32 {
        unsafe {
            generated::DynamicVectorClass_RemapControlType_ptr_::Count(&raw const self.raw.Colors)
        }
    }

    pub fn x(&self) -> i32 {
        self.raw.X
    }
    pub fn y(&self) -> i32 {
        self.raw.Y
    }
    pub fn width(&self) -> i32 {
        self.raw.Width
    }
    pub fn height(&self) -> i32 {
        self.raw.Height
    }
    pub fn flags(&self) -> u32 {
        self.raw.Flags
    }
    pub fn id(&self) -> u32 {
        self.raw.ID
    }
    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }
    pub fn text_flags(&self) -> u16 {
        self.raw.TextFlags
    }
    pub fn line_height_field(&self) -> i32 {
        self.raw.LineHeight
    }
    pub fn line_count(&self) -> i32 {
        self.raw.LineCount
    }
    pub fn selected_index(&self) -> i32 {
        self.raw.SelectedIndex
    }
    pub fn current_top_index(&self) -> i32 {
        self.raw.CurrentTopIndex
    }
    pub fn style(&self) -> u32 {
        self.raw.Style
    }
    pub fn select_color(&self) -> *mut RemapControlType {
        self.raw.SelectColor
    }
}

pub type RemapControlType = generated::RemapControlType;

/// One recorded draw pass, for the harness's comparison.
pub fn record() -> *const DrawRecord {
    &raw const RECORD
}

pub fn record_reset() {
    unsafe {
        RECORD = DrawRecord::default();
        for i in 0..8 {
            RECORD.PrintX[i] = -1;
            RECORD.PrintY[i] = -1;
            RECORD.PrintText[i] = -1;
            RECORD.PrintLength[i] = -1;
            RECORD.PrintFore[i] = -1;
            RECORD.PrintBack[i] = -1;
            RECORD.PrintFlags[i] = -1;
            RECORD.PrintWidth[i] = -1;
            RECORD.TextStringArg[i] = -1;
            RECORD.TextStringFirst[i] = -1;
            RECORD.TextStringLength[i] = -1;
        }
        for i in 0..4 {
            RECORD.DrawRectX1[i] = -1;
            RECORD.DrawRectY1[i] = -1;
            RECORD.DrawRectX2[i] = -1;
            RECORD.DrawRectY2[i] = -1;
            RECORD.DrawRectColor[i] = -1;
            RECORD.FillRectX1[i] = -1;
            RECORD.FillRectY1[i] = -1;
            RECORD.FillRectX2[i] = -1;
            RECORD.FillRectY2[i] = -1;
            RECORD.FillRectColor[i] = -1;
        }
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_colrlist_create(
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u16,
) -> *mut ColorList {
    Box::into_raw(Box::new(ColorList::new(id, x, y, w, h, flags)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_destructor(list: *mut ColorList) {
    if !list.is_null() {
        (*list).destroy();
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_destroy(list: *mut ColorList) {
    if list.is_null() {
        return;
    }
    (*list).destroy();
    drop(Box::from_raw(list));
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_add_item(
    list: *mut ColorList,
    text: *const c_char,
    color: *mut RemapControlType,
) -> i32 {
    (*list).add_item(text, color)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_add_item_int(
    list: *mut ColorList,
    text: i32,
    color: *mut RemapControlType,
) -> i32 {
    (*list).add_item_int(text, color)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_remove_item(list: *mut ColorList, text: *const c_char) {
    (*list).remove_item(text)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_set_selected_style(
    list: *mut ColorList,
    style: u32,
    color: *mut RemapControlType,
) {
    (*list).set_selected_style(style, color)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_draw_entry(
    list: *mut ColorList,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    (*list).draw_entry(index, x, y, width, selected != 0)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_x(list: *const ColorList) -> i32 {
    (*list).x()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_y(list: *const ColorList) -> i32 {
    (*list).y()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_width(list: *const ColorList) -> i32 {
    (*list).width()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_height(list: *const ColorList) -> i32 {
    (*list).height()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_flags(list: *const ColorList) -> u32 {
    (*list).flags()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_id(list: *const ColorList) -> u32 {
    (*list).id()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_to_repaint(list: *const ColorList) -> i32 {
    (*list).is_to_repaint() as i32
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_text_flags(list: *const ColorList) -> u16 {
    (*list).text_flags()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_line_height(list: *const ColorList) -> i32 {
    (*list).line_height_field()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_line_count(list: *const ColorList) -> i32 {
    (*list).line_count()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_selected_index(list: *const ColorList) -> i32 {
    (*list).selected_index()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_current_top_index(list: *const ColorList) -> i32 {
    (*list).current_top_index()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_style(list: *const ColorList) -> u32 {
    (*list).style()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_select_color(
    list: *const ColorList,
) -> *mut RemapControlType {
    (*list).select_color()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_count(list: *const ColorList) -> i32 {
    (*list).count()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_colors_count(list: *const ColorList) -> i32 {
    (*list).colors_count()
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_item(
    list: *const ColorList,
    index: i32,
) -> *const c_char {
    (*list).item(index)
}
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_get_color(
    list: *const ColorList,
    index: i32,
) -> *mut RemapControlType {
    (*list).color(index)
}

#[no_mangle]
pub extern "C" fn cnc_colrlist_set_line_height(height: i32) {
    set_line_height(height)
}

#[no_mangle]
pub extern "C" fn cnc_colrlist_record() -> *const DrawRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_colrlist_record_reset() {
    record_reset()
}

/// The colour pointer the harness passes as an entry's colour. The C++ side
/// builds the same struct in the harness; this keeps the crate's callers from
/// allocating.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_make_color(color: u8) -> *mut RemapControlType {
    let mut raw: RemapControlType = std::mem::zeroed();
    raw.Color = color;
    Box::into_raw(Box::new(raw))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_colrlist_free_color(color: *mut RemapControlType) {
    if !color.is_null() {
        drop(Box::from_raw(color));
    }
}
