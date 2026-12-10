//! `DropListClass` from `REDALERT/DROP.CPP` / `DROP.H` -- the Red Alert drop-down
//! list box.
//!
//! `DROP.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: **145 own live lines** -- the constructor, `Zap`,
//! `Add`/`Add_Tail`/`Add_Head`, `Remove`, `Add_Item`, `Current_Item`,
//! `Current_Index`, both `Set_Selected_Index` overloads, `Clear_Focus`,
//! `Peer_To_Peer`, `Expand`, `Collapse`, the assignment operator, the copy
//! constructor and `Set_Position`. The measured class set is
//! `['ControlClass', 'DropListClass', 'EditClass', 'LinkClass']`; the reachable
//! chain `DropListClass -> EditClass -> ControlClass -> GadgetClass ->
//! LinkClass`, plus the `ShapeButtonClass` and `ListClass` children, is supplied
//! by `dropstub.h` with every reached body transcribed from the shipped
//! sources.
//!
//! **The constants are the whole risk.** The constructor delegates
//! `EditClass(id, text, max_len, flags, x, y, w, 9*RESFACTOR, ALPHANUMERIC)`
//! (`DROP.CPP:39-41`); `RESFACTOR` is 2 under `WIN32` (`DEFINES.H:220-227`), so
//! the edit height argument is **18**, and `ALPHANUMERIC` is `ALPHA|NUMERIC|
//! MISC` = **7** (`EDIT.H:41-46`). The edit constructor stores
//! `MaxLength = max_len-1` and the drop constructor then overwrites the
//! inherited height with `FontHeight+1` after the shipped
//! `Fancy_Text_Print("", 0, 0, 0, 0, flags)` call. `Expand` positions the list
//! at `Y+9*RESFACTOR` (**+18**) and `Peer_To_Peer` answers `ID | KN_BUTTON`
//! (**0x8000**) on `LEFTRELEASE` (**0x0004**). Red Alert's twin is this file;
//! every value is re-derived here, asserted by `patch_drop_output.py` and
//! pinned by the harness.
//!
//! Display state is not this unit's arithmetic. `FontHeight`/`FontYSpacing` are
//! supplied as closure inputs and the one `Fancy_Text_Print` call is recorded,
//! so the differential harness observes the shipped arguments without a screen.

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
    include!("generated.rs");
}

use std::ffi::c_void;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicI32, Ordering};

/// `DEFINES.H:220-227`'s `WIN32` resolution factor.
pub const RESFACTOR: i32 = 2;

/// The shipped `9*RESFACTOR` (`DROP.CPP:39,49,145`).
pub const LIST_EDGE: i32 = 9 * RESFACTOR;

/// `EDIT.H:41-46`'s `ALPHANUMERIC`.
pub const ALPHANUMERIC: u32 = 7;

/// `GADGET.H:101-111`'s `LEFTRELEASE`.
pub const LEFTRELEASE: u32 = 0x0004;

/// `WIN32LIB/KEYBOARD.H:655`'s `KN_BUTTON`.
pub const KN_BUTTON: u32 = 0x8000;

/// The text buffer the safe wrapper owns. The shipped constructor records the
/// caller's pointer and `Add_Item` writes through it up to `MaxLength`.
pub const TEXT_CAPACITY: usize = 64;

// ---------------------------------------------------------------------------
// The closure inputs: the font globals and the printer recorder.
// ---------------------------------------------------------------------------

static FONT_HEIGHT: AtomicI32 = AtomicI32::new(0);
static FONT_Y_SPACING: AtomicI32 = AtomicI32::new(0);

/// The font globals the shipped `Fancy_Text_Print` would set. The harness
/// supplies them directly; the constructor reads `FontHeight` and the list base
/// reads both.
pub fn set_font(height: i32, y_spacing: i32) {
    FONT_HEIGHT.store(height, Ordering::Relaxed);
    FONT_Y_SPACING.store(y_spacing, Ordering::Relaxed);
}

pub fn font_height() -> i32 {
    FONT_HEIGHT.load(Ordering::Relaxed)
}

pub fn font_y_spacing() -> i32 {
    FONT_Y_SPACING.load(Ordering::Relaxed)
}

/// What the one display call was asked to print. The layout matches the C++
/// recorder in `dropstub.cpp`; the harness compares the fields one by one.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct PrintRecord {
    pub Calls: u32,
    pub X: u32,
    pub Y: u32,
    pub Back: u32,
    pub Flag: u32,
    pub ForeIsNull: u32,
    pub Text0: i32,
}

static mut PRINT_RECORD: PrintRecord = PrintRecord {
    Calls: 0,
    X: 0,
    Y: 0,
    Back: 0,
    Flag: 0,
    ForeIsNull: 0,
    Text0: 0,
};

pub fn reset_print_record() {
    unsafe {
        PRINT_RECORD = PrintRecord::default();
    }
}

pub fn print_record() -> PrintRecord {
    unsafe { PRINT_RECORD }
}

pub(crate) fn rec_fancy_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut c_void,
    back: u32,
    flag: u16,
) {
    unsafe {
        if PRINT_RECORD.Calls != 0 {
            PRINT_RECORD.Calls += 1;
            return;
        }
        PRINT_RECORD.Calls = 1;
        PRINT_RECORD.X = x;
        PRINT_RECORD.Y = y;
        PRINT_RECORD.Back = back;
        PRINT_RECORD.Flag = flag as u32;
        PRINT_RECORD.ForeIsNull = if fore.is_null() { 1 } else { 0 };
        PRINT_RECORD.Text0 = if text.is_null() {
            0
        } else {
            *text as u8 as i32
        };
    }
}

// ---------------------------------------------------------------------------
// The safe wrapper.
// ---------------------------------------------------------------------------

/// A drop-down list box: the shipped constructor state and methods.
pub struct DropList {
    raw: generated::DropListClass,
    text: [c_char; TEXT_CAPACITY],
}

impl DropList {
    /// `DropListClass(int id, char * text, int max_len, TextPrintType flags,
    /// int x, int y, int w, int h, void const * up, void const * down)`
    /// (`DROP.CPP:39-49`).
    #[allow(clippy::too_many_arguments)]
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn new(
        id: i32,
        text: *const c_char,
        max_len: i32,
        flags: u16,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        up: *const c_void,
        down: *const c_void,
    ) -> Box<Self> {
        assert!(max_len > 0 && max_len as usize <= TEXT_CAPACITY);
        let mut this: Box<Self> = Box::new(unsafe { std::mem::zeroed() });
        let raw = &mut this.raw as *mut generated::DropListClass;
        unsafe {
            let mut n = 0usize;
            while n + 1 < max_len as usize && *text.add(n) != 0 {
                this.text[n] = *text.add(n);
                n += 1;
            }
            this.text[n] = 0;
            generated::DropListClass::construct(
                raw,
                id,
                this.text.as_mut_ptr(),
                max_len,
                flags,
                x,
                y,
                w,
                h,
                up,
                down,
            );
        }
        this
    }

    /// The shipped copy constructor (`DROP.CPP:169-180`).
    pub fn copy_of(other: &DropList) -> Box<Self> {
        let mut this: Box<Self> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::DropListClass::copy_construct(
                &mut this.raw as *mut generated::DropListClass,
                &other.raw as *const generated::DropListClass,
            );
        }
        this
    }

    /// The shipped `operator=` (`DROP.CPP:163-167`).
    pub fn assign_from(&mut self, other: &DropList) {
        unsafe {
            generated::DropListClass::operator_assign(
                &mut self.raw as *mut generated::DropListClass,
                &other.raw as *const generated::DropListClass,
            );
        }
    }

    /// `Add_Item` (`DROP.CPP:88-93`): copy into `String`, flag the redraw and
    /// append to the list; returns the shipped `List.Count()-1`.
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn add_item(&mut self, text: *const c_char) -> i32 {
        unsafe { generated::DropListClass::Add_Item(&mut self.raw, text) }
    }

    pub fn current_item(&mut self) -> *const c_char {
        unsafe { generated::DropListClass::Current_Item(&mut self.raw) }
    }

    pub fn current_index(&mut self) -> i32 {
        unsafe { generated::DropListClass::Current_Index(&mut self.raw) }
    }

    /// `Set_Selected_Index(int)` (`DROP.CPP:100-107`).
    pub fn set_selected_index(&mut self, index: i32) {
        unsafe { generated::DropListClass::Set_Selected_Index_11(&mut self.raw, index) }
    }

    /// `Set_Selected_Index(char const *)` (`DROP.CPP:197-207`), the shipped
    /// case-insensitive `stricmp` match.
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn set_selected_index_text(&mut self, text: *const c_char) {
        unsafe { generated::DropListClass::Set_Selected_Index_12(&mut self.raw, text) }
    }

    /// `Clear_Focus` (`DROP.CPP:110-113`).
    pub fn clear_focus(&mut self) {
        unsafe { generated::DropListClass::Clear_Focus(&mut self.raw) }
    }

    /// `Peer_To_Peer(flags, key, whom)` (`DROP.CPP:116-139`). `which` selects
    /// the shipped child: 0 is `List`, 1 is `DropButton`.
    pub fn peer_to_peer(&mut self, flags: u32, key: u32, which: i32) -> (i32, u32) {
        let mut k = key;
        unsafe {
            let whom: *mut generated::ControlClass = if which == 1 {
                (&mut self.raw.DropButton) as *mut generated::ShapeButtonClass
                    as *mut generated::ControlClass
            } else {
                (&mut self.raw.List) as *mut generated::ListClass as *mut generated::ControlClass
            };
            generated::DropListClass::Peer_To_Peer(&mut self.raw, flags, &mut k, whom);
        }
        (0, k)
    }

    /// `Expand` (`DROP.CPP:141-152`).
    pub fn expand(&mut self) {
        unsafe { generated::DropListClass::Expand(&mut self.raw) }
    }

    /// `Collapse` (`DROP.CPP:155-160`).
    pub fn collapse(&mut self) {
        unsafe { generated::DropListClass::Collapse(&mut self.raw) }
    }

    /// `Set_Position` (`DROP.CPP:191-195`).
    pub fn set_position(&mut self, x: i32, y: i32) {
        unsafe { generated::DropListClass::Set_Position(&mut self.raw, x, y) }
    }

    /// `Zap` (`DROP.CPP:53-58`).
    pub fn zap(&mut self) {
        unsafe { generated::DropListClass::Zap(&mut self.raw) }
    }

    /// `Add` (`DROP.CPP:60-64`).
    pub fn add(&mut self, node: &mut LinkNode) {
        unsafe {
            generated::DropListClass::Add(
                &mut self.raw,
                &mut node.raw as *mut generated::LinkClass,
            );
        }
    }

    /// `Add_Tail` (`DROP.CPP:66-70`).
    pub fn add_tail(&mut self, node: &mut LinkNode) {
        unsafe {
            generated::DropListClass::Add_Tail(
                &mut self.raw,
                &mut node.raw as *mut generated::LinkClass,
            );
        }
    }

    /// `Add_Head` (`DROP.CPP:72-76`).
    pub fn add_head(&mut self, node: &mut LinkNode) {
        unsafe {
            generated::DropListClass::Add_Head(
                &mut self.raw,
                &mut node.raw as *mut generated::LinkClass,
            );
        }
    }

    /// `Remove` (`DROP.CPP:78-84`).
    pub fn remove(&mut self) {
        unsafe {
            generated::DropListClass::Remove(&mut self.raw);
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

    pub fn max_length(&self) -> i32 {
        self.raw.MaxLength
    }

    pub fn length(&self) -> i32 {
        self.raw.Length
    }

    /// The shipped `String` pointer. After a copy construction or assignment
    /// it is the source object's buffer, exactly as the shipped shallow copy
    /// leaves it.
    pub fn text(&self) -> *const c_char {
        self.raw.String
    }

    pub fn is_dropped(&self) -> bool {
        self.raw.IsDropped != 0
    }

    pub fn list_height(&self) -> i32 {
        self.raw.ListHeight
    }

    pub fn button_x(&self) -> i32 {
        self.raw.DropButton.X
    }

    pub fn button_y(&self) -> i32 {
        self.raw.DropButton.Y
    }

    pub fn button_width(&self) -> i32 {
        self.raw.DropButton.Width
    }

    pub fn button_height(&self) -> i32 {
        self.raw.DropButton.Height
    }

    pub fn button_flags(&self) -> u32 {
        self.raw.DropButton.Flags
    }

    pub fn list_x(&self) -> i32 {
        self.raw.List.X
    }

    pub fn list_y(&self) -> i32 {
        self.raw.List.Y
    }

    pub fn list_width(&self) -> i32 {
        self.raw.List.Width
    }

    pub fn list_height_field(&self) -> i32 {
        self.raw.List.Height
    }

    pub fn list_line_height(&self) -> i32 {
        self.raw.List.LineHeight
    }

    pub fn list_line_count(&self) -> i32 {
        self.raw.List.LineCount
    }

    pub fn list_is_scroll_active(&self) -> bool {
        self.raw.List.IsScrollActive != 0
    }

    pub fn list_selected_index(&self) -> i32 {
        self.raw.List.SelectedIndex
    }

    pub fn list_current_top(&self) -> i32 {
        self.raw.List.CurrentTopIndex
    }

    pub fn list_count(&self) -> i32 {
        unsafe { generated::DropListClass::Count(&self.raw) }
    }

    pub fn list_item(&self, index: i32) -> *const c_char {
        unsafe { generated::DropListClass::Get_Item(&self.raw, index) }
    }

    /// The shipped peers: bit 0 = `List.Peer` is this drop, bit 1 =
    /// `DropButton.Peer` is this drop, bit 2/3 = the list's active scroll
    /// gadgets are peers of the list.
    pub fn peer_flags(&self) -> u32 {
        let this = &self.raw as *const generated::DropListClass as *mut generated::GadgetClass;
        let mut bits = 0;
        if self.raw.List.Peer == this {
            bits |= 1;
        }
        if self.raw.DropButton.Peer == this {
            bits |= 2;
        }
        if self.raw.List.IsScrollActive != 0 {
            if self.raw.List.UpGadget.Peer
                == (&self.raw.List as *const generated::ListClass as *mut generated::GadgetClass)
            {
                bits |= 4;
            }
            if self.raw.List.DownGadget.Peer
                == (&self.raw.List as *const generated::ListClass as *mut generated::GadgetClass)
            {
                bits |= 8;
            }
            if self.raw.List.ScrollGadget.Peer
                == (&self.raw.List as *const generated::ListClass as *mut generated::GadgetClass)
            {
                bits |= 16;
            }
        }
        bits
    }

    /// The link-splice state relative to this object, so the harness can
    /// compare two differently-addressed layouts: bit 0/1 = `Next`/`Prev` null,
    /// 2/3 = `Next`/`Prev` is the list, 4/5 = `Next`/`Prev` is the button,
    /// 6/7 = the list's `Next`/`Prev` null, 8 = the list's `Prev` is the drop,
    /// 9 = the list's `Next` is the drop.
    pub fn link_flags(&self) -> u32 {
        let d = &self.raw as *const generated::DropListClass as *const generated::LinkClass;
        let l = &self.raw.List as *const generated::ListClass as *const generated::LinkClass;
        let b = &self.raw.DropButton as *const generated::ShapeButtonClass
            as *const generated::LinkClass;
        let mut bits = 0;
        if self.raw.Next.is_null() {
            bits |= 1;
        }
        if self.raw.Prev.is_null() {
            bits |= 2;
        }
        if std::ptr::eq(self.raw.Next, l) {
            bits |= 4;
        }
        if std::ptr::eq(self.raw.Prev, l) {
            bits |= 8;
        }
        if std::ptr::eq(self.raw.Next, b) {
            bits |= 16;
        }
        if std::ptr::eq(self.raw.Prev, b) {
            bits |= 32;
        }
        if self.raw.List.Next.is_null() {
            bits |= 64;
        }
        if self.raw.List.Prev.is_null() {
            bits |= 128;
        }
        if std::ptr::eq(self.raw.List.Prev, d) {
            bits |= 256;
        }
        if std::ptr::eq(self.raw.List.Next, d) {
            bits |= 512;
        }
        bits
    }
}

/// A bare intrusive-link node, so the harness can exercise the shipped
/// `Add`/`Add_Tail`/`Add_Head` splice without a C++/Rust shared object.
pub struct LinkNode {
    raw: generated::LinkClass,
}

impl LinkNode {
    pub fn new() -> Box<Self> {
        Box::new(unsafe { std::mem::zeroed() })
    }

    /// bit 0/1 = `Next`/`Prev` null, 2 = `Next` is the drop, 3 = `Prev` is
    /// the drop.
    pub fn flags(&self, drop: &DropList) -> u32 {
        let d = &drop.raw as *const generated::DropListClass as *const generated::LinkClass;
        let mut bits = 0;
        if self.raw.Next.is_null() {
            bits |= 1;
        }
        if self.raw.Prev.is_null() {
            bits |= 2;
        }
        if std::ptr::eq(self.raw.Next, d) {
            bits |= 4;
        }
        if std::ptr::eq(self.raw.Prev, d) {
            bits |= 8;
        }
        bits
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ half of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_drop_set_font(height: i32, y_spacing: i32) {
    set_font(height, y_spacing);
}

#[no_mangle]
pub extern "C" fn cnc_drop_get_font_height() -> i32 {
    font_height()
}

#[no_mangle]
pub extern "C" fn cnc_drop_get_font_y_spacing() -> i32 {
    font_y_spacing()
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_reset() {
    reset_print_record();
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_calls() -> u32 {
    print_record().Calls
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_x() -> u32 {
    print_record().X
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_y() -> u32 {
    print_record().Y
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_back() -> u32 {
    print_record().Back
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_flag() -> u32 {
    print_record().Flag
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_fore_is_null() -> u32 {
    print_record().ForeIsNull
}

#[no_mangle]
pub extern "C" fn cnc_drop_print_text0() -> i32 {
    print_record().Text0
}

/// # Safety
/// `text` must be a NUL-terminated string of at most `max_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_create(
    id: i32,
    text: *const c_char,
    max_len: i32,
    flags: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    up: *const c_void,
    down: *const c_void,
) -> *mut DropList {
    Box::into_raw(DropList::new(
        id, text, max_len, flags, x, y, w, h, up, down,
    ))
}

/// # Safety
/// `drop` must come from `cnc_drop_create`/`cnc_drop_copy_of` and not be used
/// after this call.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_destroy(drop: *mut DropList) {
    if !drop.is_null() {
        std::mem::drop(Box::from_raw(drop));
    }
}

/// # Safety
/// `src` must be a live drop and the result must be destroyed.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_copy_of(src: *const DropList) -> *mut DropList {
    if src.is_null() {
        return std::ptr::null_mut();
    }
    Box::into_raw(DropList::copy_of(&*src))
}

/// # Safety
/// Both pointers must be live drops.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_assign(dst: *mut DropList, src: *const DropList) {
    if !dst.is_null() && !src.is_null() {
        (*dst).assign_from(&*src);
    }
}

macro_rules! getter {
    ($name:ident, $ty:ty, $method:ident) => {
        /// # Safety
        /// `drop` must be a live drop.
        #[no_mangle]
        pub unsafe extern "C" fn $name(drop: *const DropList) -> $ty {
            if drop.is_null() {
                return 0 as $ty;
            }
            (*drop).$method()
        }
    };
}

getter!(cnc_drop_get_x, i32, x);
getter!(cnc_drop_get_y, i32, y);
getter!(cnc_drop_get_width, i32, width);
getter!(cnc_drop_get_height, i32, height);
getter!(cnc_drop_get_flags, u32, flags);
getter!(cnc_drop_get_id, u32, id);
getter!(cnc_drop_get_text_flags, u16, text_flags);
getter!(cnc_drop_get_max_length, i32, max_length);
getter!(cnc_drop_get_length, i32, length);
getter!(cnc_drop_get_list_height, i32, list_height);
getter!(cnc_drop_get_button_x, i32, button_x);
getter!(cnc_drop_get_button_y, i32, button_y);
getter!(cnc_drop_get_button_width, i32, button_width);
getter!(cnc_drop_get_button_height, i32, button_height);
getter!(cnc_drop_get_button_flags, u32, button_flags);
getter!(cnc_drop_get_list_x, i32, list_x);
getter!(cnc_drop_get_list_y, i32, list_y);
getter!(cnc_drop_get_list_width, i32, list_width);
getter!(cnc_drop_get_list_height_field, i32, list_height_field);
getter!(cnc_drop_get_list_line_height, i32, list_line_height);
getter!(cnc_drop_get_list_line_count, i32, list_line_count);
getter!(cnc_drop_get_list_selected, i32, list_selected_index);
getter!(cnc_drop_get_list_top, i32, list_current_top);
getter!(cnc_drop_get_list_count, i32, list_count);

macro_rules! bool_getter {
    ($name:ident, $method:ident) => {
        /// # Safety
        /// `drop` must be a live drop.
        #[no_mangle]
        pub unsafe extern "C" fn $name(drop: *const DropList) -> i32 {
            if drop.is_null() {
                return 0;
            }
            (*drop).$method() as i32
        }
    };
}

bool_getter!(cnc_drop_get_to_repaint, is_to_repaint);
bool_getter!(cnc_drop_get_is_dropped, is_dropped);
bool_getter!(cnc_drop_get_scroll_active, list_is_scroll_active);

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_get_text(drop: *const DropList) -> *const c_char {
    if drop.is_null() {
        return std::ptr::null();
    }
    (*drop).text()
}

/// # Safety
/// `drop` must be a live drop; the result is borrowed from it.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_get_item(drop: *const DropList, index: i32) -> *const c_char {
    if drop.is_null() {
        return std::ptr::null();
    }
    (*drop).list_item(index)
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_current_item(drop: *mut DropList) -> *const c_char {
    if drop.is_null() {
        return std::ptr::null();
    }
    (*drop).current_item()
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_current_index(drop: *mut DropList) -> i32 {
    if drop.is_null() {
        return 0;
    }
    (*drop).current_index()
}

/// # Safety
/// `drop` must be a live drop; `text` a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_add_item(drop: *mut DropList, text: *const c_char) -> i32 {
    if drop.is_null() {
        return -1;
    }
    (*drop).add_item(text)
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_set_selected(drop: *mut DropList, index: i32) {
    if !drop.is_null() {
        (*drop).set_selected_index(index);
    }
}

/// # Safety
/// `drop` must be a live drop; `text` a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_set_selected_text(drop: *mut DropList, text: *const c_char) {
    if !drop.is_null() {
        (*drop).set_selected_index_text(text);
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_clear_focus(drop: *mut DropList) {
    if !drop.is_null() {
        (*drop).clear_focus();
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_expand(drop: *mut DropList) {
    if !drop.is_null() {
        (*drop).expand();
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_collapse(drop: *mut DropList) {
    if !drop.is_null() {
        (*drop).collapse();
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_set_position(drop: *mut DropList, x: i32, y: i32) {
    if !drop.is_null() {
        (*drop).set_position(x, y);
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_zap(drop: *mut DropList) {
    if !drop.is_null() {
        (*drop).zap();
    }
}

/// # Safety
/// `drop` must be a live drop and `node` a live node.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_add(drop: *mut DropList, node: *mut LinkNode) {
    if !drop.is_null() && !node.is_null() {
        (*drop).add(&mut *node);
    }
}

/// # Safety
/// `drop` must be a live drop and `node` a live node.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_add_tail(drop: *mut DropList, node: *mut LinkNode) {
    if !drop.is_null() && !node.is_null() {
        (*drop).add_tail(&mut *node);
    }
}

/// # Safety
/// `drop` must be a live drop and `node` a live node.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_add_head(drop: *mut DropList, node: *mut LinkNode) {
    if !drop.is_null() && !node.is_null() {
        (*drop).add_head(&mut *node);
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_remove(drop: *mut DropList) {
    if !drop.is_null() {
        (*drop).remove();
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_peer_to_peer(
    drop: *mut DropList,
    which: i32,
    flags: u32,
    key: *mut u32,
) {
    if drop.is_null() {
        return;
    }
    let mut k = if key.is_null() { 0 } else { *key };
    let (_, out) = (*drop).peer_to_peer(flags, k, which);
    if !key.is_null() {
        k = out;
        *key = k;
    }
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_peer_flags(drop: *const DropList) -> u32 {
    if drop.is_null() {
        return 0;
    }
    (*drop).peer_flags()
}

/// # Safety
/// `drop` must be a live drop.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_link_flags(drop: *const DropList) -> u32 {
    if drop.is_null() {
        return 0;
    }
    (*drop).link_flags()
}

#[no_mangle]
pub extern "C" fn cnc_drop_node_new() -> *mut LinkNode {
    Box::into_raw(LinkNode::new())
}

/// # Safety
/// `node` must come from `cnc_drop_node_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_node_free(node: *mut LinkNode) {
    if !node.is_null() {
        drop(Box::from_raw(node));
    }
}

/// # Safety
/// `node` and `drop` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_drop_node_flags(node: *const LinkNode, drop: *const DropList) -> u32 {
    if node.is_null() || drop.is_null() {
        return 0;
    }
    (*node).flags(&*drop)
}
