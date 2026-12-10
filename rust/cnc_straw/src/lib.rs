//! The `Straw` base class from `REDALERT/STRAW.CPP` / `STRAW.H`.
//!
//! `Straw` is the composition backbone of the whole asset pipeline: every
//! decoder (`LCWStraw`, `Base64Straw`, `SHAStraw`, ...) derives from it, and
//! chains are wired with `Get_From`. It is migrated on its own because it is the
//! one class whose *own* translation units need no derived class at all — the
//! derived filters are the part that needs the flatten-the-base work.
//!
//! The class is a chain link with two pointers and two virtuals, so the safe
//! wrapper here is deliberately thin: the chain is a linked structure the Rust
//! side owns by pointer, exactly as the C++ side does.

use std::ffi::c_void;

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

/// One link in a `Straw` chain.
///
/// The original is an abstract base with two data members and two virtuals; the
/// Rust translation keeps the same shape, so this is a raw link rather than an
/// owned node.
pub struct Straw {
    raw: generated::Straw,
}

impl Straw {
    /// A fresh, unlinked link.
    pub fn new() -> Self {
        Self {
            raw: unsafe { std::mem::zeroed() },
        }
    }

    /// Link this straw in front of `next`, unlinking `next`'s previous
    /// upstream first — exactly `Straw::Get_From`.
    pub fn get_from(&mut self, next: &mut Straw) {
        unsafe { generated::Straw::get_from_shim(&mut self.raw, &mut next.raw) };
    }

    /// Detach this link and its downstream from the chain.
    pub fn get_off(&mut self) {
        unsafe { generated::Straw::get_from_shim(&mut self.raw, std::ptr::null_mut()) };
    }

    /// `ChainTo`, the next link downstream.
    pub fn chain_to(&self) -> *const Straw {
        self.raw.ChainTo as *const Straw
    }

    /// `ChainFrom`, the next link upstream.
    pub fn chain_from(&self) -> *const Straw {
        self.raw.ChainFrom as *const Straw
    }

    /// Whether anything is linked downstream.
    pub fn has_chain_to(&self) -> bool {
        !self.raw.ChainTo.is_null()
    }

    /// The base `Get`: forward `slen` bytes downstream, or return 0 at the end
    /// of the chain.
    pub fn get(&mut self, source: &mut [u8]) -> i32 {
        unsafe { generated::Straw::get_shim(&mut self.raw, source) }
    }
}

impl Default for Straw {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `Straw::Get_From(this, next)`.
///
/// # Safety
/// Both handles must reference live `Straw` objects, or `next` may be null to
/// detach.
#[no_mangle]
pub unsafe extern "C" fn cnc_straw_get_from(this: *mut Straw, next: *mut Straw) {
    unsafe {
        generated::Straw::get_from_shim(
            &mut (*this).raw,
            if next.is_null() {
                std::ptr::null_mut()
            } else {
                next as *mut generated::Straw
            },
        )
    };
}

/// `Straw::Get(this, buffer, slen)`.
///
/// # Safety
/// `this` must be live and `buffer` writable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_straw_get(this: *mut Straw, buffer: *mut c_void, slen: i32) -> i32 {
    unsafe {
        generated::Straw::get_shim(
            &mut (*this).raw,
            std::slice::from_raw_parts_mut(buffer.cast::<u8>(), slen as usize),
        )
    }
}

/// Whether `this` has anything linked downstream.
///
/// # Safety
/// `this` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_straw_has_chain_to(this: *const Straw) -> bool {
    this.as_ref().is_some_and(|s| s.has_chain_to())
}
