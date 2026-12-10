//! The `fixed` class from `REDALERT/FIXED.CPP` / `FIXED.H`.
//!
//! Fixed point uses 16 fractional bits and stores the value as an
//! `unsigned int`, so the whole type is 32-bit Win32 by construction. Two
//! pre-passes / fixes were needed:
//!
//! * `unsigned __int64` (the MSVC spelling for the 64-bit intermediate product)
//!   becomes `uint64_t` (`tools/prepare_fixed.py`), so the widening multiply is
//!   explicit rather than host-dependent.
//! * `operator<<=` / `operator>>=` shift by a runtime count, which is an x86
//!   `shl`/`shr` (count masked to five bits) in the original and a debug-mode
//!   panic in Rust; `tools/patch_fixed_output.py` switches them to
//!   `wrapping_shl` / `wrapping_shr`.
//!
//! Everything else already uses `wrapping_*` arithmetic. See
//! `docs/hybrid-migration.md`.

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
    use cnc_support::libcshim::*;
    include!("generated.rs");

    // cpp2rust drops the `libcc2rs` runtime traits that carried `operator<`,
    // `operator==` and copy construction for this type. Re-add them in terms of
    // the same 32-bit `Raw` field the original operators compared, so the
    // generated call sites compile and behave identically.
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}

    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}

    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }

    impl fixed {
        /// The 32-bit stored value, for the wrapper's `raw()` accessor.
        pub fn raw_bits(this: *const Self) -> u32 {
            unsafe { (*this).Data.Raw }
        }
    }
}

/// 32.32-with-16-fractional-bits fixed point value, mirroring `fixed`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Fixed {
    raw: generated::fixed,
}

impl Fixed {
    pub const PRECISION: u32 = 1 << 16;

    /// `fixed(numerator, denominator)`.
    pub fn new(numerator: i32, denominator: i32) -> Self {
        let mut raw = <generated::fixed as Default>::default();
        unsafe { generated::fixed::construct_5(&mut raw, numerator, denominator) };
        Self { raw }
    }

    /// From an integer value.
    pub fn from_int(value: i32) -> Self {
        let mut raw = <generated::fixed as Default>::default();
        unsafe { generated::fixed::construct_1(&mut raw, value) };
        Self { raw }
    }

    /// From an ASCII image. The original takes a NUL-terminated C string, so the
    /// byte slice is copied into a buffer with a terminator.
    pub fn parse(ascii: &[u8]) -> Self {
        let mut text = ascii.to_vec();
        text.push(0);
        let mut raw = <generated::fixed as Default>::default();
        unsafe { generated::fixed::construct_4(&mut raw, text.as_ptr().cast()) };
        Self { raw }
    }

    /// Raw 32-bit representation.
    pub fn raw(&self) -> u32 {
        generated::fixed::raw_bits(&self.raw)
    }

    /// Convert to integer, rounding to nearest as the original does.
    pub fn to_int(&self) -> u32 {
        unsafe { generated::fixed::to_u32(&self.raw) }
    }
}

impl std::ops::Mul for Fixed {
    type Output = Fixed;
    fn mul(self, rvalue: Fixed) -> Fixed {
        let mut out = self;
        unsafe { generated::fixed::operator_mul_assign_9(&mut out.raw, &rvalue.raw) };
        out
    }
}

impl std::ops::Div for Fixed {
    type Output = Fixed;
    fn div(self, rvalue: Fixed) -> Fixed {
        let mut out = self;
        unsafe { generated::fixed::operator_div_assign_11(&mut out.raw, &rvalue.raw) };
        out
    }
}

impl std::ops::Add for Fixed {
    type Output = Fixed;
    fn add(self, rvalue: Fixed) -> Fixed {
        let mut out = self;
        unsafe { generated::fixed::operator_add_assign(&mut out.raw, &rvalue.raw) };
        out
    }
}

impl std::ops::Sub for Fixed {
    type Output = Fixed;
    fn sub(self, rvalue: Fixed) -> Fixed {
        let mut out = self;
        unsafe { generated::fixed::operator_sub_assign(&mut out.raw, &rvalue.raw) };
        out
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
//
// The C++ `fixed` class is one 32-bit word, and so is this struct, so the two
// can be passed by pointer to the same buffers.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fixed_mul(a: *const Fixed, b: *const Fixed, out: *mut Fixed) {
    unsafe {
        let lhs = std::ptr::read(a);
        let rhs = std::ptr::read(b);
        out.write(lhs * rhs);
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fixed_div(a: *const Fixed, b: *const Fixed, out: *mut Fixed) {
    unsafe {
        let lhs = std::ptr::read(a);
        let rhs = std::ptr::read(b);
        out.write(lhs / rhs);
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_fixed_to_int(a: *const Fixed) -> u32 {
    unsafe { (*a).to_int() }
}
