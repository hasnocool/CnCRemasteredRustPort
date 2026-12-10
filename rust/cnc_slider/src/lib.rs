//! `SliderClass` from `REDALERT/SLIDER.CPP` / `SLIDER.H`.
//!
//! `SLIDER.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **150 own live lines**. The three
//! `*Class` names it reaches are `SliderClass` (the module), `GaugeClass` (its
//! base) and `ShapeButtonClass` (the two peer buttons the constructor
//! allocates). The base is supplied by `sliderstub.h` de-virtualised: the
//! shipped gadget/control/gauge state and bodies, with the two virtual calls
//! (`Set_Value`, `Draw_Thumb`) and `Thumb_Pixels` dispatching to the slider's
//! overrides.
//!
//! **The thumb arithmetic is the whole risk.** `Recalc_Thumb` sizes the thumb
//! with `length * fixed(Thumb, MaxValue)` and clamps it to at least **4**
//! pixels; `ThumbStart` is `length * fixed(CurValue, MaxValue)` clamped to
//! `length-ThumbSize`. `Set_Value` clamps to `MaxValue-Thumb`; `Bump` moves by
//! one thumb and `Step` by one value. The shipped gauge maximum starts at
//! **255** and the value at **0** (`GAUGE.CPP:59-70`); the constructor then
//! calls `Set_Thumb_Size(1)`, `Recalc_Thumb()` and clears `IsColorized`
//! (`SLIDER.CPP:72-96`). The border styles are `BOXSTYLE_DOWN` = 0 and
//! `BOXSTYLE_RAISED` = 1; the event bits are `LEFTPRESS` 1, `LEFTHELD` 2 and
//! `LEFTRELEASE` 4; `KN_NONE` is 0 and `KN_BUTTON` 0x8000.
//!
//! The display calls are not this unit's arithmetic. `LogicPage`'s
//! `Fill_Rect`, the conditional mouse calls and `Draw_Box` are routed onto the
//! recorders below, so the differential harness observes the shipped arguments
//! without a screen, the way the sibling dial and checkbox route their display.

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

use generated::{
    GaugeClass, GraphicViewPortClass, KeyNumType, RemapControlType, ShapeButtonClass, SliderClass,
};

/// The shipped `ColorType`/style values this unit passes.
pub const BOXSTYLE_DOWN: u32 = 0;
pub const BOXSTYLE_RAISED: u32 = 1;
pub const LEFTPRESS: u32 = 1;
pub const LEFTHELD: u32 = 2;
pub const LEFTRELEASE: u32 = 4;
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// The shipped gauge start state (`GAUGE.CPP:59-70`).
pub const GAUGE_DEFAULT_MAXIMUM: i32 = 255;
pub const GAUGE_DEFAULT_VALUE: i32 = 0;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/slider/sliderstub.cpp`; the harness compares
/// them field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideCalls: i32,
    pub HideX1: [i32; 8],
    pub HideY1: [i32; 8],
    pub HideX2: [i32; 8],
    pub HideY2: [i32; 8],
    pub ShowCalls: i32,

    pub BoxCalls: i32,
    pub BoxX: [i32; 8],
    pub BoxY: [i32; 8],
    pub BoxW: [i32; 8],
    pub BoxH: [i32; 8],
    pub BoxStyle: [i32; 8],
    pub BoxFilled: [i32; 8],

    pub FillCalls: i32,
    pub FillX1: [i32; 8],
    pub FillY1: [i32; 8],
    pub FillX2: [i32; 8],
    pub FillY2: [i32; 8],
    pub FillColor: [i32; 8],

    pub MouseX: i32,
    pub MouseY: i32,
}

const BLANK_RECORD: DrawRecord = DrawRecord {
    HideCalls: 0,
    HideX1: [-1; 8],
    HideY1: [-1; 8],
    HideX2: [-1; 8],
    HideY2: [-1; 8],
    ShowCalls: 0,
    BoxCalls: 0,
    BoxX: [-1; 8],
    BoxY: [-1; 8],
    BoxW: [-1; 8],
    BoxH: [-1; 8],
    BoxStyle: [-1; 8],
    BoxFilled: [-1; 8],
    FillCalls: 0,
    FillX1: [-1; 8],
    FillY1: [-1; 8],
    FillX2: [-1; 8],
    FillY2: [-1; 8],
    FillColor: [-1; 8],
    MouseX: 0,
    MouseY: 0,
};

static mut DRAW_RECORD: DrawRecord = BLANK_RECORD;

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    unsafe {
        DRAW_RECORD = BLANK_RECORD;
    }
}

pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

pub fn set_mouse(x: i32, y: i32) {
    unsafe {
        DRAW_RECORD.MouseX = x;
        DRAW_RECORD.MouseY = y;
    }
}

fn mouse_x() -> i32 {
    unsafe { DRAW_RECORD.MouseX }
}

fn mouse_y() -> i32 {
    unsafe { DRAW_RECORD.MouseY }
}

fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        let i = DRAW_RECORD.HideCalls;
        if (0..8).contains(&i) {
            let i = i as usize;
            DRAW_RECORD.HideX1[i] = x1;
            DRAW_RECORD.HideY1[i] = y1;
            DRAW_RECORD.HideX2[i] = x2;
            DRAW_RECORD.HideY2[i] = y2;
        }
        DRAW_RECORD.HideCalls += 1;
    }
}

fn rec_show_mouse() {
    unsafe {
        DRAW_RECORD.ShowCalls += 1;
    }
}

fn rec_draw_box(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    unsafe {
        let i = DRAW_RECORD.BoxCalls;
        if (0..8).contains(&i) {
            let i = i as usize;
            DRAW_RECORD.BoxX[i] = x;
            DRAW_RECORD.BoxY[i] = y;
            DRAW_RECORD.BoxW[i] = w;
            DRAW_RECORD.BoxH[i] = h;
            DRAW_RECORD.BoxStyle[i] = style as i32;
            DRAW_RECORD.BoxFilled[i] = filled as i32;
        }
        DRAW_RECORD.BoxCalls += 1;
    }
}

fn rec_fill_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = DRAW_RECORD.FillCalls;
        if (0..8).contains(&i) {
            let i = i as usize;
            DRAW_RECORD.FillX1[i] = sx;
            DRAW_RECORD.FillY1[i] = sy;
            DRAW_RECORD.FillX2[i] = dx;
            DRAW_RECORD.FillY2[i] = dy;
            DRAW_RECORD.FillColor[i] = color as i32;
        }
        DRAW_RECORD.FillCalls += 1;
    }
}

// ---------------------------------------------------------------------------
// The two display statics the flattened gauge names. `LogicPage == &SeenBuff`
// is the shipped test, and the harness binds the page to the seen buffer, so
// both spell the same object. `ColorScheme` is the shipped grey scheme; the
// slider clears `IsColorized`, but the gauge body still reads its `Bright`.
// ---------------------------------------------------------------------------

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut THE_SCHEME: RemapControlType = RemapControlType { Bright: 15 };
static mut STUCK_ON: *mut GaugeClass = std::ptr::null_mut();

fn slider_logic_page() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

fn slider_seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

fn slider_color_scheme() -> *mut RemapControlType {
    &raw mut THE_SCHEME
}

fn slider_stuck_on_ptr() -> *mut *mut GaugeClass {
    &raw mut STUCK_ON
}

/// The shipped `GaugeClass::StuckOn`, for tests and the harness.
pub fn stuck_on() -> *mut GaugeClass {
    unsafe { STUCK_ON }
}

pub fn reset_stuck_on() {
    unsafe {
        STUCK_ON = std::ptr::null_mut();
    }
}

/// A slider: the shipped constructor's state, the thumb arithmetic and the
/// reached methods.
pub struct Slider {
    raw: SliderClass,
}

impl Slider {
    /// `SliderClass(unsigned id, int x, int y, int w, int h, int
    /// belong_to_list=false)`: the gauge base, then the two peer shape
    /// buttons when not part of a list, then `Set_Thumb_Size(1)` and
    /// `Recalc_Thumb()`.
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32, belong_to_list: bool) -> Self {
        let mut raw: SliderClass = unsafe { std::mem::zeroed() };
        unsafe {
            SliderClass::construct(&mut raw, id, x, y, w, h, belong_to_list as i32);
        }
        Self { raw }
    }

    pub fn set_thumb_size(&mut self, value: i32) {
        unsafe { SliderClass::Set_Thumb_Size(&mut self.raw, value) }
    }

    pub fn set_maximum(&mut self, value: i32) -> bool {
        unsafe { SliderClass::Set_Maximum(&mut self.raw, value) != 0 }
    }

    pub fn set_value(&mut self, value: i32) -> bool {
        unsafe { SliderClass::Set_Value(&mut self.raw, value) != 0 }
    }

    pub fn bump(&mut self, up: bool) -> bool {
        unsafe { SliderClass::Bump(&mut self.raw, up as i32) != 0 }
    }

    pub fn step(&mut self, up: bool) -> bool {
        unsafe { SliderClass::Step(&mut self.raw, up as i32) != 0 }
    }

    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { SliderClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    pub fn action(&mut self, flags: u32, key: &mut u32) -> bool {
        let mut k = *key as KeyNumType;
        let result = unsafe { SliderClass::Action(&mut self.raw, flags, &mut k) };
        *key = k;
        result != 0
    }

    /// `Peer_To_Peer(flags, key, whom)` with `whom` one of the unit's own
    /// gadgets. `which` is 1 for `PlusGadget`, 2 for `MinusGadget`, anything
    /// else for a null peer.
    pub fn peer_to_peer(&mut self, flags: u32, which: i32) {
        let mut key: KeyNumType = KN_NONE;
        let whom = match which {
            1 => self.raw.PlusGadget as *mut generated::ControlClass,
            2 => self.raw.MinusGadget as *mut generated::ControlClass,
            _ => std::ptr::null_mut(),
        };
        unsafe { SliderClass::Peer_To_Peer(&mut self.raw, flags, &mut key, whom) }
    }

    pub fn maximum(&self) -> i32 {
        self.raw.MaxValue
    }

    pub fn value(&self) -> i32 {
        self.raw.CurValue
    }

    pub fn thumb(&self) -> i32 {
        self.raw.Thumb
    }

    pub fn thumb_size(&mut self) -> i32 {
        unsafe { SliderClass::Thumb_Pixels(&mut self.raw) }
    }

    pub fn thumb_start(&self) -> i32 {
        self.raw.ThumbStart
    }

    pub fn is_horizontal(&self) -> bool {
        self.raw.IsHorizontal != 0
    }

    pub fn belongs_to_list(&self) -> bool {
        self.raw.BelongToList != 0
    }

    pub fn is_colorized(&self) -> bool {
        self.raw.IsColorized != 0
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

    /// The shipped `SliderClass::~SliderClass` body: drop both peer buttons and
    /// clear the pointers.
    pub fn destroy_peers(&mut self) {
        unsafe { generated::destroy_0(&mut self.raw) }
    }

    /// The two peer buttons' constructor state, if this slider allocated them.
    pub fn gadget(&self, plus: bool) -> Option<GadgetInfo> {
        let ptr: *mut ShapeButtonClass = if plus {
            self.raw.PlusGadget
        } else {
            self.raw.MinusGadget
        };
        if ptr.is_null() {
            return None;
        }
        unsafe {
            Some(GadgetInfo {
                id: (*ptr).ID,
                x: (*ptr).X,
                y: (*ptr).Y,
                width: (*ptr).Width,
                height: (*ptr).Height,
                shape: (*ptr).ShapeData as usize,
                peer_calls: (*ptr).PeerCount,
                add_calls: (*ptr).AddCount,
                redraw_calls: (*ptr).RedrawCount,
            })
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GadgetInfo {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub shape: usize,
    pub peer_calls: i32,
    pub add_calls: i32,
    pub redraw_calls: i32,
}

impl Default for Slider {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, false)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_slider_create(
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    belong_to_list: i32,
) -> *mut Slider {
    Box::into_raw(Box::new(Slider::new(id, x, y, w, h, belong_to_list != 0)))
}

/// # Safety
/// `slider` must come from `cnc_slider_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_destroy(slider: *mut Slider) {
    if !slider.is_null() {
        generated::destroy_0(&mut (*slider).raw);
        drop(Box::from_raw(slider));
    }
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_draw_me(slider: *mut Slider, forced: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::draw_me(&mut *slider, forced != 0) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_set_thumb_size(slider: *mut Slider, value: i32) {
    if !slider.is_null() {
        Slider::set_thumb_size(&mut *slider, value);
    }
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_set_maximum(slider: *mut Slider, value: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::set_maximum(&mut *slider, value) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_set_value(slider: *mut Slider, value: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::set_value(&mut *slider, value) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_bump(slider: *mut Slider, up: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::bump(&mut *slider, up != 0) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_step(slider: *mut Slider, up: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::step(&mut *slider, up != 0) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_action(slider: *mut Slider, flags: u32, key: *mut u32) -> i32 {
    if slider.is_null() || key.is_null() {
        return 0;
    }
    let mut k = *key;
    let result = Slider::action(&mut *slider, flags, &mut k);
    *key = k;
    result as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_peer_to_peer(
    slider: *mut Slider,
    flags: u32,
    which: i32,
) -> i32 {
    if slider.is_null() {
        return 0;
    }
    Slider::peer_to_peer(&mut *slider, flags, which);
    0
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_maximum(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).maximum()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_value(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).value()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_thumb(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_thumb_size(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb_size()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_thumb_start(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb_start()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_horizontal(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_horizontal() as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_belongs(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).belongs_to_list() as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_colorized(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_colorized() as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_to_repaint(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_to_repaint() as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_x(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).x()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_y(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).y()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_width(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).width()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_slider_get_height(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).height()
}

/// The two peer buttons' constructor state. Returns 0 when the gadget is
/// absent; otherwise fills the caller's slots and returns 1.
///
/// # Safety
/// `slider` must be a live pointer from `cnc_slider_create`; every `out_*` must
/// be a valid pointer (or null).
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_get_gadget(
    slider: *mut Slider,
    plus: i32,
    out_id: *mut u32,
    out_x: *mut i32,
    out_y: *mut i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_shape: *mut usize,
    out_peer_calls: *mut i32,
    out_add_calls: *mut i32,
    out_redraw_calls: *mut i32,
) -> i32 {
    if slider.is_null() {
        return 0;
    }
    let info = match (*slider).gadget(plus != 0) {
        Some(info) => info,
        None => return 0,
    };
    if !out_id.is_null() {
        *out_id = info.id;
    }
    if !out_x.is_null() {
        *out_x = info.x;
    }
    if !out_y.is_null() {
        *out_y = info.y;
    }
    if !out_width.is_null() {
        *out_width = info.width;
    }
    if !out_height.is_null() {
        *out_height = info.height;
    }
    if !out_shape.is_null() {
        *out_shape = info.shape;
    }
    if !out_peer_calls.is_null() {
        *out_peer_calls = info.peer_calls;
    }
    if !out_add_calls.is_null() {
        *out_add_calls = info.add_calls;
    }
    if !out_redraw_calls.is_null() {
        *out_redraw_calls = info.redraw_calls;
    }
    1
}

#[no_mangle]
pub extern "C" fn cnc_slider_draw_reset() {
    reset_draw_record();
    reset_stuck_on();
}

#[no_mangle]
pub extern "C" fn cnc_slider_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_slider_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_slider_stuck_on() -> *mut GaugeClass {
    stuck_on()
}
