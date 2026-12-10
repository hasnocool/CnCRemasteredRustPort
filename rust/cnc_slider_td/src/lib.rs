//! `SliderClass` from `TIBERIANDAWN/SLIDER.CPP` / `SLIDER.H` -- the Tiberian
//! Dawn twin.
//!
//! `SLIDER.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **150 own live lines**, and the
//! `*Class` names it reaches are `SliderClass` (the module), `GaugeClass` (its
//! base), `ControlClass` and `ShapeButtonClass` (base and peer gadgets), and
//! `MixFileClass` (the shape lookup).
//!
//! The bases are supplied by `sliderstub.h` with the shipped constructor and
//! method bodies verbatim (`GADGET.CPP`, `CONTROL.CPP`, `GAUGE.CPP`), and
//! `sliderstub.cpp` is translated with the module, so the Rust side owns the
//! same gadget statics, shape lookups and recorders. The slider's own methods
//! come from the translation of `SLIDER.CPP`.
//!
//! **The constants and the pixel arithmetic are the risk.** The border styles
//! are `BOXSTYLE_GREEN_DOWN` = **6** and `BOXSTYLE_GREEN_RAISED` = **7**
//! (`DEFINES.H:1758-1773`), the colorized gauge fill is `CC_BRIGHT_GREEN` =
//! **167** (`DEFINES.H:2818`), and the thumb arithmetic is `COORDA.ASM`'s
//! fixed point: `Cardinal_To_Fixed(base, cardinal)` is
//! `(cardinal << 8) / base` (0xFFFF when `base` is zero) and
//! `Fixed_To_Cardinal(base, fixed)` is `(base * fixed + 0x80) >> 8` (0xFFFF
//! when the high byte of the product is set). A carried-over Red Alert value
//! would still compile and still paint, so each is asserted by
//! `patch_slider_td_output.py` and pinned by the harness on both sides.
//!
//! The display and input closure is recorded, not painted: the two shape
//! buttons the constructor builds (plus at `X+Width+2`, minus at `X-6`, both
//! at `Y`), the shape-file lookups, the peer wiring, `Draw_Box`,
//! `Fill_Rect`, the conditional mouse bracket and the cursor are observed by
//! the differential harness without a screen.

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

pub use generated::CNC_Slider_Record as SliderRecord;

/// The shipped `BoxStyleEnum` values this unit passes (`DEFINES.H:1758-1773`).
pub const BOXSTYLE_GREEN_DOWN: u32 = 6;
pub const BOXSTYLE_GREEN_RAISED: u32 = 7;

/// `CC_BRIGHT_GREEN` (`DEFINES.H:2818`); named by the reduced gauge draw.
pub const CC_BRIGHT_GREEN: i32 = 167;

/// The shipped gauge maximum (`GAUGE.CPP:66`) and thumb floor
/// (`SLIDER.CPP:196`).
pub const GAUGE_MAXIMUM: i32 = 255;
pub const THUMB_MIN_PIXELS: i32 = 4;

/// A slider: the gauge state, the two shape-button peers and the shipped
/// methods.
pub struct Slider {
    // Boxed: the shipped constructor stores peer pointers to the slider
    // itself, so the object must stay at its construction address.
    raw: Box<generated::SliderClass>,
}

impl Slider {
    /// `SliderClass(id, x, y, w, h, belong_to_list)`: a gauge at `x, y`,
    /// optionally building the plus/minus shape buttons.
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32, belong_to_list: bool) -> Self {
        let mut raw: Box<generated::SliderClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::SliderClass::construct(&mut *raw, id, x, y, w, h, belong_to_list as i32);
        }
        Self { raw }
    }

    pub fn set_maximum(&mut self, value: i32) -> bool {
        unsafe { generated::SliderClass::Set_Maximum(&mut self.raw, value) != 0 }
    }

    pub fn set_value(&mut self, value: i32) -> bool {
        unsafe { generated::SliderClass::Set_Value(&mut self.raw, value) != 0 }
    }

    pub fn set_thumb_size(&mut self, value: i32) {
        unsafe { generated::SliderClass::Set_Thumb_Size(&mut self.raw, value) }
    }

    pub fn bump(&mut self, up: bool) -> bool {
        unsafe { generated::SliderClass::Bump(&mut self.raw, up as i32) != 0 }
    }

    pub fn step(&mut self, up: bool) -> bool {
        unsafe { generated::SliderClass::Step(&mut self.raw, up as i32) != 0 }
    }

    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        let mut local = *key;
        let result = unsafe { generated::SliderClass::Action(&mut self.raw, flags, &mut local) };
        *key = local;
        result != 0
    }

    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::SliderClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `Peer_To_Peer(flags, key, whom)`: a peer gadget was touched. `whom` is
    /// compared against the two shipped pointers, so the caller passes the
    /// gadget address the constructor stored.
    pub fn peer_to_peer(&mut self, flags: u32, key: &mut i32, whom: *mut ()) {
        let mut local = *key;
        unsafe {
            generated::SliderClass::Peer_To_Peer(
                &mut self.raw,
                flags,
                &mut local,
                whom as *mut generated::ControlClass,
            );
        }
        *key = local;
    }

    pub fn value(&self) -> i32 {
        self.raw.CurValue
    }

    pub fn maximum(&self) -> i32 {
        self.raw.MaxValue
    }

    pub fn thumb(&self) -> i32 {
        self.raw.Thumb
    }

    pub fn thumb_size(&self) -> i32 {
        self.raw.ThumbSize
    }

    pub fn thumb_start(&self) -> i32 {
        self.raw.ThumbStart
    }

    pub fn is_horizontal(&self) -> bool {
        self.raw.IsHorizontal != 0
    }

    pub fn is_colorized(&self) -> bool {
        self.raw.IsColorized != 0
    }

    pub fn set_colorized(&mut self, on: bool) {
        self.raw.IsColorized = on as u32;
    }

    pub fn has_thumb(&self) -> bool {
        self.raw.HasThumb != 0
    }

    pub fn belong_to_list(&self) -> bool {
        self.raw.BelongToList != 0
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn id(&self) -> u32 {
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

    pub fn plus_gadget(&self) -> *mut () {
        self.raw.PlusGadget as *mut ()
    }

    pub fn minus_gadget(&self) -> *mut () {
        self.raw.MinusGadget as *mut ()
    }

    fn peer_matches(&self, gadget: *mut generated::ControlClass) -> bool {
        if gadget.is_null() {
            return false;
        }
        unsafe {
            (*gadget).Peer
                == &raw const *self.raw as *mut generated::SliderClass
                    as *mut generated::GadgetClass
        }
    }

    pub fn plus_peer_is_slider(&self) -> bool {
        self.peer_matches(self.raw.PlusGadget as *mut generated::ControlClass)
    }

    pub fn minus_peer_is_slider(&self) -> bool {
        self.peer_matches(self.raw.MinusGadget as *mut generated::ControlClass)
    }
}

impl Default for Slider {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, false)
    }
}

impl Drop for Slider {
    /// `SLIDER.CPP:93-104`: drop the two shape-button peers. cpp2rust drops the
    /// shipped destructor body, so it is spelled here; the pointers are
    /// null-checked and cleared exactly as the source does.
    fn drop(&mut self) {
        unsafe {
            if !self.raw.PlusGadget.is_null() {
                drop(Box::from_raw(self.raw.PlusGadget));
                self.raw.PlusGadget = std::ptr::null_mut();
            }
            if !self.raw.MinusGadget.is_null() {
                drop(Box::from_raw(self.raw.MinusGadget));
                self.raw.MinusGadget = std::ptr::null_mut();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The display/input closure reads.
// ---------------------------------------------------------------------------

pub fn record() -> SliderRecord {
    unsafe { *generated::slider_record_get() }
}

pub fn reset_record() {
    unsafe { generated::slider_record_reset() }
}

pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::slider_mouse_set(x, y) }
}

pub fn set_seen_page(on: bool) {
    unsafe { generated::slider_logic_page_set(on) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_slider_td_create(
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
/// `slider` must come from `cnc_slider_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_destroy(slider: *mut Slider) {
    if !slider.is_null() {
        drop(Box::from_raw(slider));
    }
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_set_maximum(slider: *mut Slider, value: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).set_maximum(value) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_set_value(slider: *mut Slider, value: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).set_value(value) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_set_thumb_size(slider: *mut Slider, value: i32) {
    if !slider.is_null() {
        (*slider).set_thumb_size(value);
    }
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_bump(slider: *mut Slider, up: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).bump(up != 0) as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_step(slider: *mut Slider, up: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).step(up != 0) as i32
}

/// # Safety
/// `slider` and `key` must be live pointers from this crate's caller.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_action(
    slider: *mut Slider,
    flags: u32,
    key: *mut i32,
) -> i32 {
    if slider.is_null() || key.is_null() {
        return 0;
    }
    let mut local = *key;
    let result = (*slider).action(flags, &mut local);
    *key = local;
    result as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_draw_me(slider: *mut Slider, forced: i32) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).draw_me(forced != 0) as i32
}

/// # Safety
/// `slider` and `key` must be live; `whom` must be a gadget address the
/// constructor stored on this slider.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_peer_to_peer(
    slider: *mut Slider,
    flags: u32,
    key: *mut i32,
    whom: *mut (),
) -> i32 {
    if slider.is_null() || key.is_null() {
        return 0;
    }
    let mut local = *key;
    (*slider).peer_to_peer(flags, &mut local, whom);
    *key = local;
    0
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_value(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).value()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_maximum(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).maximum()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_thumb(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_thumb_size(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb_size()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_thumb_start(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).thumb_start()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_horizontal(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_horizontal() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_colorized(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_colorized() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_set_colorized(slider: *mut Slider, on: i32) {
    if !slider.is_null() {
        (*slider).set_colorized(on != 0);
    }
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_has_thumb(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).has_thumb() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_belong(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).belong_to_list() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_to_repaint(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).is_to_repaint() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_id(slider: *mut Slider) -> u32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).id()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_x(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).x()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_y(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).y()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_width(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).width()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_get_height(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).height()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_plus_gadget(slider: *mut Slider) -> *mut () {
    if slider.is_null() {
        return std::ptr::null_mut();
    }
    (*slider).plus_gadget()
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_minus_gadget(slider: *mut Slider) -> *mut () {
    if slider.is_null() {
        return std::ptr::null_mut();
    }
    (*slider).minus_gadget()
}

/// # Safety
/// `gadget` must be a pointer this crate returned from
/// `cnc_slider_td_plus_gadget`/`cnc_slider_td_minus_gadget`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_gadget_x(gadget: *mut ()) -> i32 {
    if gadget.is_null() {
        return -1;
    }
    (*(gadget as *mut generated::ControlClass)).X
}

/// # Safety
/// `gadget` must be a pointer this crate returned from
/// `cnc_slider_td_plus_gadget`/`cnc_slider_td_minus_gadget`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_gadget_to_repaint(gadget: *mut ()) -> i32 {
    if gadget.is_null() {
        return -1;
    }
    (*(gadget as *mut generated::ControlClass)).IsToRepaint as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_plus_peer_ok(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).plus_peer_is_slider() as i32
}

/// # Safety
/// `slider` must be a live pointer from `cnc_slider_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_slider_td_minus_peer_ok(slider: *mut Slider) -> i32 {
    if slider.is_null() {
        return 0;
    }
    (*slider).minus_peer_is_slider() as i32
}

#[no_mangle]
pub extern "C" fn cnc_slider_td_record() -> *const SliderRecord {
    unsafe { generated::slider_record_get() }
}

#[no_mangle]
pub extern "C" fn cnc_slider_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_slider_td_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_slider_td_set_seen_page(on: i32) {
    set_seen_page(on != 0);
}
