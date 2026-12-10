//! `HSVClass` and its conversion to RGB, from `REDALERT/HSV.CPP` / `HSV.H`.
//!
//! The conversion `operator RGBClass()` is *declared* in `hsv.h` but *defined* in
//! `rgb.cpp`, so this module's extraction carries a second copy of `rgb.cpp`.
//! `HSVClass::Set` is that conversion followed by the palette write; the palette
//! storage lives in `cnc_palette` (it was the `CurrentPalette[]` byte array in
//! `pal.asm`), so `tools/patch_hsv_output.py` restores `Set` with the write
//! routed through `cnc_palette::set_index`.
//!
//! `cnc_rgb` is the same conversion in the other direction.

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

    // The generated structs' fields are private to this module.
    impl HSVClass {
        pub fn new(hue: u8, saturation: u8, value: u8) -> Self {
            Self {
                Hue: hue,
                Saturation: saturation,
                Value: value,
            }
        }
        pub fn hue(&self) -> u8 {
            self.Hue
        }
        pub fn saturation(&self) -> u8 {
            self.Saturation
        }
        pub fn value(&self) -> u8 {
            self.Value
        }
        pub fn hue_component(&self) -> i32 {
            unsafe { Self::Hue_Component(self) }
        }
        pub fn saturation_component(&self) -> i32 {
            unsafe { Self::Saturation_Component(self) }
        }
        pub fn value_component(&self) -> i32 {
            unsafe { Self::Value_Component(self) }
        }
        pub fn to_rgb(&self) -> crate::Rgb {
            crate::Rgb::from_generated(&unsafe { Self::to_RGBClass_3(self) })
        }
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

impl Hsv {
    pub fn new(hue: u8, saturation: u8, value: u8) -> Self {
        Self::from_generated(&generated::HSVClass::new(hue, saturation, value))
    }

    fn from_generated(value: &generated::HSVClass) -> Self {
        Self {
            hue: value.hue(),
            saturation: value.saturation(),
            value: value.value(),
        }
    }

    pub fn hue_component(&self) -> i32 {
        self.to_generated().hue_component()
    }

    pub fn saturation_component(&self) -> i32 {
        self.to_generated().saturation_component()
    }

    pub fn value_component(&self) -> i32 {
        self.to_generated().value_component()
    }

    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::wrong_self_convention)]
    fn to_generated(&self) -> generated::HSVClass {
        generated::HSVClass::new(self.hue, self.saturation, self.value)
    }

    /// Convert to RGB. The original returns an `RGBClass` by value; the stored
    /// channels are 6 bits each, exactly as `cnc_rgb` stores them.
    pub fn to_rgb(&self) -> Rgb {
        self.to_generated().to_rgb()
    }

    /// `HSVClass::Set(color)`: convert to RGB and register the colour at index
    /// `color` in the current palette, whose storage `cnc_palette` owns.
    pub fn set(&self, color: i32) {
        let raw = self.to_generated();
        unsafe { generated::HSVClass::Set(&raw, color) };
    }
}

/// A colour in 6-bit-per-channel RGB, the result of [`Hsv::to_rgb`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    pub fn from_generated(value: &generated::RGBClass) -> Self {
        Self {
            red: value.red(),
            green: value.green(),
            blue: value.blue(),
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CncRgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_hsv_to_rgb(hue: u8, saturation: u8, value: u8) -> CncRgb {
    let rgb = Hsv::new(hue, saturation, value).to_rgb();
    CncRgb {
        red: rgb.red,
        green: rgb.green,
        blue: rgb.blue,
    }
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_hsv_value_component(hue: u8, saturation: u8, value: u8) -> i32 {
    Hsv::new(hue, saturation, value).value_component()
}

/// `HSVClass::Set`: convert to RGB and register the colour at `color` in the
/// current palette.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_hsv_set(hue: u8, saturation: u8, value: u8, color: i32) {
    Hsv::new(hue, saturation, value).set(color);
}
