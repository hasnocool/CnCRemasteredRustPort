use std::ffi::{c_char};

/// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` at the
/// `OutputDebugStringW95` call sites; the shipped body is `#if 0`, so
/// the translation never reads them.
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
}
pub unsafe fn OutputDebugStringW95_0(mut _a0: *const c_char, __args: Box<[VaArg]>) {}
pub unsafe fn __cpp2rust_init_globals() {}
