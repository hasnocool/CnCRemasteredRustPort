//! `CheckListClass` from `TIBERIANDAWN/CHEKLIST.CPP` / `CHEKLIST.H` -- the
//! Tiberian Dawn check-mark list box.
//!
//! `CHEKLIST.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **35 own live lines**, and its live
//! bodies are the constructor, `Check_Item`, `Is_Checked` and `Action`. The two
//! `*Class` names it reaches are `CheckListClass` (the module) and `ListClass`
//! (its concrete base). The base is supplied by `chekliststub.h` with the
//! shipped `ControlClass`/`ListClass` members flattened to the closure the unit
//! actually reaches: the `List` vector, `SelectedIndex`, the line height, and
//! the two `Action` implementations. The up/down/slider gadgets and the
//! font-derived line height are display state the unit never observes; the line
//! height is taken as an input instead.
//!
//! **The constants are the whole risk.** A list box entry is checked by
//! replacing its first byte with `CHECK_CHAR` = `'\3'` and unchecked with
//! `UNCHECK_CHAR` = `' '` (`CHEKLIST.H:66-67`); `Action` is a display-only
//! device when `IsReadOnly`, and otherwise toggles the *selected* entry on
//! `LEFTPRESS` (`CHEKLIST.CPP:136-165`). `ListClass::Action` selects by
//! `Get_Mouse_Y`, steps by `KN_UP`/`KN_DOWN` and returns the control's
//! `ID | KN_BUTTON` pseudo-key. Red Alert's twin would compile with different
//! values, which is why every one is asserted in `patch_cheklist_td_output.py`
//! and pinned here.
//!
//! The closure inputs are not this unit's arithmetic: `Get_Mouse_Y`, `Bound`
//! and the constructor's font-derived `LineHeight` are supplied through the
//! crate, and the differential harness drives both sides with the same values.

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

use std::os::raw::c_char;
use std::sync::atomic::{AtomicI32, Ordering};

/// The shipped check-mark and space characters (`CHEKLIST.H:66-67`).
pub const CHECK_CHAR: u8 = b'\x03';
pub const UNCHECK_CHAR: u8 = b' ';

/// `GADGET.H:99-108`'s `FlagEnum` values the list's action reads.
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const KEYBOARD: u32 = 0x0100;

/// The base constructor's three flags (`LIST.CPP:80`).
pub const BASE_FLAGS: u32 = LEFTPRESS | LEFTRELEASE | KEYBOARD;

/// `WIN32LIB/KEYBOARD.H:529,597,599,655`'s `KeyNumType` values.
pub const KN_NONE: u32 = 0;
pub const KN_UP: u32 = 0x1026;
pub const KN_DOWN: u32 = 0x1028;
pub const KN_BUTTON: u32 = 0x8000;

/// The line height the harness feeds the constructor's font-derived closure
/// input. It is an input, not a shipped constant; every case sets it.
pub const DEFAULT_LINE_HEIGHT: i32 = 10;

static LINE_HEIGHT: AtomicI32 = AtomicI32::new(DEFAULT_LINE_HEIGHT);
static MOUSE_Y: AtomicI32 = AtomicI32::new(0);

/// The font-derived line height the shipped constructor computes as
/// `FontHeight+FontYSpacing-1` after `Fancy_Text_Print` (`LIST.CPP:105-106`).
pub fn set_line_height(height: i32) {
    LINE_HEIGHT.store(height, Ordering::Relaxed);
}

pub fn line_height() -> i32 {
    LINE_HEIGHT.load(Ordering::Relaxed)
}

/// `WIN32LIB/MOUSE.H:121`'s `Get_Mouse_Y`.
pub fn set_mouse_y(y: i32) {
    MOUSE_Y.store(y, Ordering::Relaxed);
}

pub fn mouse_y() -> i32 {
    MOUSE_Y.load(Ordering::Relaxed)
}

/// `JSHELL.H:135`'s `Bound`, the shipped clamp; the vendor library does not
/// carry the body, so the obvious clamp is spelled here.
pub(crate) fn bound(original: i32, min: i32, max: i32) -> i32 {
    if original < min {
        min
    } else if original > max {
        max
    } else {
        original
    }
}

/// A check-mark list box: the shipped constructor state and the four shipped
/// methods.
pub struct CheckList {
    raw: generated::CheckListClass,
}

impl CheckList {
    /// `CheckListClass(int id, int x, int y, int w, int h, TextPrintType flags,
    /// void const * up, void const * down)`: the `ListClass` base initialiser
    /// plus `IsReadOnly = false` (`CHEKLIST.CPP:64-69`).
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

    /// `Check_Item`: replace the entry's first byte with the shipped check or
    /// space when the entry exists (`CHEKLIST.CPP:88-93`).
    pub fn check_item(&mut self, index: i32, checked: bool) {
        unsafe { generated::CheckListClass::Check_Item(&mut self.raw, index, checked as i32) }
    }

    /// `Is_Checked`: whether the entry's first byte is `CHECK_CHAR`
    /// (`CHEKLIST.CPP:111-117`); a null entry is not checked.
    pub fn is_checked(&self, index: i32) -> bool {
        unsafe { generated::CheckListClass::Is_Checked(&self.raw, index) != 0 }
    }

    /// `Action(flags, key)`: the read-only gate, `ListClass::Action`, then the
    /// selected-entry toggle on `LEFTPRESS` (`CHEKLIST.CPP:136-165`). The
    /// returned pair is the shipped return value and the mutated key.
    pub fn action(&mut self, flags: u32, key: u32) -> (i32, u32) {
        let mut key = key;
        let rc = unsafe { generated::CheckListClass::Action(&mut self.raw, flags, &mut key) };
        (rc, key)
    }

    /// The shipped inline `Set_Read_Only`.
    pub fn set_read_only(&mut self, read_only: bool) {
        unsafe { generated::CheckListClass::Set_Read_Only(&mut self.raw, read_only as i32) }
    }

    pub fn is_read_only(&self) -> bool {
        self.raw.IsReadOnly
    }

    /// Append an entry; the shipped `DynamicVectorClass::Add` surface.
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn add_item(&mut self, text: *const c_char) -> i32 {
        unsafe { generated::DynamicVectorClass::Add(&mut self.raw.List, text) }
    }

    pub fn item(&self, index: i32) -> *const c_char {
        unsafe { generated::DynamicVectorClass::operator_index_4(&self.raw.List, index) }
    }

    pub fn count(&self) -> i32 {
        unsafe { generated::DynamicVectorClass::Count(&self.raw.List) }
    }

    pub fn selected_index(&self) -> i32 {
        self.raw.SelectedIndex
    }

    pub fn set_selected_index(&mut self, index: i32) {
        self.raw.SelectedIndex = index;
    }

    pub fn current_top_index(&self) -> i32 {
        self.raw.CurrentTopIndex
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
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

    pub fn text_flags(&self) -> u16 {
        self.raw.TextFlags
    }

    pub fn line_height_field(&self) -> i32 {
        self.raw.LineHeight
    }

    pub fn line_count(&self) -> i32 {
        self.raw.LineCount
    }
}

impl Default for CheckList {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_cheklist_td_create(
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
) -> *mut CheckList {
    Box::into_raw(Box::new(CheckList::new(id, x, y, w, h, flags as u16)))
}

/// # Safety
/// `list` must come from `cnc_cheklist_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_destroy(list: *mut CheckList) {
    if !list.is_null() {
        drop(Box::from_raw(list));
    }
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_td_set_line_height(height: i32) {
    set_line_height(height);
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_td_get_line_height() -> i32 {
    line_height()
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_td_set_mouse_y(y: i32) {
    set_mouse_y(y);
}

#[no_mangle]
pub extern "C" fn cnc_cheklist_td_get_mouse_y() -> i32 {
    mouse_y()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_add_item(
    list: *mut CheckList,
    text: *const c_char,
) -> i32 {
    if list.is_null() {
        return -1;
    }
    (*list).add_item(text)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_item(
    list: *const CheckList,
    index: i32,
) -> *const c_char {
    if list.is_null() {
        return std::ptr::null();
    }
    (*list).item(index)
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_count(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).count()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_action(
    list: *mut CheckList,
    flags: u32,
    key: *mut u32,
) -> i32 {
    if list.is_null() {
        return 0;
    }
    let mut k = if key.is_null() { 0 } else { *key };
    let rc = generated::CheckListClass::Action(&mut (*list).raw, flags, &mut k);
    if !key.is_null() {
        *key = k;
    }
    rc
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_check_item(
    list: *mut CheckList,
    index: i32,
    checked: i32,
) {
    if !list.is_null() {
        (*list).check_item(index, checked != 0);
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_is_checked(list: *const CheckList, index: i32) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).is_checked(index) as i32
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_set_read_only(list: *mut CheckList, read_only: i32) {
    if !list.is_null() {
        (*list).set_read_only(read_only != 0);
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_read_only(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).is_read_only() as i32
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_selected_index(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).selected_index()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_set_selected_index(list: *mut CheckList, index: i32) {
    if !list.is_null() {
        (*list).set_selected_index(index);
    }
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_to_repaint(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).is_to_repaint() as i32
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_x(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).x()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_y(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).y()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_width(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).width()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_height(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).height()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_flags(list: *const CheckList) -> u32 {
    if list.is_null() {
        return 0;
    }
    (*list).flags()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_id(list: *const CheckList) -> u32 {
    if list.is_null() {
        return 0;
    }
    (*list).id()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_text_flags(list: *const CheckList) -> u32 {
    if list.is_null() {
        return 0;
    }
    (*list).text_flags() as u32
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_current_top_index(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).current_top_index()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_line_height_field(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).line_height_field()
}

/// # Safety
/// `list` must be a live pointer from `cnc_cheklist_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cheklist_td_get_line_count(list: *const CheckList) -> i32 {
    if list.is_null() {
        return 0;
    }
    (*list).line_count()
}
