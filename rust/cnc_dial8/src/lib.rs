//! `Dial8Class` from `REDALERT/DIAL8.CPP` / `DIAL8.H` -- the Red Alert
//! eight-way facing dial.
//!
//! `DIAL8.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. The unit's live bodies are the constructor, `Action`,
//! `Draw_Me`, `Get_Direction` and `Set_Direction`. The two `*Class` names it
//! reaches are `Dial8Class` (the module) and `ControlClass` (its base). The
//! base's `GadgetClass` members are flattened into `dial8stub.h`: the
//! constructor, the action, the redraw gate, the sticky processing, the redraw
//! flag and `Get_Color_Scheme`.
//!
//! **The constants are the whole risk.** The constructor takes
//! `LEFTPRESS|LEFTHELD|LEFTRELEASE` = **1|2|4 = 7** and `sticky = true`; the
//! border is `BOXSTYLE_DOWN` = **0** and the decorations `BOXSTYLE_RAISED` =
//! **1** (`DEFINES.H:2652-2653`); the button bit is `KN_BUTTON` = **0x8000**
//! (`KEYBOARD.H:643`). Every one is pinned here and by
//! `patch_dial8_output.py`, and the differential harness checks the painted
//! arguments on both sides.
//!
//! The hand's two colours are **not** module constants: the shipped code reads
//! `GadgetClass::Get_Color_Scheme()->Shadow` and `->Highlight` (`GADGET.H:157`,
//! `GADGET.CPP:83-84`), whose shipped initial state is `{15}` -- those two
//! fields zero. The harness overwrites them through `set_scheme` and checks
//! that both lines carry the supplied values.
//!
//! The display, mouse and facing calls are not this unit's arithmetic.
//! `LogicPage`/`SeenBuff`, `Draw_Line`, `Hide_Mouse`/`Show_Mouse`, `Draw_Box`,
//! `Desired_Facing8` and `Get_Mouse_X`/`Get_Mouse_Y` are routed onto the
//! recorders below, so the differential harness observes the shipped arguments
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

/// `DEFINES.H:2652-2653`'s first two `BoxStyleEnum` enumerators.
pub const BOXSTYLE_DOWN: u8 = 0;
pub const BOXSTYLE_RAISED: u8 = 1;

/// `GADGET.H:102-104`'s event bits the dial passes to its base.
pub const LEFTPRESS: u32 = 1;
pub const LEFTHELD: u32 = 2;
pub const LEFTRELEASE: u32 = 4;

/// `KEYBOARD.H:643`'s button bit.
pub const KN_BUTTON: i32 = 0x8000;

/// What the display closure was asked to paint and face. The layout is
/// identical to the C++ recorder in `cpp/extracted/dial8/dial8stub.cpp`; the
/// harness compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub BoxCalls: i32,
    pub BoxX: [i32; 10],
    pub BoxY: [i32; 10],
    pub BoxW: [i32; 10],
    pub BoxH: [i32; 10],
    pub BoxStyle: [i32; 10],
    pub BoxFilled: [i32; 10],

    pub LineCalls: i32,
    pub LineX1: [i32; 4],
    pub LineY1: [i32; 4],
    pub LineX2: [i32; 4],
    pub LineY2: [i32; 4],
    pub LineColor: [i32; 4],

    pub DesiredCalls: i32,
    pub DesiredX1: [i32; 4],
    pub DesiredY1: [i32; 4],
    pub DesiredX2: [i32; 4],
    pub DesiredY2: [i32; 4],

    pub PeerCalls: i32,
    pub PeerFlags: [i32; 4],
    pub PeerKey: [i32; 4],
    pub PeerFromID: [i32; 4],
}

const EMPTY_RECORD: DrawRecord = DrawRecord {
    HideMouse: 0,
    ShowMouse: 0,
    BoxCalls: 0,
    BoxX: [0; 10],
    BoxY: [0; 10],
    BoxW: [0; 10],
    BoxH: [0; 10],
    BoxStyle: [0; 10],
    BoxFilled: [0; 10],
    LineCalls: 0,
    LineX1: [0; 4],
    LineY1: [0; 4],
    LineX2: [0; 4],
    LineY2: [0; 4],
    LineColor: [0; 4],
    DesiredCalls: 0,
    DesiredX1: [0; 4],
    DesiredY1: [0; 4],
    DesiredX2: [0; 4],
    DesiredY2: [0; 4],
    PeerCalls: 0,
    PeerFlags: [0; 4],
    PeerKey: [0; 4],
    PeerFromID: [0; 4],
};

static mut DRAW_RECORD: DrawRecord = EMPTY_RECORD;

static mut DESIRED_RESULT: i32 = 0;
static mut MOUSE_X: i32 = 0;
static mut MOUSE_Y: i32 = 0;
static mut LOGIC_PAGE_SEEN: bool = false;

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    let mut blank = EMPTY_RECORD;
    for i in 0..10 {
        blank.BoxX[i] = -1;
        blank.BoxY[i] = -1;
        blank.BoxW[i] = -1;
        blank.BoxH[i] = -1;
        blank.BoxStyle[i] = -1;
        blank.BoxFilled[i] = -1;
    }
    for i in 0..4 {
        blank.LineX1[i] = -1;
        blank.LineY1[i] = -1;
        blank.LineX2[i] = -1;
        blank.LineY2[i] = -1;
        blank.LineColor[i] = -1;
        blank.DesiredX1[i] = -1;
        blank.DesiredY1[i] = -1;
        blank.DesiredX2[i] = -1;
        blank.DesiredY2[i] = -1;
        blank.PeerFlags[i] = -1;
        blank.PeerKey[i] = -1;
        blank.PeerFromID[i] = -1;
    }
    unsafe {
        DRAW_RECORD = blank;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

/// Set what the mouse/facing layer answers, exactly as the C++ recorder's
/// `CNC_Dial8_Set_Desired`/`CNC_Dial8_Set_Mouse` do.
pub fn set_desired_facing8(dir: i32) {
    unsafe {
        DESIRED_RESULT = dir;
    }
}

pub fn set_mouse(x: i32, y: i32) {
    unsafe {
        MOUSE_X = x;
        MOUSE_Y = y;
    }
}

/// Set the two `RemapControlType` fields the paint reads. The scheme itself is
/// the display layer's, so this only supplies inputs.
pub fn set_scheme(shadow: u8, highlight: u8) {
    unsafe {
        generated::dial8_set_scheme(shadow, highlight);
    }
}

/// The shipped `LogicPage == &SeenBuff` test. `true` means the dial is painting
/// the visible page, so the mouse is hidden and restored around the paint.
pub fn set_logic_page_is_seen_buff(on: bool) {
    unsafe {
        LOGIC_PAGE_SEEN = on;
    }
}

pub fn logic_page_is_seen_buff() -> bool {
    unsafe { LOGIC_PAGE_SEEN }
}

pub fn dial8_mouse_x() -> i32 {
    unsafe { MOUSE_X }
}

pub fn dial8_mouse_y() -> i32 {
    unsafe { MOUSE_Y }
}

pub(crate) fn dial8_logic_page() -> *mut generated::GraphicViewPortClass {
    // The shipped `LogicPage` global is a `GraphicViewPortClass *`; the member
    // call needs a valid address, and nothing reads the object itself.
    static mut PAGE: generated::GraphicViewPortClass = generated::GraphicViewPortClass {};
    &raw mut PAGE
}

pub(crate) fn rec_hide_mouse() {
    unsafe {
        DRAW_RECORD.HideMouse += 1;
    }
}

pub(crate) fn rec_show_mouse() {
    unsafe {
        DRAW_RECORD.ShowMouse += 1;
    }
}

pub(crate) fn rec_draw_box(x: i32, y: i32, w: i32, h: i32, style: u8, filled: bool) {
    unsafe {
        let i = DRAW_RECORD.BoxCalls;
        if (0..10).contains(&i) {
            DRAW_RECORD.BoxX[i as usize] = x;
            DRAW_RECORD.BoxY[i as usize] = y;
            DRAW_RECORD.BoxW[i as usize] = w;
            DRAW_RECORD.BoxH[i as usize] = h;
            DRAW_RECORD.BoxStyle[i as usize] = style as i32;
            DRAW_RECORD.BoxFilled[i as usize] = filled as i32;
        }
        DRAW_RECORD.BoxCalls += 1;
    }
}

pub(crate) fn rec_draw_line(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = DRAW_RECORD.LineCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.LineX1[i as usize] = sx;
            DRAW_RECORD.LineY1[i as usize] = sy;
            DRAW_RECORD.LineX2[i as usize] = dx;
            DRAW_RECORD.LineY2[i as usize] = dy;
            DRAW_RECORD.LineColor[i as usize] = color as i32;
        }
        DRAW_RECORD.LineCalls += 1;
    }
}

pub(crate) fn rec_desired_facing8(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    unsafe {
        let i = DRAW_RECORD.DesiredCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.DesiredX1[i as usize] = x1;
            DRAW_RECORD.DesiredY1[i as usize] = y1;
            DRAW_RECORD.DesiredX2[i as usize] = x2;
            DRAW_RECORD.DesiredY2[i as usize] = y2;
        }
        DRAW_RECORD.DesiredCalls += 1;
        DESIRED_RESULT
    }
}

pub(crate) fn rec_peer(flags: u32, key: i32, from_id: u32) {
    unsafe {
        let i = DRAW_RECORD.PeerCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.PeerFlags[i as usize] = flags as i32;
            DRAW_RECORD.PeerKey[i as usize] = key;
            DRAW_RECORD.PeerFromID[i as usize] = from_id as i32;
        }
        DRAW_RECORD.PeerCalls += 1;
    }
}

/// The dial: the shipped `Dial8Class` state and its five methods.
pub struct Dial8 {
    raw: generated::Dial8Class,
}

impl Dial8 {
    /// `Dial8Class(int id, int x, int y, int w, int h, DirType dir)`: a sticky
    /// control whose face and hand geometry is derived from `x/y/w/h`.
    pub fn new(id: i32, x: i32, y: i32, w: i32, h: i32, dir: u8) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::Dial8Class::construct(&mut raw, id, x, y, w, h, dir) };
        Self { raw }
    }

    /// `Draw_Me(forced)`: the base redraw gate, then the frame, the eight
    /// decorations and the two lines of the hand.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::Dial8Class::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `Action(flags, key)`: the shipped sticky/peer/redraw processing.
    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        unsafe { generated::Dial8Class::Action(&mut self.raw, flags, key) != 0 }
    }

    pub fn direction(&self) -> u8 {
        unsafe { generated::Dial8Class::Get_Direction(&self.raw) }
    }

    pub fn set_direction(&mut self, dir: u8) {
        unsafe { generated::Dial8Class::Set_Direction(&mut self.raw, dir) }
    }

    pub fn facing(&self) -> i8 {
        self.raw.Facing
    }

    pub fn old_facing(&self) -> i8 {
        self.raw.OldFacing
    }

    pub fn face_x(&self) -> i32 {
        self.raw.FaceX
    }

    pub fn face_y(&self) -> i32 {
        self.raw.FaceY
    }

    pub fn face_point(&self, i: usize) -> [i32; 2] {
        self.raw.FacePoint[i]
    }

    pub fn face_line(&self, i: usize) -> [i32; 2] {
        self.raw.FaceLine[i]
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

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn set_to_repaint(&mut self, repaint: bool) {
        self.raw.IsToRepaint = repaint as u32;
    }

    pub fn set_peer(&mut self, peer: *mut Dial8) {
        self.raw.Peer = peer as *mut generated::ControlClass;
    }

    pub fn is_stuck(&self) -> bool {
        unsafe {
            generated::cnc_dial8_stuck_get()
                == (&self.raw as *const generated::Dial8Class as *mut generated::ControlClass)
        }
    }

    pub fn reset_stuck() {
        unsafe { generated::cnc_dial8_stuck_reset() }
    }

    pub fn reset_is_sel() {
        unsafe { generated::cnc_dial8_is_sel_reset() }
    }
}

impl Default for Dial8 {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_dial8_create(id: i32, x: i32, y: i32, w: i32, h: i32, dir: u8) -> *mut Dial8 {
    Box::into_raw(Box::new(Dial8::new(id, x, y, w, h, dir)))
}

/// # Safety
/// `dial` must come from `cnc_dial8_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_destroy(dial: *mut Dial8) {
    if !dial.is_null() {
        drop(Box::from_raw(dial));
    }
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_draw_me(dial: *mut Dial8, forced: i32) -> i32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).draw_me(forced != 0) as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_action(dial: *mut Dial8, flags: u32, key: *mut i32) -> i32 {
    if dial.is_null() || key.is_null() {
        return 0;
    }
    (*dial).action(flags, &mut *key) as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_set_direction(dial: *mut Dial8, dir: u8) {
    if !dial.is_null() {
        (*dial).set_direction(dir);
    }
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_direction(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).direction() as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_facing(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).facing() as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_old_facing(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).old_facing() as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_face_x(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).face_x()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_face_y(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).face_y()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`; `i` is 0..7.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_face_point(dial: *mut Dial8, i: i32, j: i32) -> i32 {
    if dial.is_null() || !(0..8).contains(&i) || !(0..2).contains(&j) {
        return -1;
    }
    (*dial).face_point(i as usize)[j as usize]
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`; `i` is 0..7.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_face_line(dial: *mut Dial8, i: i32, j: i32) -> i32 {
    if dial.is_null() || !(0..8).contains(&i) || !(0..2).contains(&j) {
        return -1;
    }
    (*dial).face_line(i as usize)[j as usize]
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_x(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).x()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_y(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).y()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_width(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).width()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_height(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return -1;
    }
    (*dial).height()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_flags(dial: *mut Dial8) -> u32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).flags()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_id(dial: *mut Dial8) -> u32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).id()
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_is_sticky(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).is_sticky() as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_get_to_repaint(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).is_to_repaint() as i32
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_set_to_repaint(dial: *mut Dial8, repaint: i32) {
    if !dial.is_null() {
        (*dial).set_to_repaint(repaint != 0);
    }
}

/// # Safety
/// `dial` and `peer` must be live pointers from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_set_peer(dial: *mut Dial8, peer: *mut Dial8) {
    if !dial.is_null() {
        (*dial).set_peer(peer);
    }
}

/// # Safety
/// `dial` must be a live pointer from `cnc_dial8_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dial8_is_stuck(dial: *mut Dial8) -> i32 {
    if dial.is_null() {
        return 0;
    }
    (*dial).is_stuck() as i32
}

#[no_mangle]
pub extern "C" fn cnc_dial8_stuck_reset() {
    Dial8::reset_stuck();
}

#[no_mangle]
pub extern "C" fn cnc_dial8_is_sel_reset() {
    Dial8::reset_is_sel();
}

#[no_mangle]
pub extern "C" fn cnc_dial8_set_desired_facing8(dir: i32) {
    set_desired_facing8(dir);
}

#[no_mangle]
pub extern "C" fn cnc_dial8_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_dial8_set_scheme(shadow: i32, highlight: i32) {
    set_scheme(shadow as u8, highlight as u8);
}

#[no_mangle]
pub extern "C" fn cnc_dial8_set_logic_page_seen(on: i32) {
    set_logic_page_is_seen_buff(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_dial8_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_dial8_draw_reset() {
    reset_draw_record();
}
