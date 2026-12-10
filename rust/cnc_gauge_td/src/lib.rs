//! `GaugeClass` / `TriColorGaugeClass` from `TIBERIANDAWN/GAUGE.CPP` /
//! `GAUGE.H` -- the Tiberian Dawn copy.
//!
//! `GAUGE.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **200 own live lines**, and the
//! `*Class` names it reaches are `GaugeClass` and `TriColorGaugeClass` (the
//! module), `ControlClass` (its base) and `GadgetClass` (the control base).
//!
//! The bases are supplied by `gaugestub.h` with the shipped constructor and
//! method bodies verbatim (`GADGET.CPP`, `CONTROL.CPP`), and `gaugestub.cpp`
//! is translated with the module, so the Rust side owns the same gadget
//! statics, cursor and recorders.
//!
//! **The constants and the pixel arithmetic are the risk.** The border styles
//! are `BOXSTYLE_GREEN_DOWN` = **6** and `BOXSTYLE_GREEN_RAISED` = **7**
//! (`DEFINES.H:1758-1773`), the colorized gauge fill is `CC_BRIGHT_GREEN` =
//! **167** (`DEFINES.H:2818`), and the thumb arithmetic is `COORDA.ASM`'s
//! fixed point: `Cardinal_To_Fixed(base, cardinal)` is
//! `(cardinal << 8) / base` (0xFFFF when `base` is zero) and
//! `Fixed_To_Cardinal(base, fixed)` is `(base * fixed + 0x80) >> 8` (0xFFFF
//! when the high byte of the product is set). The tri-color bands are
//! `PINK` 6, `YELLOW` 5 and `GREEN` 3 (`WIN32LIB/WWSTD.H:205-220`). A
//! carried-over Red Alert value (whose box styles are 0 and 1 and whose thumb
//! is four pixels) would still compile and still paint, so each is asserted by
//! `patch_gauge_td_output.py` and pinned by the harness on both sides.
//!
//! The display closure is recorded, not painted: `Draw_Box`, `Fill_Rect`, the
//! conditional mouse bracket and the cursor are observed by the differential
//! harness without a screen.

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

pub use generated::CNC_Gauge_Record as GaugeRecord;
pub use generated::TriColorGaugeClass as TriColorGaugeRaw;

/// The shipped `BoxStyleEnum` values this unit passes (`DEFINES.H:1758-1773`).
pub const BOXSTYLE_GREEN_DOWN: u32 = 6;
pub const BOXSTYLE_GREEN_RAISED: u32 = 7;

/// `CC_BRIGHT_GREEN` (`DEFINES.H:2818`); the colorized gauge fill.
pub const CC_BRIGHT_GREEN: i32 = 167;

/// `WIN32LIB/WWSTD.H`'s tri-color bands.
pub const COLOR_GREEN: u8 = 3;
pub const COLOR_YELLOW: u8 = 5;
pub const COLOR_PINK: u8 = 6;

/// The shipped gauge maximum (`GAUGE.CPP:66`) and thumb width
/// (`GAUGE.H:54-56`, the Tiberian Dawn 8).
pub const GAUGE_MAXIMUM: i32 = 255;
pub const THUMB_PIXELS: i32 = 8;

/// `LEFTPRESS`/`LEFTHELD`/`LEFTRELEASE` (`GADGET.H:100-104`).
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTHELD: u32 = 0x0002;
pub const LEFTRELEASE: u32 = 0x0004;

/// `KN_NONE`/`KN_BUTTON` (`WIN32LIB/KEYBOARD.H:530,655`).
pub const KN_NONE: i32 = 0;
pub const KN_BUTTON: i32 = 0x8000;

/// A gauge: the control state and the shipped methods.
pub struct Gauge {
    raw: Box<generated::GaugeClass>,
}

impl Gauge {
    /// `GaugeClass(id, x, y, w, h)`: maximum 255, value 0, a thumb, horizontal
    /// when `w > h`, colorized (`GAUGE.CPP:63-75`).
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut raw: Box<generated::GaugeClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::GaugeClass::construct(&mut *raw, id, x, y, w, h);
        }
        Self { raw }
    }

    pub fn set_maximum(&mut self, value: i32) -> bool {
        unsafe { generated::GaugeClass::Set_Maximum(&mut self.raw, value) != 0 }
    }

    pub fn set_value(&mut self, value: i32) -> bool {
        unsafe { generated::GaugeClass::Set_Value(&mut self.raw, value) != 0 }
    }

    pub fn pixel_to_value(&mut self, pixel: i32) -> i32 {
        unsafe { generated::GaugeClass::Pixel_To_Value(&mut self.raw, pixel) }
    }

    pub fn value_to_pixel(&mut self, value: i32) -> i32 {
        unsafe { generated::GaugeClass::Value_To_Pixel(&mut self.raw, value) }
    }

    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::GaugeClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        let mut local = *key;
        let result = unsafe { generated::GaugeClass::Action(&mut self.raw, flags, &mut local) };
        *key = local;
        result != 0
    }

    pub fn thumb_pixels(&mut self) -> i32 {
        unsafe { generated::GaugeClass::Thumb_Pixels(&mut self.raw) }
    }

    pub fn use_thumb(&mut self, on: bool) {
        unsafe { generated::GaugeClass::Use_Thumb(&mut self.raw, on as i32) }
    }

    pub fn value(&mut self) -> i32 {
        unsafe { generated::GaugeClass::Get_Value(&self.raw) }
    }

    pub fn maximum(&self) -> i32 {
        self.raw.MaxValue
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

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn flags(&self) -> u32 {
        self.raw.Flags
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

    pub fn click_diff(&self) -> i32 {
        self.raw.ClickDiff
    }
}

/// A three-color gauge: the gauge state plus the red and yellow limits
/// (`GAUGE.CPP:449-463`).
pub struct TriColorGauge {
    raw: Box<generated::TriColorGaugeClass>,
}

impl TriColorGauge {
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut raw: Box<generated::TriColorGaugeClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::TriColorGaugeClass::construct(&mut *raw, id, x, y, w, h);
        }
        Self { raw }
    }

    pub fn set_red_limit(&mut self, value: i32) -> bool {
        unsafe { generated::TriColorGaugeClass::Set_Red_Limit(&mut self.raw, value) != 0 }
    }

    pub fn set_yellow_limit(&mut self, value: i32) -> bool {
        unsafe { generated::TriColorGaugeClass::Set_Yellow_Limit(&mut self.raw, value) != 0 }
    }

    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::TriColorGaugeClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `GaugeClass::Set_Maximum` on the tri-color gauge (not overridden).
    pub fn set_maximum(&mut self, value: i32) -> bool {
        unsafe {
            generated::GaugeClass::Set_Maximum(
                &mut *(self.raw.as_mut() as *mut generated::TriColorGaugeClass
                    as *mut generated::GaugeClass),
                value,
            ) != 0
        }
    }

    /// `GaugeClass::Set_Value` on the tri-color gauge (not overridden).
    pub fn set_value(&mut self, value: i32) -> bool {
        unsafe {
            generated::GaugeClass::Set_Value(
                &mut *(self.raw.as_mut() as *mut generated::TriColorGaugeClass
                    as *mut generated::GaugeClass),
                value,
            ) != 0
        }
    }

    /// `GaugeClass::Action` on the tri-color gauge (not overridden).
    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        let mut local = *key;
        let result = unsafe {
            generated::GaugeClass::Action(
                &mut *(self.raw.as_mut() as *mut generated::TriColorGaugeClass
                    as *mut generated::GaugeClass),
                flags,
                &mut local,
            )
        };
        *key = local;
        result != 0
    }

    pub fn value(&self) -> i32 {
        self.raw.CurValue
    }

    pub fn maximum(&self) -> i32 {
        self.raw.MaxValue
    }

    pub fn red_limit(&self) -> i32 {
        self.raw.RedLimit
    }

    pub fn yellow_limit(&self) -> i32 {
        self.raw.YellowLimit
    }

    pub fn is_horizontal(&self) -> bool {
        self.raw.IsHorizontal != 0
    }

    pub fn has_thumb(&self) -> bool {
        self.raw.HasThumb != 0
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
}

// ---------------------------------------------------------------------------
// The display closure reads.
// ---------------------------------------------------------------------------

pub fn record() -> GaugeRecord {
    unsafe { *generated::gauge_record_get() }
}

pub fn reset_record() {
    unsafe { generated::gauge_record_reset() }
}

pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::gauge_mouse_set(x, y) }
}

pub fn set_seen_page(on: bool) {
    unsafe { generated::gauge_logic_page_set(on) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_gauge_td_gauge_create(id: u32, x: i32, y: i32, w: i32, h: i32) -> *mut Gauge {
    Box::into_raw(Box::new(Gauge::new(id, x, y, w, h)))
}

/// # Safety
/// `gauge` must come from `cnc_gauge_td_gauge_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_gauge_destroy(gauge: *mut Gauge) {
    if !gauge.is_null() {
        drop(Box::from_raw(gauge));
    }
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_set_maximum(gauge: *mut Gauge, value: i32) -> i32 {
    (*gauge).set_maximum(value) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_set_value(gauge: *mut Gauge, value: i32) -> i32 {
    (*gauge).set_value(value) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_pixel_to_value(gauge: *mut Gauge, pixel: i32) -> i32 {
    (*gauge).pixel_to_value(pixel)
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_value_to_pixel(gauge: *mut Gauge, value: i32) -> i32 {
    (*gauge).value_to_pixel(value)
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_draw_me(gauge: *mut Gauge, forced: i32) -> i32 {
    (*gauge).draw_me(forced != 0) as i32
}

/// # Safety
/// `gauge` and `key` must be live pointers from this crate's caller.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_action(gauge: *mut Gauge, flags: u32, key: *mut i32) -> i32 {
    (*gauge).action(flags, &mut *key) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_use_thumb(gauge: *mut Gauge, on: i32) {
    (*gauge).use_thumb(on != 0);
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_set_colorized(gauge: *mut Gauge, on: i32) {
    (*gauge).set_colorized(on != 0);
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_value(gauge: *mut Gauge) -> i32 {
    (*gauge).value()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_maximum(gauge: *mut Gauge) -> i32 {
    (*gauge).maximum()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_thumb_pixels(gauge: *mut Gauge) -> i32 {
    (*gauge).thumb_pixels()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_horizontal(gauge: *mut Gauge) -> i32 {
    (*gauge).is_horizontal() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_colorized(gauge: *mut Gauge) -> i32 {
    (*gauge).is_colorized() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_has_thumb(gauge: *mut Gauge) -> i32 {
    (*gauge).has_thumb() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_to_repaint(gauge: *mut Gauge) -> i32 {
    (*gauge).is_to_repaint() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_sticky(gauge: *mut Gauge) -> i32 {
    (*gauge).is_sticky() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_flags(gauge: *mut Gauge) -> u32 {
    (*gauge).flags()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_id(gauge: *mut Gauge) -> u32 {
    (*gauge).id()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_x(gauge: *mut Gauge) -> i32 {
    (*gauge).x()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_y(gauge: *mut Gauge) -> i32 {
    (*gauge).y()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_width(gauge: *mut Gauge) -> i32 {
    (*gauge).width()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_height(gauge: *mut Gauge) -> i32 {
    (*gauge).height()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_gauge_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_get_click_diff(gauge: *mut Gauge) -> i32 {
    (*gauge).click_diff()
}

#[no_mangle]
pub extern "C" fn cnc_gauge_td_tricolor_create(
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut TriColorGauge {
    Box::into_raw(Box::new(TriColorGauge::new(id, x, y, w, h)))
}

/// # Safety
/// `gauge` must come from `cnc_gauge_td_tricolor_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_destroy(gauge: *mut TriColorGauge) {
    if !gauge.is_null() {
        drop(Box::from_raw(gauge));
    }
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_set_red(
    gauge: *mut TriColorGauge,
    value: i32,
) -> i32 {
    (*gauge).set_red_limit(value) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_set_yellow(
    gauge: *mut TriColorGauge,
    value: i32,
) -> i32 {
    (*gauge).set_yellow_limit(value) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_set_maximum(
    gauge: *mut TriColorGauge,
    value: i32,
) -> i32 {
    (*gauge).set_maximum(value) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_set_value(
    gauge: *mut TriColorGauge,
    value: i32,
) -> i32 {
    (*gauge).set_value(value) as i32
}

/// # Safety
/// `gauge` and `key` must be live pointers from this crate's caller.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_action(
    gauge: *mut TriColorGauge,
    flags: u32,
    key: *mut i32,
) -> i32 {
    (*gauge).action(flags, &mut *key) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_draw_me(
    gauge: *mut TriColorGauge,
    forced: i32,
) -> i32 {
    (*gauge).draw_me(forced != 0) as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_value(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).value()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_maximum(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).maximum()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_red(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).red_limit()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_yellow(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).yellow_limit()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_horizontal(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).is_horizontal() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_to_repaint(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).is_to_repaint() as i32
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_id(gauge: *mut TriColorGauge) -> u32 {
    (*gauge).id()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_x(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).x()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_y(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).y()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_width(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).width()
}

/// # Safety
/// `gauge` must be a live pointer from `cnc_gauge_td_tricolor_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_gauge_td_tricolor_get_height(gauge: *mut TriColorGauge) -> i32 {
    (*gauge).height()
}

#[no_mangle]
pub extern "C" fn cnc_gauge_td_record() -> *const GaugeRecord {
    unsafe { generated::gauge_record_get() }
}

#[no_mangle]
pub extern "C" fn cnc_gauge_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_gauge_td_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_gauge_td_set_seen_page(on: i32) {
    set_seen_page(on != 0);
}
