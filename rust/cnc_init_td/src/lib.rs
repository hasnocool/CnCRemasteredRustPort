//! `INIT.CPP` from `TIBERIANDAWN/INIT.CPP`.
//!
//! Game startup: `Init_Game`, the main menu (`Select_Game`), command-line
//! parsing (`Parse_Command_Line`), the obfuscation hash (`Obfuscate` /
//! `Calculate_CRC`), `Init_Random`, title-page / colour-remap setup, heap
//! and mixfile bootstrap, and the recording save/load values.
//! Measured with `tools/measure_units.py --defines shipped`: 1192 own live
//! lines.
//!
//! The closure those lines reach is carried by
//! `cpp/extracted/init_td/initstub.h` / `initstub.cpp`, translated with the
//! unit, so both halves of the differential harness run the same closure.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

extern "C" {
    fn malloc(size: usize) -> *mut std::ffi::c_void;
    fn free(ptr: *mut std::ffi::c_void);
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut std::ffi::c_void {
    unsafe { malloc(size) }
}
pub unsafe fn free_unsafe(ptr: *mut std::ffi::c_void) {
    unsafe { free(ptr) }
}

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
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::{free_unsafe, malloc_unsafe};
    include!("generated.rs");

    /// `exit` lowered by the translator.
    pub unsafe fn cpp2rust_exit(code: i32) {
        std::process::exit(code);
    }

    /// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` (the TD
    /// `Fancy_Text_Print` variadic overload).
    #[derive(Copy, Clone)]
    pub enum VaArg {
        Int(i64),
        UInt(u64),
        Str(*const std::ffi::c_char),
        Ptr(*const std::ffi::c_void),
        Float(f64),
    }
    impl From<i32> for VaArg {
        fn from(v: i32) -> Self {
            VaArg::Int(v as i64)
        }
    }
    impl From<u32> for VaArg {
        fn from(v: u32) -> Self {
            VaArg::UInt(v as u64)
        }
    }
    impl From<i64> for VaArg {
        fn from(v: i64) -> Self {
            VaArg::Int(v)
        }
    }
    impl From<u64> for VaArg {
        fn from(v: u64) -> Self {
            VaArg::UInt(v)
        }
    }
    impl From<*const std::ffi::c_char> for VaArg {
        fn from(v: *const std::ffi::c_char) -> Self {
            VaArg::Str(v)
        }
    }
    impl From<*mut std::ffi::c_char> for VaArg {
        fn from(v: *mut std::ffi::c_char) -> Self {
            VaArg::Str(v as *const std::ffi::c_char)
        }
    }
    impl From<*mut std::ffi::c_void> for VaArg {
        fn from(v: *mut std::ffi::c_void) -> Self {
            VaArg::Ptr(v as *const std::ffi::c_void)
        }
    }
    impl From<*const std::ffi::c_void> for VaArg {
        fn from(v: *const std::ffi::c_void) -> Self {
            VaArg::Ptr(v)
        }
    }

    /// `strstr` (`cnc_support` has no substring search).
    ///
    /// # Safety
    /// Both pointers must be NUL-terminated.
    pub unsafe fn cnc_strstr(
        s: *const std::ffi::c_char,
        needle: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            if s.is_null() || needle.is_null() {
                return std::ptr::null_mut();
            }
            let hay = std::ffi::CStr::from_ptr(s).to_bytes();
            let pat = std::ffi::CStr::from_ptr(needle).to_bytes();
            if pat.is_empty() {
                return s as *mut std::ffi::c_char;
            }
            if pat.len() > hay.len() {
                return std::ptr::null_mut();
            }
            for i in 0..=(hay.len() - pat.len()) {
                if &hay[i..i + pat.len()] == pat {
                    return s.add(i) as *mut std::ffi::c_char;
                }
            }
            std::ptr::null_mut()
        }
    }

    /// `strcat`.
    ///
    /// # Safety
    /// `dst` must have room for `src`; both NUL-terminated.
    pub unsafe fn cnc_strcat(
        dst: *mut std::ffi::c_char,
        src: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            if dst.is_null() {
                return dst;
            }
            let mut end = dst;
            while *end != 0 {
                end = end.add(1);
            }
            if !src.is_null() {
                let bytes = std::ffi::CStr::from_ptr(src).to_bytes_with_nul();
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), end as *mut u8, bytes.len());
            }
            dst
        }
    }

    /// `puts`: the harness compares globals, not stdout; report success.
    ///
    /// # Safety
    /// `s` must be NUL-terminated or null.
    pub unsafe fn cnc_puts(s: *const std::ffi::c_char) -> i32 {
        let _ = s;
        0
    }

    /// `time`: fixed reading so the `srand`/`rand` path is deterministic.
    ///
    /// # Safety
    /// `t` must be null or writable for one `i64`.
    pub unsafe fn cnc_time(t: *mut i64) -> i64 {
        if !t.is_null() {
            unsafe {
                *t = 1;
            }
        }
        1
    }

    /// `strncasecmp` (ASCII).
    ///
    /// # Safety
    /// Both pointers must be readable for `n` bytes or NUL-terminated.
    pub unsafe fn strncasecmp_5(
        a: *const std::ffi::c_char,
        b: *const std::ffi::c_char,
        n: usize,
    ) -> i32 {
        unsafe {
            let mut i = 0usize;
            while i < n {
                let ca = *a.add(i);
                let cb = *b.add(i);
                if ca == 0 || cb == 0 {
                    return (ca as i32) - (cb as i32);
                }
                let d =
                    (ca as u8).to_ascii_lowercase() as i32 - (cb as u8).to_ascii_lowercase() as i32;
                if d != 0 {
                    return d;
                }
                i += 1;
            }
            0
        }
    }

    /// `strtok`: first call passes the buffer, later calls pass null.
    ///
    /// # Safety
    /// `s` must be writable and NUL-terminated on the first call.
    pub unsafe fn strtok_326(
        s: *mut std::ffi::c_char,
        delim: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            static mut SAVE: *mut std::ffi::c_char = std::ptr::null_mut();
            let mut cursor = if s.is_null() { SAVE } else { s };
            if cursor.is_null() || delim.is_null() {
                return std::ptr::null_mut();
            }
            let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
            let is_delim = |c: u8| delimiters.contains(&c);
            while *cursor != 0 && is_delim(*cursor as u8) {
                cursor = cursor.add(1);
            }
            if *cursor == 0 {
                SAVE = cursor;
                return std::ptr::null_mut();
            }
            let token = cursor;
            while *cursor != 0 && !is_delim(*cursor as u8) {
                cursor = cursor.add(1);
            }
            if *cursor == 0 {
                SAVE = cursor;
            } else {
                *cursor = 0;
                SAVE = cursor.add(1);
            }
            token
        }
    }

    /// One `sscanf` output slot (the unit's `%x` into an `int`).
    pub enum InitScanArg {
        IntPtr(*mut i32),
    }
    impl From<*mut i32> for InitScanArg {
        fn from(p: *mut i32) -> Self {
            InitScanArg::IntPtr(p)
        }
    }

    /// `sscanf(s, "%x", &x)` / `("%d")`: parse one integer.
    ///
    /// # Safety
    /// `s`/`fmt` NUL-terminated; the slot must point at a writable `i32`.
    pub unsafe fn sscanf_327(
        s: *const std::ffi::c_char,
        fmt: *const std::ffi::c_char,
        args: Box<[InitScanArg]>,
    ) -> i32 {
        unsafe {
            if s.is_null() || fmt.is_null() || args.is_empty() {
                return -1;
            }
            let text = std::ffi::CStr::from_ptr(s).to_string_lossy();
            let f = std::ffi::CStr::from_ptr(fmt).to_string_lossy();
            let trimmed = text.trim_start();
            let parsed = if f.contains('x') || f.contains('X') {
                i32::from_str_radix(trimmed.trim_start_matches('+'), 16)
                    .or_else(|_| i32::from_str_radix(trimmed, 16))
            } else {
                trimmed.parse::<i32>()
            };
            match (parsed, &args[0]) {
                (Ok(v), InitScanArg::IntPtr(p)) => {
                    **p = v;
                    1
                }
                _ => -1,
            }
        }
    }

    /// `isgraph`.
    pub unsafe fn isgraph_330(c: i32) -> i32 {
        if (0x21..=0x7e).contains(&c) {
            1
        } else {
            0
        }
    }

    static mut RAND_STATE: u32 = 1;

    /// `srand`: seed the deterministic LCG below.
    pub unsafe fn srand_319(seed: u32) {
        unsafe {
            RAND_STATE = if seed == 0 { 1 } else { seed };
        }
    }

    /// `rand`: next LCG value in `[0, 32767]`, like MSVC `rand`.
    pub unsafe fn rand_320() -> i32 {
        unsafe {
            RAND_STATE = RAND_STATE.wrapping_mul(214013).wrapping_add(2531011);
            ((RAND_STATE >> 16) & 0x7fff) as i32
        }
    }
}

pub use generated::*;

mod abi;

/// `Obfuscate` (`INIT.CPP:2275`): the shipped command-line hash.
pub fn obfuscate(s: &str) -> i64 {
    let c = std::ffi::CString::new(s).unwrap_or_default();
    unsafe { Obfuscate_325(c.as_ptr()) as i64 }
}

/// `Calculate_CRC` (`INIT.CPP:2454`) over a byte slice.
pub fn calculate_crc(data: &[u8]) -> i64 {
    unsafe { Calculate_CRC_303(data.as_ptr() as *mut std::ffi::c_void, data.len() as i32) as i64 }
}

/// `Parse_Command_Line` (`INIT.CPP:1803`) over owned arguments.
pub fn parse_command_line(args: &[String]) -> bool {
    let mut cargs: Vec<std::ffi::CString> = args
        .iter()
        .map(|a| std::ffi::CString::new(a.as_str()).unwrap_or_default())
        .collect();
    let mut argv: Vec<*mut std::ffi::c_char> = cargs
        .iter_mut()
        .map(|a| a.as_ptr() as *mut std::ffi::c_char)
        .collect();
    if argv.is_empty() {
        return unsafe { Parse_Command_Line_324(0, std::ptr::null_mut()) };
    }
    unsafe { Parse_Command_Line_324(argv.len() as i32, argv.as_mut_ptr()) }
}

/// Clear the stub recorder.
pub fn stub_reset() {
    unsafe { Stub_ResetRecord_223() }
}
