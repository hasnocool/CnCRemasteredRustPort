//! `ControlClass` from `TIBERIANDAWN/CONTROL.CPP` / `CONTROL.H` -- the
//! Tiberian Dawn twin.
//!
//! `CONTROL.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **35 own live lines** -- the
//! constructor, `Action`, `Make_Peer`, `Get_ID` and `Draw_Me` -- and the two
//! `*Class` names it reaches are `ControlClass` (the module) and its base
//! `GadgetClass`. The base is supplied by `controlstub.h` de-virtualised the
//! way `checkboxstub.h` does the sibling checkbox: the shipped constructor,
//! `Action`, `Draw_Me`, `Sticky_Process` and `Get_ID`, plus the recorded
//! `Peer_To_Peer` body and the shipped `StuckOn` static in
//! `controlstub.cpp`.
//!
//! **The flags, the pseudo-key and the notification order are the whole
//! risk.** `LEFTPRESS` is **1**, `LEFTRELEASE` **4**, `RIGHTPRESS` **16**
//! (`GADGET.H:100-104`); `KN_NONE` is **0** and `KN_BUTTON` is
//! `WWKEY_BTN_BIT` = **0x8000** (`WIN32LIB/KEYBOARD.H:530,655`). The
//! constructor's default flags are `LEFTPRESS|RIGHTPRESS` and the sticky
//! mask is `LEFTPRESS|LEFTRELEASE`. `Action` notifies its peer **before** it
//! writes the key (`CONTROL.CPP:106` then `:108-116`), so the peer sees the
//! incoming key; the harness pins that order on both sides.
//!
//! `Draw_Me` is two members: the optional peer redraw and the
//! `GadgetClass::Draw_Me` flag gate. No paint is performed here.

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

pub use generated::CNC_Control_PeerRecord;

/// `GADGET.H:100-104`'s `FlagEnum`, the three bits this unit names.
pub const LEFT_PRESS: u32 = 0x0001;
pub const LEFT_RELEASE: u32 = 0x0004;
pub const RIGHT_PRESS: u32 = 0x0010;

/// `WIN32LIB/KEYBOARD.H:530,655`'s `KN_NONE` and `KN_BUTTON`.
pub const KN_NONE: i32 = 0;
pub const KN_BUTTON: i32 = 0x8000;

/// `CONTROL.H:54`'s default constructor flags: `LEFTPRESS|RIGHTPRESS`.
pub const CONTROL_DEFAULT_FLAGS: u32 = LEFT_PRESS | RIGHT_PRESS;

/// `GADGET.CPP:110-112`'s sticky mask, `LEFTPRESS|LEFTRELEASE`.
pub const STICKY_FLAGS: u32 = LEFT_PRESS | LEFT_RELEASE;

/// A plain gadget, the object a control can link as its peer.
pub struct Gadget {
    raw: generated::GadgetClass,
}

impl Gadget {
    /// `GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)`
    /// from `GADGET.CPP:101-117`.
    pub fn new(x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::GadgetClass::construct(&mut raw, x, y, w, h, flags, sticky as i32);
        }
        Self { raw }
    }

    /// `GadgetClass::Draw_Me(forced)`: the flag gate (`GADGET.CPP:383-391`).
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::GadgetClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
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

    pub fn set_to_repaint(&mut self, flag: bool) {
        self.raw.IsToRepaint = flag as u32;
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    /// The address the `Peer` link stores, for the harness pointer comparison.
    pub fn address(&self) -> usize {
        &self.raw as *const generated::GadgetClass as usize
    }
}

impl Default for Gadget {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, false)
    }
}

/// A control: the ID, the peer link and the four shipped methods, over the
/// flattened `GadgetClass` prefix.
pub struct Control {
    raw: generated::ControlClass,
}

impl Control {
    /// `ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags,
    /// int sticky) : GadgetClass(x, y, w, h, flags, sticky)` from
    /// `CONTROL.CPP:70-74`: the base state and the sticky mask, then `ID` and
    /// a null `Peer`.
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::ControlClass::construct(&mut raw, id, x, y, w, h, flags, sticky as i32);
        }
        Self { raw }
    }

    /// The shipped header defaults: `LEFTPRESS|RIGHTPRESS`, not sticky.
    pub fn with_defaults(id: u32, x: i32, y: i32, w: i32, h: i32) -> Self {
        Self::new(id, x, y, w, h, CONTROL_DEFAULT_FLAGS, false)
    }

    /// `Draw_Me(forced)`: redraw the peer if one is linked, then the base
    /// flag gate (`CONTROL.CPP:193-199`).
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::ControlClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `Action(flags, key)`: notify the peer with the incoming key, then set
    /// the pseudo-key and run the base action (`CONTROL.CPP:99-122`).
    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        unsafe { generated::ControlClass::Action(&mut self.raw, flags, key as *mut i32) != 0 }
    }

    /// `Make_Peer(GadgetClass &)`: link a peer (`CONTROL.CPP:142-145`).
    pub fn make_peer(&mut self, peer: &mut Gadget) {
        self.raw.Peer = &raw mut peer.raw;
    }

    /// The pointer form of `Make_Peer`, for the C ABI boundary.
    ///
    /// # Safety
    /// `peer` must point at a live `Gadget`.
    pub unsafe fn make_peer_ptr(&mut self, peer: *mut Gadget) {
        if !peer.is_null() {
            self.raw.Peer = &raw mut (*peer).raw;
        }
    }

    /// The `Peer` link, as an address (`0` when unlinked).
    pub fn peer_address(&self) -> usize {
        self.raw.Peer as usize
    }

    /// `Get_ID()`: the ID this control returns in its pseudo-key.
    pub fn id(&self) -> u32 {
        unsafe { generated::ControlClass::Get_ID(&self.raw) }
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

    pub fn set_to_repaint(&mut self, flag: bool) {
        self.raw.IsToRepaint = flag as u32;
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }
}

impl Default for Control {
    fn default() -> Self {
        Self::with_defaults(0, 0, 0, 0, 0)
    }
}

/// Clear the shipped `GadgetClass::StuckOn` static (`GADGET.CPP:64`).
pub fn reset_stuck() {
    unsafe { generated::cnc_control_stuck_reset() }
}

/// Is the shipped sticky pointer set?
pub fn stuck_is_set() -> bool {
    unsafe { !generated::cnc_control_stuck_get().is_null() }
}

/// Clear the peer notification recorder.
pub fn reset_peer_record() {
    unsafe { generated::cnc_control_peer_reset() }
}

/// A copy of the peer notification recorder.
pub fn peer_record() -> CNC_Control_PeerRecord {
    unsafe { *generated::cnc_control_peer_get() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_control_td_create(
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
/// `control` must come from `cnc_control_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_destroy(control: *mut Control) {
    if !control.is_null() {
        drop(Box::from_raw(control));
    }
}

#[no_mangle]
pub extern "C" fn cnc_control_td_create_peer(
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
/// `peer` must come from `cnc_control_td_create_peer` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_destroy_peer(peer: *mut Gadget) {
    if !peer.is_null() {
        drop(Box::from_raw(peer));
    }
}

/// # Safety
/// `control` must be live; `peer` must be a live `Gadget` or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_make_peer(control: *mut Control, peer: *mut Gadget) {
    if !control.is_null() {
        (*control).make_peer_ptr(peer);
    }
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_draw_me(control: *mut Control, forced: i32) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).draw_me(forced != 0) as i32
}

/// # Safety
/// `control` must be live and `key` must be a valid `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_action(
    control: *mut Control,
    flags: u32,
    key: *mut i32,
) -> i32 {
    if control.is_null() || key.is_null() {
        return 0;
    }
    (*control).action(flags, &mut *key) as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_id(control: *mut Control) -> u32 {
    if control.is_null() {
        return 0;
    }
    (*control).id()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_x(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).x()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_y(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).y()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_width(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).width()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_height(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).height()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_flags(control: *mut Control) -> u32 {
    if control.is_null() {
        return 0;
    }
    (*control).flags()
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_to_repaint(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_to_repaint() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_set_to_repaint(control: *mut Control, flag: i32) {
    if !control.is_null() {
        (*control).set_to_repaint(flag != 0);
    }
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_sticky(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_sticky() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_get_disabled(control: *mut Control) -> i32 {
    if control.is_null() {
        return 0;
    }
    (*control).is_disabled() as i32
}

/// # Safety
/// `control` must be a live pointer from `cnc_control_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_peer_address(control: *mut Control) -> usize {
    if control.is_null() {
        return 0;
    }
    (*control).peer_address()
}

/// # Safety
/// `peer` must be a live pointer from `cnc_control_td_create_peer`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_peer_get_to_repaint(peer: *mut Gadget) -> i32 {
    if peer.is_null() {
        return 0;
    }
    (*peer).is_to_repaint() as i32
}

/// # Safety
/// `peer` must be a live pointer from `cnc_control_td_create_peer`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_peer_set_to_repaint(peer: *mut Gadget, flag: i32) {
    if !peer.is_null() {
        (*peer).set_to_repaint(flag != 0);
    }
}

/// # Safety
/// `peer` must be a live pointer from `cnc_control_td_create_peer`.
#[no_mangle]
pub unsafe extern "C" fn cnc_control_td_gadget_address(peer: *mut Gadget) -> usize {
    if peer.is_null() {
        return 0;
    }
    (*peer).address()
}

#[no_mangle]
pub extern "C" fn cnc_control_td_peer_reset() {
    reset_peer_record();
}

#[no_mangle]
pub extern "C" fn cnc_control_td_peer_record() -> *const CNC_Control_PeerRecord {
    unsafe { generated::cnc_control_peer_get() }
}

#[no_mangle]
pub extern "C" fn cnc_control_td_stuck_reset() {
    reset_stuck();
}

#[no_mangle]
pub extern "C" fn cnc_control_td_stuck_get() -> *mut std::ffi::c_void {
    unsafe { generated::cnc_control_stuck_get() as *mut std::ffi::c_void }
}
