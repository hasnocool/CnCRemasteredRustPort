//! `CheckListClass` from `REDALERT/CHEKLIST.CPP` / `CHEKLIST.H` -- the Red
//! Alert check-mark list box.
//!
//! `CHEKLIST.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **110 own live lines**, and the `*Class` set is `CheckListClass`
//! (the module), `ListClass` (its concrete base) and `GadgetClass` (whose
//! static `Get_Color_Scheme` the module's `Draw_Entry` reads). The base is
//! supplied by `chekliststub.h` as the shipped `ControlClass`/`ListClass`
//! members flattened to the closure the unit actually reaches: the `List`
//! vector, `TextFlags`, `Tabs`, the line height and the selected/top indices.
//! The up/down/slider gadget construction and the font-derived line height are
//! display state the unit never observes; the line height is taken as an
//! input instead.
//!
//! **The Red Alert shape differs from the Tiberian Dawn twin.** The entries
//! are `CheckObject { Text, IsChecked }` nodes (`CHEKLIST.H:44-57`), the
//! module's own header class, so `Add_Item` boxes the text and the destructor
//! walks the list deleting every node. `Check_Item` takes a `bool`,
//! `Is_Checked` returns `bool`, and `Action` toggles via
//! `Check_Item(SelectedIndex, !Is_Checked(SelectedIndex))`
//! (`CHEKLIST.CPP:295-301`). `Draw_Entry` reads `scheme->Shadow` and sets
//! `TPF_BRIGHT_COLOR`/`TPF_MEDIUM_COLOR`. The Red Alert `KeyNumType` uses the
//! plain `VK_*` values: `KN_UP` 0x26 and `KN_DOWN` 0x28 (the Tiberian Dawn
//! twin's are 0x1026/0x1028).
//!
//! The display closure is not this unit's arithmetic: `Conquer_Clip_Text_Print`,
//! `LogicPage->Fill_Rect`, `Get_Mouse_Y` and `Bound` are routed onto the
//! recorders and inputs below, so the harness observes the shipped arguments
//! without a screen.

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
    anon_0_TPF_BRIGHT_COLOR, anon_0_TPF_MEDIUM_COLOR, anon_0_TPF_USE_GRAD_PAL, anon_1_KEYBOARD,
    anon_1_LEFTPRESS, anon_1_LEFTRELEASE, CheckListClass,
    CheckListClass_CheckListClassEnum_CHECK_CHAR, CheckListClass_CheckListClassEnum_UNCHECK_CHAR,
    CheckObject, KeyNumType, KeyNumType_KN_BUTTON, KeyNumType_KN_DOWN, KeyNumType_KN_NONE,
    KeyNumType_KN_UP, RemapControlType,
};

use std::ffi::c_char;

/// `CHECK_CHAR` (`CHEKLIST.H:69`).
pub const CHECK_CHAR: u32 = 3;
/// `UNCHECK_CHAR` (`CHEKLIST.H:70`).
pub const UNCHECK_CHAR: u32 = 32;

/// `GADGET.H:100-110`'s flags this unit reaches.
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const KEYBOARD: u32 = 0x0100;

/// The Red Alert `KeyNumType` values (`WIN32LIB/KEYBOARD.H:156,158,529,551,643`).
pub const KN_NONE: u32 = 0;
pub const KN_UP: u32 = 0x26;
pub const KN_DOWN: u32 = 0x28;
pub const KN_BUTTON: u32 = 0x8000;

/// `DEFINES.H:2873-2875`'s bits `Draw_Entry` tests or sets.
pub const TPF_MEDIUM_COLOR: u32 = 0x1000;
pub const TPF_BRIGHT_COLOR: u32 = 0x2000;
pub const TPF_USE_GRAD_PAL: u32 = 0x4000;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/cheklist/chekliststub.cpp`; the harness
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

/// The font-derived line height (`LIST.CPP:122-124`), an input to the
/// constructor.
static LINE_HEIGHT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(10);

/// The scripted mouse Y (`WIN32LIB/MOUSE.H:121`), an input to the base
/// `Action`.
static MOUSE_Y: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// The colour scheme `GadgetClass::Get_Color_Scheme` returns; only `Shadow`
/// is read.
static mut SCHEME: RemapControlType = RemapControlType {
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
};

/// The font-derived line height, supplied by the harness.
pub fn set_line_height(height: i32) {
    LINE_HEIGHT.store(height, std::sync::atomic::Ordering::Relaxed);
}

pub fn line_height() -> i32 {
    LINE_HEIGHT.load(std::sync::atomic::Ordering::Relaxed)
}

/// The scripted mouse Y, supplied by the harness.
pub fn set_mouse_y(y: i32) {
    MOUSE_Y.store(y, std::sync::atomic::Ordering::Relaxed);
}

pub fn mouse_y() -> i32 {
    MOUSE_Y.load(std::sync::atomic::Ordering::Relaxed)
}

/// `GadgetClass::Get_Color_Scheme` (`GADGET.H:157-158`); the crate owns one
/// scheme and the harness writes `Shadow`.
pub fn color_scheme() -> *mut RemapControlType {
    &raw mut SCHEME
}

pub fn set_scheme_shadow(color: u8) {
    unsafe {
        SCHEME.Shadow = color;
    }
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

/// `Conquer_Clip_Text_Print`, recorded (`FUNCTION.H:597`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn print_text(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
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

/// The text-resource lookup, supplied as a stable per-call buffer with the
/// same `item<N>` contents as the C++ recorder.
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

/// The case-insensitive compare `Remove_Item`/`Set_Selected_Index` reach.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn stricmp(first: *const c_char, second: *const c_char) -> i32 {
    unsafe {
        let mut i = 0usize;
        loop {
            let a = *first.add(i);
            let b = *second.add(i);
            if a == 0 || b == 0 {
                return a as i32 - b as i32;
            }
            let mut la = a as i32;
            let mut lb = b as i32;
            if (b'A' as i32) <= la && la <= (b'Z' as i32) {
                la += (b'a' as i32) - (b'A' as i32);
            }
            if (b'A' as i32) <= lb && lb <= (b'Z' as i32) {
                lb += (b'a' as i32) - (b'A' as i32);
            }
            if la != lb {
                return la - lb;
            }
            i += 1;
        }
    }
}

/// The module's only `sprintf` call copies the item text after the two-byte
/// prefix (`CHEKLIST.CPP:345`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn sprintf(buffer: *mut c_char, text: *const c_char) -> i32 {
    unsafe {
        let mut i = 0usize;
        loop {
            let byte = *text.add(i);
            *buffer.add(i) = byte;
            if byte == 0 {
                return i as i32;
            }
            i += 1;
        }
    }
}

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
            RECORD.FillRectX1[i] = -1;
            RECORD.FillRectY1[i] = -1;
            RECORD.FillRectX2[i] = -1;
            RECORD.FillRectY2[i] = -1;
            RECORD.FillRectColor[i] = -1;
        }
    }
}

/// A check list box: the shipped constructor state and the shipped methods.
pub struct CheckList {
    raw: generated::CheckListClass,
}

impl CheckList {
    /// `CheckListClass(int id, int x, int y, int w, int h, TextPrintType
    /// flags, void const * up, void const * down)` (`CHEKLIST.CPP:64-71`).
    pub fn new(id: i32, x: i32, y: i32, w: i32, h: i32, flags: u16) -> Self {
        let mut raw: generated::CheckListClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::CheckListClass::construct(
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

    /// `~CheckListClass` (`CHEKLIST.CPP:93-100`): delete every entry.
    pub fn destroy(&mut self) {
        unsafe {
            generated::CheckListClass::destroy(&mut self.raw);
        }
    }

    /// `Add_Item(char const * text)` (`CHEKLIST.CPP:117-121`): box the text
    /// into a `CheckObject` and add it.
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn add_item(&mut self, text: *const c_char) -> i32 {
        unsafe { generated::CheckListClass::Add_Item_4(&mut self.raw, text) }
    }

    /// The header's inline `Add_Item(int text) {return ListClass::Add_Item(text);}`
    /// (`CHEKLIST.H:78`), forwarded through the text-resource lookup.
    pub fn add_item_int(&mut self, text: i32) -> i32 {
        unsafe { generated::CheckListClass::Add_Item_3(&mut self.raw, text) }
    }

    /// `Current_Item` (`CHEKLIST.CPP:123-131`): the selected entry's text.
    pub fn current_item(&self) -> *const c_char {
        unsafe { generated::CheckListClass::Current_Item(&self.raw) }
    }

    /// `Get_Item(int index)` (`CHEKLIST.CPP:151-159`).
    pub fn get_item(&self, index: i32) -> *const c_char {
        unsafe { generated::CheckListClass::Get_Item(&self.raw, index) }
    }

    /// `Remove_Item(char const * text)` (`CHEKLIST.CPP:175-186`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn remove_item(&mut self, text: *const c_char) {
        unsafe { generated::CheckListClass::Remove_Item_7(&mut self.raw, text) }
    }

    /// `Set_Selected_Index(char const * text)` (`CHEKLIST.CPP:204-216`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn set_selected_index_text(&mut self, text: *const c_char) {
        unsafe { generated::CheckListClass::Set_Selected_Index_9(&mut self.raw, text) }
    }

    /// `Check_Item(int index, bool checked)` (`CHEKLIST.CPP:236-245`).
    pub fn check_item(&mut self, index: i32, checked: bool) {
        unsafe { generated::CheckListClass::Check_Item(&mut self.raw, index, checked) }
    }

    /// `Is_Checked(int index)` (`CHEKLIST.CPP:263-274`).
    pub fn is_checked(&self, index: i32) -> bool {
        unsafe { generated::CheckListClass::Is_Checked(&self.raw, index) }
    }

    /// `Action(unsigned flags, KeyNumType &key)` (`CHEKLIST.CPP:281-304`).
    pub fn action(&mut self, flags: u32, key: &mut KeyNumType) -> i32 {
        unsafe { generated::CheckListClass::Action(&mut self.raw, flags, key) }
    }

    /// `Draw_Entry(int index, int x, int y, int width, int selected)`
    /// (`CHEKLIST.CPP:322-361`).
    pub fn draw_entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: bool) {
        unsafe {
            generated::CheckListClass::Draw_Entry(
                &mut self.raw,
                index,
                x,
                y,
                width,
                selected as i32,
            )
        }
    }

    /// `Set_Read_Only(int rdonly)` (`CHEKLIST.H:82`).
    pub fn set_read_only(&mut self, rdonly: bool) {
        unsafe { generated::CheckListClass::Set_Read_Only(&mut self.raw, rdonly as i32) }
    }

    pub fn count(&self) -> i32 {
        unsafe { generated::DynamicVectorClass_const_char_ptr_::Count(&raw const self.raw.List) }
    }

    pub fn item_at(&self, index: i32) -> *const c_char {
        unsafe {
            *generated::DynamicVectorClass_const_char_ptr_::operator_index_7(
                &raw const self.raw.List,
                index,
            )
        }
    }

    pub fn selected_index(&self) -> i32 {
        self.raw.SelectedIndex
    }

    pub fn current_top_index(&self) -> i32 {
        self.raw.CurrentTopIndex
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn line_height_field(&self) -> i32 {
        self.raw.LineHeight
    }

    pub fn line_count(&self) -> i32 {
        self.raw.LineCount
    }

    pub fn text_flags(&self) -> u16 {
        self.raw.TextFlags
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_cheklist_create(
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u16,
) -> *mut CheckList {
    Box::into_raw(Box::new(CheckList::new(id, x, y, w, h, flags)))
}

/// # Safety
/// `list` must come from `cnc_cheklist_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_destroy(list: *mut CheckList) {
    if !list.is_null() {
        drop(Box::from_raw(list));
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_destructor(list: *mut CheckList) {
    if !list.is_null() {
        (*list).destroy();
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_add_item(list: *mut CheckList, text: *const c_char) -> i32 {
    (*list).add_item(text)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_add_item_int(list: *mut CheckList, text: i32) -> i32 {
    unsafe { generated::CheckListClass::Add_Item_3(&mut (*list).raw, text) }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_get_item(
    list: *const CheckList,
    index: i32,
) -> *const c_char {
    (*list).get_item(index)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_current_item(list: *const CheckList) -> *const c_char {
    (*list).current_item()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_remove_item(list: *mut CheckList, text: *const c_char) {
    (*list).remove_item(text)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_set_selected_index_text(
    list: *mut CheckList,
    text: *const c_char,
) {
    (*list).set_selected_index_text(text)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_set_selected_index_int(list: *mut CheckList, index: i32) {
    unsafe { generated::CheckListClass::Set_Selected_Index_10(&mut (*list).raw, index) }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_check_item(list: *mut CheckList, index: i32, checked: i32) {
    (*list).check_item(index, checked != 0)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_is_checked(list: *const CheckList, index: i32) -> i32 {
    (*list).is_checked(index) as i32
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_action(
    list: *mut CheckList,
    flags: u32,
    key: *mut KeyNumType,
) -> i32 {
    (*list).action(flags, &mut *key)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_draw_entry(
    list: *mut CheckList,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    (*list).draw_entry(index, x, y, width, selected != 0)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_set_read_only(list: *mut CheckList, rdonly: i32) {
    (*list).set_read_only(rdonly != 0)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_count(list: *const CheckList) -> i32 {
    (*list).count()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_selected_index(list: *const CheckList) -> i32 {
    (*list).selected_index()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_current_top_index(list: *const CheckList) -> i32 {
    (*list).current_top_index()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_to_repaint(list: *const CheckList) -> i32 {
    (*list).is_to_repaint() as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_line_height(list: *const CheckList) -> i32 {
    (*list).line_height_field()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_line_count(list: *const CheckList) -> i32 {
    (*list).line_count()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_get_text_flags(list: *const CheckList) -> u16 {
    (*list).text_flags()
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_set_line_height(height: i32) {
    set_line_height(height)
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_set_mouse_y(y: i32) {
    set_mouse_y(y)
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_set_scheme_shadow(color: u8) {
    set_scheme_shadow(color)
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_record() -> *const DrawRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_record_reset() {
    record_reset()
}

/// The text pointer the harness passes as an entry's text. The C++ side
/// builds the same bytes in the harness; this keeps the crate's callers from
/// allocating.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cheklist_make_text(text: *const c_char) -> *mut CheckObject {
    let mut raw: CheckObject = std::mem::zeroed();
    CheckObject::construct(&mut raw, text, false);
    Box::into_raw(Box::new(raw))
}

/// # Safety
/// `object` must come from `cnc_cheklist_make_text` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_free_text(object: *mut CheckObject) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}
