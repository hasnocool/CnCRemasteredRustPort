//! `REDALERT/STUB.CPP` -- the shipped placeholder program.
//!
//! The whole unit is two C-library includes, `void main(void)` and one
//! `printf("Run C&C.COM.\n")`. Measured with
//! `tools/measure_units.py --defines shipped`: **4 own live lines, zero
//! `*Class` names**, and no header closure at all.
//!
//! Two mechanical facts are worth naming:
//!
//! * the shipped return type is `void main`, which Clang rejects outright
//!   (`error: 'main' must return 'int'`); the extraction spells it `int main`
//!   and the body's fall-through returns zero, so printing and exiting 0 is
//!   unchanged;
//! * cpp2rust lowers a C++ `main` into a program wrapper that calls its own
//!   `cpp2rust_exit`, which is not this unit and cannot link in a library
//!   crate. The patch drops the wrapper and exposes the translated body as
//!   [`stub_main`].

use std::ffi::{c_char, CStr};
use std::io::Write;

mod generated {
    use crate::cnc_printf;
    include!("generated.rs");
}

/// `printf` with a literal format and no conversions -- the unit's only library
/// call.
///
/// The shipped call is `printf("Run C&C.COM.\n")`: no conversion specifiers and
/// no variadic arguments, so writing the format's bytes to standard output is
/// the same operation, and the return value is the same byte count. Flushing
/// matches the C library's exit-time flush for the harness that captures it.
pub unsafe fn cnc_printf(fmt: *const c_char) -> i32 {
    let bytes = unsafe { CStr::from_ptr(fmt) }.to_bytes();
    let mut out = std::io::stdout();
    let _ = out.write_all(bytes);
    let _ = out.flush();
    bytes.len() as i32
}

/// `main`: the shipped body, print one line and return zero.
pub fn run() -> i32 {
    unsafe { generated::stub_main() }
}

/// The translated `main`, for the C++ side of the differential harness.
#[no_mangle]
pub unsafe extern "C" fn cnc_stub_main() -> i32 {
    generated::stub_main()
}
