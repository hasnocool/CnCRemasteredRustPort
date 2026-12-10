//! `GadgetClass` from `REDALERT/GADGET.CPP` / `GADGET.H` -- the Red Alert twin
//! of the gadget system.
//!
//! `GADGET.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **258 own live lines**, and the
//! `*Class` names it reaches are `GadgetClass` (the module), its base
//! `LinkClass` and the `ControlClass` the ID scan casts to. `LinkClass` is
//! supplied by `gadgetstub.h` with the shipped `LINK.CPP` bodies verbatim and
//! its `Next`/`Prev` flattened into `GadgetClass`; `gadgetstub.cpp` is the C++
//! half of the differential harness.
//!
//! **The key values and the flag mapping are the whole risk.** This extraction
//! compiles the non-`WIN32` Red Alert headers, where `KN_LMOUSE` is
//! `VK_LBUTTON` = **0x01**, `KN_RMOUSE` = **0x02**, `KN_RLSE_BIT` = **0x800**
//! and `KN_BUTTON` = **0x8000** (`KEYBOARD.H:518-519,587-588,641-643`);
//! `Input` masks a click with `0xFF` = 255. The event bits are `LEFTPRESS` 1, `LEFTHELD` 2,
//! `LEFTRELEASE` 4, `LEFTUP` 8, `RIGHTPRESS` 16, `RIGHTHELD` 32,
//! `RIGHTRELEASE` 64, `RIGHTUP` 128 and `KEYBOARD` 256 (`GADGET.H:100-108`).
//!
//! The display and input closure is recorded, not painted: the scripted key
//! queue, the button-held mask and the mouse position are driven by
//! `set_input`/`set_mouse` on the Rust side and by `gadgetstub.cpp` on the C++
//! side, so `Input` runs its shipped routing.

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

use std::collections::VecDeque;
use std::sync::Mutex;

/// `GADGET.H:100-108`'s `FlagEnum`.
pub const LEFT_PRESS: u32 = 0x0001;
pub const LEFT_HELD: u32 = 0x0002;
pub const LEFT_RELEASE: u32 = 0x0004;
pub const LEFT_UP: u32 = 0x0008;
pub const RIGHT_PRESS: u32 = 0x0010;
pub const RIGHT_HELD: u32 = 0x0020;
pub const RIGHT_RELEASE: u32 = 0x0040;
pub const RIGHT_UP: u32 = 0x0080;
pub const KEYBOARD: u32 = 0x0100;

/// `KEYBOARD.H:518-519,587-588,641-643`.
pub const KN_LMOUSE: i32 = 0x01;
pub const KN_RMOUSE: i32 = 0x02;
pub const KN_RLSE_BIT: i32 = 0x0800;
pub const KN_BUTTON: i32 = 0x8000;
pub const INPUT_KEY_MASK: i32 = 0x00FF;

/// The shipped sticky mask (`GADGET.CPP:110-112`).
pub const STICKY_FLAGS: u32 = LEFT_PRESS | LEFT_RELEASE;

// ---------------------------------------------------------------------------
// The scripted input closure (`gadgetstub.cpp` is the C++ counterpart).
// ---------------------------------------------------------------------------

#[derive(Default)]
struct InputState {
    queue: VecDeque<i32>,
    held: u32,
    mouse_x: i32,
    mouse_y: i32,
    queue_x: i32,
    queue_y: i32,
}

static INPUT: Mutex<InputState> = Mutex::new(InputState {
    queue: VecDeque::new(),
    held: 0,
    mouse_x: 0,
    mouse_y: 0,
    queue_x: 0,
    queue_y: 0,
});

/// Queue a pending key, as `Keyboard::Check`/`Get` would report it.
pub fn push_key(key: i32) {
    INPUT.lock().unwrap().queue.push_back(key);
}

/// The live mouse position the non-click events read.
pub fn set_mouse(x: i32, y: i32) {
    let mut state = INPUT.lock().unwrap();
    state.mouse_x = x;
    state.mouse_y = y;
}

/// The queued click position the button events read.
pub fn set_mouse_queue(x: i32, y: i32) {
    let mut state = INPUT.lock().unwrap();
    state.queue_x = x;
    state.queue_y = y;
}

/// The button state `Keyboard::Down` reports (`KN_LMOUSE`/`KN_RMOUSE` bits).
pub fn set_held(left: bool, right: bool) {
    let mut state = INPUT.lock().unwrap();
    state.held = ((left as u32) * KN_LMOUSE as u32) | ((right as u32) * KN_RMOUSE as u32);
}

pub fn keyboard_check() -> i32 {
    INPUT.lock().unwrap().queue.front().copied().unwrap_or(0)
}

pub fn keyboard_get() -> i32 {
    INPUT.lock().unwrap().queue.pop_front().unwrap_or(0)
}

pub fn keyboard_down(key: i32) -> i32 {
    (INPUT.lock().unwrap().held & key as u32 != 0) as i32
}

pub fn mouse_x() -> i32 {
    INPUT.lock().unwrap().mouse_x
}

pub fn mouse_y() -> i32 {
    INPUT.lock().unwrap().mouse_y
}

pub fn mouse_queue_x() -> i32 {
    INPUT.lock().unwrap().queue_x
}

pub fn mouse_queue_y() -> i32 {
    INPUT.lock().unwrap().queue_y
}

/// Clear the scripted queue, the button mask and the mouse positions.
pub fn reset_input() {
    *INPUT.lock().unwrap() = InputState::default();
    unsafe {
        generated::cnc_gadget_stuck_set(std::ptr::null_mut());
        generated::cnc_gadget_focused_set(std::ptr::null_mut());
        generated::cnc_gadget_last_list_reset();
    }
}

/// The record of one `Input` pass, for the differential harness.
#[repr(C)]
#[derive(Clone, Copy, Default)]
#[allow(non_snake_case)]
pub struct GadgetRecord {
    pub Key: i32,
    pub StuckOn: usize,
    pub Focused: usize,
    pub LastList: usize,
}

static RECORD: Mutex<GadgetRecord> = Mutex::new(GadgetRecord {
    Key: 0,
    StuckOn: 0,
    Focused: 0,
    LastList: 0,
});

pub fn record() -> GadgetRecord {
    *RECORD.lock().unwrap()
}

pub fn reset_record() {
    *RECORD.lock().unwrap() = GadgetRecord::default();
}

fn update_record(key: i32) {
    unsafe {
        let mut record = RECORD.lock().unwrap();
        record.Key = key;
        record.StuckOn = generated::cnc_gadget_stuck() as usize;
        record.Focused = generated::cnc_gadget_focused() as usize;
        record.LastList = generated::cnc_gadget_last_list() as usize;
    }
}

// ---------------------------------------------------------------------------
// A gadget over the flattened translation.
// ---------------------------------------------------------------------------

/// A gadget: the shipped region, flags, focus and list state.
pub struct Gadget {
    raw: generated::GadgetClass,
}

impl Gadget {
    /// `GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)`
    /// from `GADGET.CPP:101-117`.
    pub fn new(x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Self {
        let mut raw: generated::GadgetClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::GadgetClass::construct_2(&mut raw, x, y, w, h, flags, sticky as i32);
        }
        Self { raw }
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

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn set_to_repaint(&mut self, on: bool) {
        self.raw.IsToRepaint = on as u32;
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    pub fn address(&self) -> usize {
        &self.raw as *const generated::GadgetClass as usize
    }

    /// `GADGET.CPP:327-341`: the click test and the base `Action` call.
    pub fn clicked_on(&mut self, key: &mut i32, flags: u32, mousex: i32, mousey: i32) -> bool {
        unsafe { self.raw.Clicked_On(key, flags, mousex, mousey) != 0 }
    }

    /// `GADGET.CPP:351-365`.
    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        unsafe { self.raw.Action(flags, key) != 0 }
    }

    /// `GADGET.CPP:383-391`.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.raw.Draw_Me(forced as i32) != 0 }
    }

    /// `GADGET.CPP:405-414`.
    pub fn draw_all(&mut self, forced: bool) {
        unsafe { self.raw.Draw_All(forced) }
    }

    /// `GADGET.CPP:427-596`: one shipped input pass over this list head.
    pub fn input(&mut self) -> i32 {
        let key = unsafe { self.raw.Input() };
        update_record(key);
        key
    }

    /// `GADGET.CPP:619-632`.
    pub fn extract_gadget(&mut self, id: u32) -> *mut () {
        unsafe { self.raw.Extract_Gadget(id) as *mut () }
    }

    pub fn enable(&mut self) {
        unsafe { self.raw.Enable() }
    }

    pub fn disable(&mut self) {
        unsafe { self.raw.Disable() }
    }

    pub fn flag_to_redraw(&mut self) {
        unsafe { self.raw.Flag_To_Redraw() }
    }

    pub fn set_focus(&mut self) {
        unsafe { self.raw.Set_Focus() }
    }

    pub fn clear_focus(&mut self) {
        unsafe { self.raw.Clear_Focus() }
    }

    pub fn has_focus(&mut self) -> bool {
        unsafe { self.raw.Has_Focus() }
    }

    pub fn is_list_to_redraw(&mut self) -> bool {
        unsafe { self.raw.Is_List_To_Redraw() != 0 }
    }

    pub fn flag_list_to_redraw(&mut self) {
        unsafe { self.raw.Flag_List_To_Redraw() }
    }

    /// `GADGET.CPP:283-287`, the `LinkClass::Remove` base call.
    pub fn remove(&mut self) -> *mut () {
        unsafe { self.raw.Remove() as *mut () }
    }

    /// Walk `Next` (the `LinkClass::Get_Next` base call).
    pub fn next(&self) -> *mut () {
        unsafe { self.raw.Get_Next() as *mut () }
    }

    /// Walk `Prev` (the `LinkClass::Get_Prev` base call).
    pub fn prev(&self) -> *mut () {
        unsafe { self.raw.Get_Prev() as *mut () }
    }

    /// The `LinkClass::Add_Tail` wiring (`LINK.CPP:338-355`): append `other`
    /// after the tail of this list. The harness uses it to build the list the
    /// shipped `Input` and `Draw_All` walk.
    pub fn append(&mut self, other: &mut Gadget) {
        let mut tail = &mut self.raw as *mut generated::GadgetClass;
        unsafe {
            while !(*tail).Next.is_null() {
                tail = (*tail).Next as *mut generated::GadgetClass;
            }
            (*tail).Next = &mut other.raw as *mut generated::GadgetClass as *mut _;
            other.raw.Prev = tail as *mut _;
            other.raw.Next = std::ptr::null_mut();
        }
    }

    /// `REDALERT/GADGET.CPP:126-144`: clear the focus and zap whichever of the
    /// three class pointers point at this gadget. cpp2rust drops the shipped
    /// destructor body, so it is spelled here.
    pub fn destroy(mut self) {
        let address = self.address();
        unsafe {
            if self.raw.Has_Focus() {
                self.raw.Clear_Focus();
            }
            if stuck() == address {
                set_stuck(0);
            }
            if last_list() == address {
                clear_last_list();
            }
            if focused() == address {
                set_focused(0);
            }
        }
    }

    /// `GADGET.CPP:901-908`: move the upper-left corner.
    pub fn set_position(&mut self, x: i32, y: i32) {
        unsafe { self.raw.Set_Position(x, y) }
    }
}

impl Default for Gadget {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, false)
    }
}

/// The stuck/focused/last-list statics, for the harness.
pub fn stuck() -> usize {
    unsafe { generated::cnc_gadget_stuck() as usize }
}

pub fn focused() -> usize {
    unsafe { generated::cnc_gadget_focused() as usize }
}

pub fn last_list() -> usize {
    unsafe { generated::cnc_gadget_last_list() as usize }
}

pub fn set_stuck(value: usize) {
    unsafe { generated::cnc_gadget_stuck_set(value as *mut _) }
}

pub fn set_focused(value: usize) {
    unsafe { generated::cnc_gadget_focused_set(value as *mut _) }
}

pub fn clear_last_list() {
    unsafe { generated::cnc_gadget_last_list_reset() }
}

/// The grey scheme's first colour (`GADGET.CPP:82`).
pub fn scheme_bright() -> u8 {
    unsafe { generated::cnc_gadget_scheme_bright() }
}

/// The flags `Input` derives from a key (`GADGET.CPP:466-497`). The harness
/// compares this against the same mapping on the C++ side.
pub fn input_flags(key: i32) -> u32 {
    unsafe { generated::cnc_gadget_input_flags(key) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_gadget_record() -> GadgetRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_record_reset() {
    reset_record()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_input_reset() {
    reset_input()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_push_key(key: i32) {
    push_key(key)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_set_mouse(x: i32, y: i32) {
    set_mouse(x, y)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_set_mouse_queue(x: i32, y: i32) {
    set_mouse_queue(x, y)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_set_held(left: i32, right: i32) {
    set_held(left != 0, right != 0)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_stuck() -> usize {
    stuck()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_focused() -> usize {
    focused()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_last_list() -> usize {
    last_list()
}

#[no_mangle]
pub extern "C" fn cnc_gadget_set_stuck(value: usize) {
    set_stuck(value)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_set_focused(value: usize) {
    set_focused(value)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_input_flags(key: i32) -> u32 {
    input_flags(key)
}

// ---------------------------------------------------------------------------
// The node ABI: the harness builds the same list on both sides.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_gadget_create(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
    sticky: i32,
) -> *mut Gadget {
    Box::into_raw(Box::new(Gadget::new(x, y, w, h, flags, sticky != 0)))
}

/// # Safety
/// `gadget` must come from `cnc_gadget_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_destroy(gadget: *mut Gadget) {
    if !gadget.is_null() {
        let node = Box::from_raw(gadget);
        (*node).destroy();
    }
}

macro_rules! gadget_getter {
    ($name:ident, $method:ident, $ty:ty) => {
        /// # Safety
        /// `gadget` must be a live pointer from `cnc_gadget_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(gadget: *mut Gadget) -> $ty {
            (*gadget).$method()
        }
    };
}

gadget_getter!(cnc_gadget_get_x, x, i32);
gadget_getter!(cnc_gadget_get_y, y, i32);
gadget_getter!(cnc_gadget_get_width, width, i32);
gadget_getter!(cnc_gadget_get_height, height, i32);
gadget_getter!(cnc_gadget_get_flags, flags, u32);
gadget_getter!(cnc_gadget_get_address, address, usize);

macro_rules! gadget_bool_getter {
    ($name:ident, $method:ident) => {
        /// # Safety
        /// `gadget` must be a live pointer from `cnc_gadget_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(gadget: *mut Gadget) -> i32 {
            (*gadget).$method() as i32
        }
    };
}

gadget_bool_getter!(cnc_gadget_get_to_repaint, is_to_repaint);
gadget_bool_getter!(cnc_gadget_get_sticky, is_sticky);
gadget_bool_getter!(cnc_gadget_get_disabled, is_disabled);

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_set_to_repaint(gadget: *mut Gadget, on: i32) {
    (*gadget).set_to_repaint(on != 0)
}

/// # Safety
/// `gadget` must be a live pointer; `key` must be a live pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_clicked_on(
    gadget: *mut Gadget,
    key: *mut i32,
    flags: u32,
    mousex: i32,
    mousey: i32,
) -> i32 {
    (*gadget).clicked_on(&mut *key, flags, mousex, mousey) as i32
}

/// # Safety
/// `gadget` and `key` must be live pointers.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_action(gadget: *mut Gadget, flags: u32, key: *mut i32) -> i32 {
    (*gadget).action(flags, &mut *key) as i32
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_draw_me(gadget: *mut Gadget, forced: i32) -> i32 {
    (*gadget).draw_me(forced != 0) as i32
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_draw_all(gadget: *mut Gadget, forced: i32) {
    (*gadget).draw_all(forced != 0)
}

/// # Safety
/// `gadget` must be a live list head from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_input(gadget: *mut Gadget) -> i32 {
    (*gadget).input()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_extract(gadget: *mut Gadget, id: u32) -> usize {
    (*gadget).extract_gadget(id) as usize
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_enable(gadget: *mut Gadget) {
    (*gadget).enable()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_disable(gadget: *mut Gadget) {
    (*gadget).disable()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_flag_to_redraw(gadget: *mut Gadget) {
    (*gadget).flag_to_redraw()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_set_focus(gadget: *mut Gadget) {
    (*gadget).set_focus()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_clear_focus(gadget: *mut Gadget) {
    (*gadget).clear_focus()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_has_focus(gadget: *mut Gadget) -> i32 {
    (*gadget).has_focus() as i32
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_is_list_to_redraw(gadget: *mut Gadget) -> i32 {
    (*gadget).is_list_to_redraw() as i32
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_flag_list_to_redraw(gadget: *mut Gadget) {
    (*gadget).flag_list_to_redraw()
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_remove(gadget: *mut Gadget) -> usize {
    (*gadget).remove() as usize
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_next(gadget: *mut Gadget) -> usize {
    (*gadget).next() as usize
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_prev(gadget: *mut Gadget) -> usize {
    (*gadget).prev() as usize
}

/// # Safety
/// `head` and `other` must be live pointers from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_append(head: *mut Gadget, other: *mut Gadget) {
    (*head).append(&mut *other)
}

#[no_mangle]
pub extern "C" fn cnc_gadget_scheme_bright() -> u32 {
    unsafe { generated::cnc_gadget_scheme_bright() as u32 }
}

/// # Safety
/// `gadget` must be a live pointer from `cnc_gadget_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gadget_set_position(gadget: *mut Gadget, x: i32, y: i32) {
    (*gadget).set_position(x, y)
}
