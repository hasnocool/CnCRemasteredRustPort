//! Parity pins for `OutputDebugStringW95` (`REDALERT/W95TRACE.CPP`),
//! read off the shipped source. The C++ differential harness
//! (`cpp/harness/w95trace_diff.cpp`) compares the same behaviour
//! against the extraction.
//!
//! The shipped implementation is `#if 0` (`W95TRACE.CPP:29-125`), so
//! the observable contract is exactly this: callable with any format
//! string (including null) and any variadic tail, returns nothing,
//! touches nothing. These pins assert the calls complete normally.

use cnc_w95trace::output_debug_string_w95;
use std::ffi::c_char;

#[test]
fn null_format_is_noop() {
    output_debug_string_w95(std::ptr::null());
}

#[test]
fn empty_and_format_strings_are_noop() {
    output_debug_string_w95(c"".as_ptr());
    output_debug_string_w95(c"plain trace\n".as_ptr());
    output_debug_string_w95(c"value=%d name=%s f=%f\n".as_ptr());
    // A long string the dead `#if 0` body would have truncated at 500
    // chars (W95TRACE.CPP:42,51) -- live behaviour stays a no-op.
    let long = "x".repeat(4096);
    let mut bytes = long.into_bytes();
    bytes.push(0);
    output_debug_string_w95(bytes.as_ptr() as *const c_char);
}

#[test]
fn c_abi_entry_is_noop() {
    unsafe {
        cnc_w95trace::cnc_w95trace_output_debug_string_w95(std::ptr::null());
        cnc_w95trace::cnc_w95trace_output_debug_string_w95(c"via C ABI %d\n".as_ptr());
    }
}
