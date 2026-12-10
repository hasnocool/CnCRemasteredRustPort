//! `ControlClass` from `REDALERT/CONTROL.CPP` / `CONTROL.H`.
//!
//! `CONTROL.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **41 own live lines** -- the normal and
//! copy constructors, `Action`, `Make_Peer`, `Get_ID` and `Draw_Me` -- and the
//! two `*Class` names it reaches are `ControlClass` (the module) and
//! `GadgetClass` (its base). The base is supplied by `controlstub.h` with the
//! shipped constructors, `Action`, `Draw_Me`, `Sticky_Process` and the inline
//! `Get_ID` that answers 0; its one-bit fields are full-width there because
//! this unit only reads and writes them as booleans.
//!
//! **The ordering is the whole risk.** `Action` assigns the pseudo-key
//! `ID | KN_BUTTON` **before** it notifies the peer (`CONTROL.CPP:129-143`),
//! and `Draw_Me` notifies the peer **before** it consults its own repaint gate
//! (`CONTROL.CPP:219-222`). The normal constructor chains
//! `GadgetClass(x, y, w, h, flags, sticky)` and the copy constructor copies the
//! base region, `ID` and the `Peer` link (`CONTROL.CPP:71-99`). The constants
//! are pinned: `KN_NONE` = **0**, `KN_BUTTON` = `WWKEY_BTN_BIT` = **0x8000**
//! (`KEY.H:535,649`), and the `FlagEnum` bits **1/4/0x10**
//! (`GADGET.H:102-106`).
//!
//! `GadgetClass::Peer_To_Peer` is the shipped empty base (`GADGET.H:138`); it
//! is the call this module makes through the `Peer` link, so it is recorded
//! with its arguments below, the way the differential harness observes it.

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

/// The shipped `KeyNumType` values this unit uses (`KEY.H:535,649`).
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// The `GadgetClass::FlagEnum` bits this unit names (`GADGET.H:102-106`).
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const RIGHTPRESS: u32 = 0x0010;

/// The default flag pair of `ControlClass(unsigned, int, int, int, int, ...)`
/// (`CONTROL.H:59`).
pub const DEFAULT_FLAGS: u32 = LEFTPRESS | RIGHTPRESS;

/// What the base `Peer_To_Peer` was asked to announce. The layout is identical
/// to the C++ recorder in `cpp/extracted/control/controlstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct PeerRecord {
    pub Calls: i32,
    pub Flags: [u32; 4],
    pub Key: [i32; 4],
    pub FromID: [u32; 4],
}

static mut PEER_RECORD: PeerRecord = PeerRecord {
    Calls: 0,
    Flags: [0; 4],
    Key: [0; 4],
    FromID: [0; 4],
};

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded notification can never be mistaken for a delivered zero.
pub fn reset_peer_record() {
    let mut blank = PeerRecord {
        Calls: 0,
        Flags: [0xFFFF_FFFF; 4],
        Key: [-1; 4],
        FromID: [0xFFFF_FFFF; 4],
    };
    blank.Calls = 0;
    unsafe {
        PEER_RECORD = blank;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn peer_record() -> PeerRecord {
    unsafe { PEER_RECORD }
}

pub(crate) fn rec_peer_notify(flags: u32, key: i32, from_id: u32) {
    unsafe {
        let i = PEER_RECORD.Calls;
        if (0..4).contains(&i) {
            PEER_RECORD.Flags[i as usize] = flags;
            PEER_RECORD.Key[i as usize] = key;
            PEER_RECORD.FromID[i as usize] = from_id;
        }
        PEER_RECORD.Calls += 1;
    }
}

/// `GadgetClass::StuckOn` (`GADGET.H:222`, defined `GADGET.CPP:65`).
pub fn stuck_on_is_null() -> bool {
    unsafe { generated::GadgetClass::stuck_on_get().is_null() }
}

pub fn clear_stuck_on() {
    unsafe { generated::GadgetClass::stuck_on_clear() }
}

/// A gadget peer: the shipped `GadgetClass` region the control notifies.
pub struct Peer {
    raw: generated::GadgetClass,
}

impl Peer {
    /// `GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)`.
    pub fn new(x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::GadgetClass::construct_2(&mut raw, x, y, w, h, flags, sticky as i32) };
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
    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }
    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    pub fn set_to_repaint(&mut self, flag: bool) {
        self.raw.IsToRepaint = flag as u32;
    }

    /// `GadgetClass::Draw_Me(forced)`: the shipped repaint gate.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::GadgetClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }
}

/// A control gadget: the region and ID the shipped constructors set, the peer
/// link, and the four shipped methods.
pub struct Control {
    raw: generated::ControlClass,
}

impl Control {
    /// `ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags,
    /// int sticky)` (`CONTROL.CPP:71-76`).
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::ControlClass::construct_2(&mut raw, id, x, y, w, h, flags, sticky as i32)
        };
        Self { raw }
    }

    /// `ControlClass(ControlClass const &)` (`CONTROL.CPP:94-99`).
    pub fn copy_of(&self) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::ControlClass::copy_construct(&mut raw, &self.raw) };
        Self { raw }
    }

    pub fn get_id(&self) -> u32 {
        self.raw.ID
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
    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }
    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    pub fn set_to_repaint(&mut self, flag: bool) {
        self.raw.IsToRepaint = flag as u32;
    }

    pub fn has_peer(&self) -> bool {
        !self.raw.Peer.is_null()
    }

    /// Is the shipped `GadgetClass::StuckOn` pointer this control?
    pub fn is_stuck(&self) -> bool {
        unsafe {
            generated::GadgetClass::stuck_on_get()
                == &self.raw as *const generated::ControlClass as *mut generated::GadgetClass
        }
    }

    /// `Make_Peer(GadgetClass &)` (`CONTROL.CPP:166-169`).
    pub fn make_peer(&mut self, peer: &mut Peer) {
        unsafe { self.raw.Make_Peer(&mut peer.raw) };
    }

    /// `Get_ID()` (`CONTROL.CPP:189-192`).
    pub fn id_by_virtual(&self) -> u32 {
        unsafe { self.raw.Get_ID() }
    }

    /// `Action(flags, key)` (`CONTROL.CPP:122-146`): the key comes back by
    /// value, and every peer notification is recorded.
    pub fn action(&mut self, flags: u32, key: i32) -> (bool, i32) {
        let mut k: generated::KeyNumType = key as u32;
        let ret = unsafe { self.raw.Action(flags, &raw mut k) };
        (ret != 0, k as i32)
    }

    /// `Draw_Me(forced)` (`CONTROL.CPP:217-223`): notifies the peer, then the
    /// base repaint gate.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.raw.Draw_Me(forced as i32) != 0 }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_control_create(
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
    sticky: i32,
) -> *mut Control {
    Box::into_raw(Box::new(Control::new(id, x, y, w, h, flags, sticky != 0)))
}

/// # Safety
/// `control` must come from `cnc_control_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_destroy(control: *mut Control) {
    if !control.is_null() {
        drop(Box::from_raw(control));
    }
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_copy(control: *mut Control) -> *mut Control {
    if control.is_null() {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new((*control).copy_of()))
}

/// # Safety
/// `peer` must come from `cnc_control_peer_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_peer_free(peer: *mut Peer) {
    if !peer.is_null() {
        drop(Box::from_raw(peer));
    }
}

#[no_mangle]
pub extern "C" fn cnc_control_peer_new(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
    sticky: i32,
) -> *mut Peer {
    Box::into_raw(Box::new(Peer::new(x, y, w, h, flags, sticky != 0)))
}

/// # Safety
/// `control` and `peer` must be live pointers from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_make_peer(control: *mut Control, peer: *mut Peer) {
    if !control.is_null() && !peer.is_null() {
        (*control).make_peer(&mut *peer);
    }
}

macro_rules! control_getter {
    ($name:ident, $method:ident, $ty:ty) => {
        /// # Safety
        /// `control` must be a live pointer from `cnc_control_create`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(control: *mut Control) -> $ty {
            if control.is_null() {
                return 0 as $ty;
            }
            (*control).$method()
        }
    };
}

control_getter!(cnc_control_get_id, get_id, u32);
control_getter!(cnc_control_get_x, x, i32);
control_getter!(cnc_control_get_y, y, i32);
control_getter!(cnc_control_get_width, width, i32);
control_getter!(cnc_control_get_height, height, i32);
control_getter!(cnc_control_get_flags, flags, u32);

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_get_to_repaint(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_to_repaint() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_set_to_repaint(control: *mut Control, flag: i32) {
    if !control.is_null() {
        (*control).set_to_repaint(flag != 0);
    }
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_get_is_sticky(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_sticky() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_get_is_disabled(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_disabled() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_has_peer(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).has_peer() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_is_stuck(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_stuck() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_get_id_by_virtual(control: *mut Control) -> u32 {
    if control.is_null() {
        return 0;
    }
    (*control).id_by_virtual()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`; `key_out` a
/// writable `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_action(
    control: *mut Control,
    flags: u32,
    key_in: i32,
    key_out: *mut i32,
) -> i32 {
    if control.is_null() {
        return 0;
    }
    let (ret, key) = (*control).action(flags, key_in);
    if !key_out.is_null() {
        *key_out = key;
    }
    ret as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_draw_me(control: *mut Control, forced: i32) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).draw_me(forced != 0) as i32
}

macro_rules! peer_getter {
    ($name:ident, $field:ident, $ty:ty) => {
        /// # Safety
        /// `peer` must be a live pointer from `cnc_control_peer_new`.
        #[no_mangle]
        pub unsafe extern "C" fn $name(peer: *mut Peer) -> $ty {
            if peer.is_null() {
                return 0 as $ty;
            }
            (*peer).raw.$field
        }
    };
}

peer_getter!(cnc_control_peer_get_x, X, i32);
peer_getter!(cnc_control_peer_get_y, Y, i32);
peer_getter!(cnc_control_peer_get_width, Width, i32);
peer_getter!(cnc_control_peer_get_height, Height, i32);
peer_getter!(cnc_control_peer_get_flags, Flags, u32);
peer_getter!(cnc_control_peer_get_to_repaint, IsToRepaint, u32);
peer_getter!(cnc_control_peer_get_is_sticky, IsSticky, u32);
peer_getter!(cnc_control_peer_get_is_disabled, IsDisabled, u32);

/// # Safety
/// `peer` must be a live pointer from `cnc_control_peer_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_peer_set_to_repaint(peer: *mut Peer, flag: i32) {
    if !peer.is_null() {
        (*peer).set_to_repaint(flag != 0);
    }
}

#[no_mangle]
pub extern "C" fn cnc_control_peer_record() -> *const PeerRecord {
    &raw const PEER_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_control_peer_record_reset() {
    reset_peer_record();
}

#[no_mangle]
pub extern "C" fn cnc_control_stuck_reset() {
    clear_stuck_on();
}

#[no_mangle]
pub extern "C" fn cnc_control_stuck_get() -> *mut core::ffi::c_void {
    unsafe { generated::GadgetClass::stuck_on_get() as *mut core::ffi::c_void }
}
