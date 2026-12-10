//! The colour classes from `REDALERT/RGB.CPP` / `RGB.H` / `HSV.H` /
//! `PALETTEC.H`.
//!
//! RGB components are stored in 6 bits (`>> 2` on construction) and widened back
//! on read by replicating the top two bits, which is why `Red_Component` is
//! `(red << 2) | (red >> 6)` rather than a plain shift.
//!
//! Two extraction notes:
//!
//! * `PaletteClass::operator==` is inlined into the extraction's `palettec.h`,
//!   because the real `palettec.cpp` includes `function.h` and pulls in
//!   DirectDraw. The definition is three lines and needs neither.
//! * `RGBClass::Set` writes into `PaletteClass::CurrentPalette`, the byte array
//!   `pal.asm` declares. `cnc_palette` owns that storage now, so the generated
//!   `Set` routes its write through `cnc_palette::set_index`; the two `Raw_*`
//!   calls stay exactly where the original has them (they are no-ops on Win32,
//!   whose bodies are commented out in the source).
//! * `assign_unsafe!` in the generated code is now rewritten structurally by
//!   `tools/normalize_cpp2rust.py`; the earlier line-anchored regex missed the
//!   multi-line form this module uses.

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

    // `PaletteClass::CurrentPalette` is the `pal.asm` byte array; `cnc_palette`
    // owns that storage and the generated `Set` routes through it.
    // The generated structs' fields are private to this module, so the public
    // wrapper reads them through these helpers rather than reaching in.
    impl RGBClass {
        pub fn new_6bit(red: u8, green: u8, blue: u8) -> Self {
            Self {
                Red: red,
                Green: green,
                Blue: blue,
            }
        }
        pub fn red(&self) -> u8 {
            self.Red
        }
        pub fn green(&self) -> u8 {
            self.Green
        }
        pub fn blue(&self) -> u8 {
            self.Blue
        }
    }
    impl HSVClass {
        pub fn hue(&self) -> u8 {
            self.Hue
        }
        pub fn saturation(&self) -> u8 {
            self.Saturation
        }
        pub fn value(&self) -> u8 {
            self.Value
        }
    }
}

/// A colour in 6-bit-per-channel RGB, mirroring `RGBClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    /// Build from 8-bit channels; the original stores only the top 6 bits.
    pub fn new(red: u8, green: u8, blue: u8) -> Self {
        Self::from_generated(&generated::RGBClass::new_6bit(
            red >> 2,
            green >> 2,
            blue >> 2,
        ))
    }

    fn from_generated(value: &generated::RGBClass) -> Self {
        Self {
            red: value.red(),
            green: value.green(),
            blue: value.blue(),
        }
    }

    fn widen(component: u8) -> i32 {
        (component as i32) << 2 | (component as i32) >> 6
    }

    pub fn red_component(&self) -> i32 {
        Self::widen(self.red)
    }

    pub fn green_component(&self) -> i32 {
        Self::widen(self.green)
    }

    pub fn blue_component(&self) -> i32 {
        Self::widen(self.blue)
    }

    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::wrong_self_convention)]
    fn to_wide_generated(&self) -> generated::RGBClass {
        let mut value = unsafe { std::mem::zeroed() };
        unsafe {
            generated::RGBClass::construct_1(
                &mut value,
                self.red_component() as u8,
                self.green_component() as u8,
                self.blue_component() as u8,
            )
        };
        value
    }

    /// Convert to HSV.
    pub fn to_hsv(&self) -> Hsv {
        let value = self.to_wide_generated();
        let hsv = unsafe { generated::RGBClass::to_HSVClass_3(&value) };
        Hsv {
            hue: hsv.hue(),
            saturation: hsv.saturation(),
            value: hsv.value(),
        }
    }

    /// Total per-channel distance to another colour.
    pub fn difference(&self, other: &Rgb) -> i32 {
        let mine = self.to_wide_generated();
        let theirs = other.to_wide_generated();
        unsafe { generated::RGBClass::Difference(&mine, &theirs) }
    }

    /// `RGBClass::Set(color)`: register this colour at index `color` in the
    /// current palette, whose storage `cnc_palette` owns.
    pub fn set(&self, color: i32) {
        let value = self.to_wide_generated();
        unsafe { generated::RGBClass::Set(&value, color) };
    }
}

/// A colour in HSV, mirroring `HSVClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Hsv {
    pub hue: u8,
    pub saturation: u8,
    pub value: u8,
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_rgb_difference(
    r: i32,
    g: i32,
    b: i32,
    r2: i32,
    g2: i32,
    b2: i32,
) -> i32 {
    let a = Rgb::new(r as u8, g as u8, b as u8);
    let c = Rgb::new(r2 as u8, g2 as u8, b2 as u8);
    a.difference(&c)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_rgb_red_component(r: i32, g: i32, b: i32) -> i32 {
    Rgb::new(r as u8, g as u8, b as u8).red_component()
}

/// `RGBClass::Set`: register the colour (given as 6-bit gun values) at `color`
/// in the current palette.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_rgb_set(color: i32, r: u8, g: u8, b: u8) {
    let value = generated::RGBClass::new_6bit(r, g, b);
    generated::RGBClass::Set(&value, color);
}
