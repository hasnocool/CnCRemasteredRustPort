//! `Smart_Printf`, `Hex_Dump_Data` and `itoh` from
//! `TIBERIANDAWN/NULLDLG.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **98
//! own live lines** -- the three functions after the closing
//! `#endif` of the big `#if (0)` block (`NULLDLG.CPP:8225,8251,8335`).
//! Everything from line 54 to line 8169 sits inside `#if (0)` and is
//! compiled out of every build; that dead body (the serial/modem
//! dialogs) is kept verbatim in the extraction
//! (`cpp/extracted/nulldlg_td/nulldlg_td.cpp`) and is never
//! translated: resurrecting it would invent behaviour the shipped
//! game does not have. (The Red Alert twin `cnc_nulldlg` is the
//! mirror image: there the one live line is a `Select_Serial_Dialog`
//! stub *before* its `#if (0)` block, and these three debug printers
//! sit inside it.)
//!
//! The closure is exactly what the three live bodies reach, supplied
//! by `cpp/extracted/nulldlg_td/nulldlgtdstub.h`:
//!
//! * `Debug_Smart_Print` / `Debug_Heap_Dump` (`EXTERNS.H:71-72`,
//!   `false` in `GLOBALS.CPP:55-56`) and `Special.IsMonoEnabled`
//!   (`SPECIAL.H:160`'s `unsigned ...:1` bitfield, widened to a plain
//!   `u32` in the stub). The Rust root owns this storage, exported
//!   under the plain symbol names both sides reference, so the
//!   crate links standalone in its parity tests;
//! * `Mono_Printf` (`MONOC.H:179`): the generated definition formats
//!   through the crate-local `cnc_vsprintf` shim and forwards to the
//!   mono recorder below, exactly as the C++ stub TU does with
//!   `vsnprintf` -- one log both sides append to;
//! * `printf("%s", buf)`, routed to the C heap's own stdio by the
//!   patch-appended `cnc_printf_s` (the `cnc_startup_td` precedent).
//!
//! `Smart_Printf`'s varargs ride the crate-local `cnc_vsprintf`
//! shim (the `cnc_monoc_td` precedent), with one sharpening: the
//! shim honours the zero-padded width in `Hex_Dump_Data`'s
//! `"%05lX  "` offset format, which the shipped code reaches on
//! every dump line.
//!
//! Shipped quirks preserved verbatim (all pinned in
//! `cpp/harness/nulldlg_td_diff.cpp` and `tests/parity.rs`):
//!
//! * `Hex_Dump_Data`'s tail copies a full 16 bytes from the buffer
//!   even when fewer than 16 remain (`NULLDLG.CPP:8296`): bytes past
//!   the logical end are read but only the first `length` are
//!   printed;
//! * the offset is passed as an `int` to a `%05lX` conversion
//!   (`NULLDLG.CPP:8263,8298`);
//! * a byte prints as itself when it is nonzero and either `< 7` or
//!   `> 11` (and not 13), else `.` -- so control bytes 1-6, 12 and
//!   every byte >= 128 (negative as signed `char`, hence `< 7`)
//!   print raw, while 0, 7-11 and 13 print `.`;
//! * `itoh` emits exactly two hex digits of the low byte (the
//!   nibble loop masks with `0xF`), `"00"` for zero.
//!
//! `tools/patch_nulldlg_td_output.py` binds the three extern
//! globals, routes `printf`, and defines `Mono_Printf` over the
//! recorder; `tools/prepare_nulldlg_td.py` asserts the extraction
//! shape before cpp2rust ever sees it.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::{libcshim, postfix};

use std::ffi::{c_char, c_void, CStr};
use std::sync::Mutex;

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
    use crate::{cnc_vsprintf, VaArg};
    include!("generated.rs");
}

pub use generated::{Hex_Dump_Data_6, Smart_Printf_3, SpecialClass, itoh_7};

// ---------------------------------------------------------------------------
// The closure globals. The Rust root owns the storage, exported under
// the plain symbol names the C++ extraction object and harness TU
// reference (the `cnc_getcpu` precedent); the generated extern block
// binds its suffixed statics to the same symbols.
// ---------------------------------------------------------------------------

/// `Debug_Smart_Print` (`EXTERNS.H:72`): print everything that calls
/// `Smart_Printf`.
#[no_mangle]
pub static mut Debug_Smart_Print: bool = false;

/// `Debug_Heap_Dump` (`EXTERNS.H:71`): print when `Smart_Printf` is off.
#[no_mangle]
pub static mut Debug_Heap_Dump: bool = false;

/// `Special` (`EXTERNS.H:135`), reduced to the one field the live
/// lines reach.
#[no_mangle]
pub static mut Special: SpecialClass = SpecialClass { IsMonoEnabled: 0 };

/// `Debug_Smart_Print`'s current value.
pub fn debug_smart_print() -> bool {
    unsafe { *(&raw const Debug_Smart_Print) }
}

/// Set `Debug_Smart_Print`.
pub fn set_debug_smart_print(value: bool) {
    unsafe { *(&raw mut Debug_Smart_Print) = value };
}

/// `Debug_Heap_Dump`'s current value.
pub fn debug_heap_dump() -> bool {
    unsafe { *(&raw const Debug_Heap_Dump) }
}

/// Set `Debug_Heap_Dump`.
pub fn set_debug_heap_dump(value: bool) {
    unsafe { *(&raw mut Debug_Heap_Dump) = value };
}

/// `Special.IsMonoEnabled`'s current value.
pub fn special_mono_enabled() -> u32 {
    unsafe { (*(&raw const Special)).IsMonoEnabled }
}

/// Set `Special.IsMonoEnabled`.
pub fn set_special_mono_enabled(value: u32) {
    unsafe { (*(&raw mut Special)).IsMonoEnabled = value };
}

// ---------------------------------------------------------------------------
// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` (the `cnc_monoc_td`
// precedent). The safe wrapper takes `&[VaArg]`; the C ABI takes the
// explicit kinds/ints/strs arrays below.
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

impl From<i32> for VaArg {
    fn from(value: i32) -> Self {
        VaArg::Int(value as i64)
    }
}

impl From<u32> for VaArg {
    fn from(value: u32) -> Self {
        VaArg::UInt(value as u64)
    }
}

impl From<u64> for VaArg {
    fn from(value: u64) -> Self {
        VaArg::UInt(value)
    }
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self {
        VaArg::Str(value as *const c_char)
    }
}

impl From<*const c_char> for VaArg {
    fn from(value: *const c_char) -> Self {
        VaArg::Str(value)
    }
}

pub trait FromVaArg {
    unsafe fn from_va(arg: &VaArg) -> Self;
}

impl FromVaArg for i32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as i32,
            VaArg::UInt(v) => v as i32,
            VaArg::Str(p) => p as i64 as i32,
            VaArg::Ptr(p) => p as i64 as i32,
            VaArg::Float(v) => v as i32,
        }
    }
}

impl FromVaArg for i64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v,
            VaArg::UInt(v) => v as i64,
            VaArg::Str(p) => p as i64,
            VaArg::Ptr(p) => p as i64,
            VaArg::Float(v) => v as i64,
        }
    }
}

impl FromVaArg for u64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as u64,
            VaArg::UInt(v) => v,
            VaArg::Str(p) => p as u64,
            VaArg::Ptr(p) => p as u64,
            VaArg::Float(v) => v as u64,
        }
    }
}

impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}

unsafe fn out_write(out: *mut c_char, pos: &mut usize, byte: u8) {
    *out.add(*pos) = byte as c_char;
    *pos += 1;
}

unsafe fn digits_u64(mut value: u64, base: u64, upper: bool) -> Vec<u8> {
    if value == 0 {
        return vec![b'0'];
    }
    let mut digits = Vec::new();
    while value != 0 {
        let d = (value % base) as u8;
        digits.push(if d < 10 {
            b'0' + d
        } else if upper {
            b'A' + (d - 10)
        } else {
            b'a' + (d - 10)
        });
        value /= base;
    }
    digits.reverse();
    digits
}

unsafe fn write_padded(
    out: *mut c_char,
    pos: &mut usize,
    body: &[u8],
    width: usize,
    zero_pad: bool,
    left: bool,
    sign: Option<u8>,
) {
    let total = body.len() + usize::from(sign.is_some());
    let pad = width.saturating_sub(total);
    if !left && !zero_pad {
        for _ in 0..pad {
            out_write(out, pos, b' ');
        }
    }
    if let Some(s) = sign {
        out_write(out, pos, s);
    }
    if !left && zero_pad {
        for _ in 0..pad {
            out_write(out, pos, b'0');
        }
    }
    for b in body {
        out_write(out, pos, *b);
    }
    if left {
        for _ in 0..pad {
            out_write(out, pos, b' ');
        }
    }
}

/// The `vsprintf` the `Smart_Printf` body calls. Supports `%d`, `%i`,
/// `%u`, `%x`, `%X`, `%c`, `%s` (each with optional `0`/`-` flags,
/// width and `l`), with `%%`.
///
/// # Safety
/// `dest` must have room for the result; `fmt` NUL-terminated; `args`
/// must carry one `VaArg` per conversion.
#[no_mangle]
pub unsafe extern "C" fn cnc_vsprintf(
    dest: *mut c_char,
    fmt: *const c_char,
    args: *const VaArg,
) -> i32 {
    let mut pos = 0usize;
    let mut argi = 0usize;
    let mut i = 0usize;
    loop {
        let byte = *fmt.add(i) as u8;
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            out_write(dest, &mut pos, byte);
            i += 1;
            continue;
        }
        i += 1;
        if *fmt.add(i) as u8 == b'%' {
            out_write(dest, &mut pos, b'%');
            i += 1;
            continue;
        }
        let mut zero_pad = false;
        let mut left = false;
        loop {
            match *fmt.add(i) as u8 {
                b'0' => {
                    zero_pad = true;
                    i += 1;
                }
                b'-' => {
                    left = true;
                    i += 1;
                }
                _ => break,
            }
        }
        let mut width = 0usize;
        while (*fmt.add(i) as u8).is_ascii_digit() {
            width = width * 10 + (*fmt.add(i) as u8 - b'0') as usize;
            i += 1;
        }
        while *fmt.add(i) as u8 == b'l' {
            i += 1;
        }
        let spec = *fmt.add(i) as u8;
        i += 1;
        let arg = if args.is_null() {
            VaArg::Int(0)
        } else {
            *args.add(argi)
        };
        argi += 1;
        match spec {
            b'd' | b'i' => {
                let value = <i64 as FromVaArg>::from_va(&arg);
                let (sign, magnitude) = if value < 0 {
                    (Some(b'-'), (value as i128).unsigned_abs() as u64)
                } else {
                    (None, value as u64)
                };
                let digits = digits_u64(magnitude, 10, false);
                write_padded(dest, &mut pos, &digits, width, zero_pad, left, sign);
            }
            b'u' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                let digits = digits_u64(value, 10, false);
                write_padded(dest, &mut pos, &digits, width, zero_pad, left, None);
            }
            b'x' | b'X' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                let digits = digits_u64(value, 16, spec == b'X');
                write_padded(dest, &mut pos, &digits, width, zero_pad, left, None);
            }
            b'c' => {
                let value = <i32 as FromVaArg>::from_va(&arg) as u8;
                write_padded(dest, &mut pos, &[value], width, false, left, None);
            }
            b's' => {
                let text = <*const c_char as FromVaArg>::from_va(&arg);
                let bytes: &[u8] = if text.is_null() {
                    &[]
                } else {
                    CStr::from_ptr(text).to_bytes()
                };
                write_padded(dest, &mut pos, bytes, width, false, left, None);
            }
            _ => {
                out_write(dest, &mut pos, b'%');
                out_write(dest, &mut pos, spec);
            }
        }
    }
    *dest.add(pos) = 0;
    pos as i32
}

fn va_args(
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) -> Box<[VaArg]> {
    let mut args = Vec::new();
    for i in 0..n.max(0) as usize {
        args.push(match unsafe { *kinds.add(i) } {
            1 => VaArg::UInt(unsafe { *ints.add(i) } as u64),
            2 => VaArg::Str(unsafe { *strs.add(i) }),
            3 => VaArg::Float(f64::from_bits(unsafe { *ints.add(i) } as u64)),
            _ => VaArg::Int(unsafe { *ints.add(i) }),
        });
    }
    args.into_boxed_slice()
}

// ---------------------------------------------------------------------------
// The mono recorder: the one log the C++ stub TU's `Mono_Printf` and
// the generated `Mono_Printf_5` both append to (the `combuf_td`
// precedent). Bytes, not text: `Hex_Dump_Data` routes raw byte
// 0xB3 through here.
// ---------------------------------------------------------------------------

static MONO_LOG: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Clear the mono recorder.
pub fn mono_log_reset() {
    MONO_LOG.lock().unwrap().clear();
}

/// The recorded mono output, byte for byte.
pub fn mono_log_bytes() -> Vec<u8> {
    MONO_LOG.lock().unwrap().clone()
}

/// Append `text` (NUL-terminated) to the mono log; returns its length.
///
/// # Safety
/// `text` must be NUL-terminated or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_mono_printf_text(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    let bytes = CStr::from_ptr(text).to_bytes();
    MONO_LOG.lock().unwrap().extend_from_slice(bytes);
    bytes.len() as i32
}

/// Clear the mono log.
///
/// # Safety
/// No concurrent calls.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_mono_log_reset() {
    mono_log_reset();
}

/// Copy the mono log into `out` (NUL-terminated when there is room);
/// returns the log length in bytes.
///
/// # Safety
/// `out` must hold `cap` bytes when non-null.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_mono_log_copy(out: *mut c_char, cap: i32) -> i32 {
    let log = mono_log_bytes();
    if !out.is_null() && cap > 0 {
        let n = std::cmp::min(log.len(), (cap - 1) as usize);
        std::ptr::copy_nonoverlapping(log.as_ptr(), out as *mut u8, n);
        *out.add(n) = 0;
    }
    log.len() as i32
}

// ---------------------------------------------------------------------------
// The safe wrappers.
// ---------------------------------------------------------------------------

/// `Smart_Printf` (`NULLDLG.CPP:8225`): format into a 501-byte buffer
/// with `vsprintf`, then route it by the debug flags -- mono when
/// `Debug_Smart_Print && Special.IsMonoEnabled`, `printf` when
/// `Debug_Smart_Print` alone or when only `Debug_Heap_Dump` is set,
/// nowhere otherwise.
///
/// # Safety
/// `format` must be NUL-terminated and `args` must carry one
/// `VaArg` per conversion in it.
pub unsafe fn smart_printf(format: *const c_char, args: &[VaArg]) {
    let boxed: Box<[VaArg]> = args.iter().cloned().collect::<Vec<_>>().into_boxed_slice();
    generated::Smart_Printf_3(format as *mut c_char, boxed);
}

/// `Hex_Dump_Data` (`NULLDLG.CPP:8251`): dump `length` bytes through
/// `Smart_Printf`, 16 per line. The shipped tail copy reads a full
/// 16 bytes past the logical end, so `buffer` must stay readable
/// for 16 bytes past `buffer + length` whenever `length` is not a
/// multiple of 16.
///
/// # Safety
/// `buffer` must be readable as above.
pub unsafe fn hex_dump_data(buffer: *mut c_char, length: i32) {
    generated::Hex_Dump_Data_6(buffer, length);
}

/// `itoh` (`NULLDLG.CPP:8335`): write two hex digits of `i`'s low
/// byte plus a NUL to `s`.
///
/// # Safety
/// `s` must hold at least 3 bytes.
pub unsafe fn itoh(i: i32, s: *mut c_char) {
    generated::itoh_7(i, s);
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Smart_Printf`. `kinds`: 0 = `i64` from `ints`, 1 = `u64` from
/// `ints`, 2 = string from `strs`, 3 = `f64` bits from `ints`.
///
/// # Safety
/// `fmt` NUL-terminated; the arrays carry `n` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_smart_printf(
    fmt: *const c_char,
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) {
    generated::Smart_Printf_3(fmt as *mut c_char, va_args(kinds, ints, strs, n));
}

/// `Hex_Dump_Data`.
///
/// # Safety
/// `buffer` must stay readable 16 bytes past its logical end when
/// `length` is not a multiple of 16 (the shipped tail copy).
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_hex_dump_data(buffer: *mut c_char, length: i32) {
    generated::Hex_Dump_Data_6(buffer, length);
}

/// `itoh`.
///
/// # Safety
/// `s` must hold at least 3 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_itoh(i: i32, s: *mut c_char) {
    generated::itoh_7(i, s);
}

/// Set `Debug_Smart_Print` (`EXTERNS.H:72`).
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_set_debug_smart_print(value: i32) {
    set_debug_smart_print(value != 0);
}

/// Read `Debug_Smart_Print`.
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_get_debug_smart_print() -> i32 {
    debug_smart_print() as i32
}

/// Set `Debug_Heap_Dump` (`EXTERNS.H:71`).
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_set_debug_heap_dump(value: i32) {
    set_debug_heap_dump(value != 0);
}

/// Read `Debug_Heap_Dump`.
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_get_debug_heap_dump() -> i32 {
    debug_heap_dump() as i32
}

/// Set `Special.IsMonoEnabled` (`SPECIAL.H:160`).
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_set_special_mono_enabled(value: u32) {
    set_special_mono_enabled(value);
}

/// Read `Special.IsMonoEnabled`.
///
/// # Safety
/// No concurrent mutable access to shared state may occur during the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_td_get_special_mono_enabled() -> u32 {
    special_mono_enabled()
}
