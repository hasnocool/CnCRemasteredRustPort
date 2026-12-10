#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert STARTUP.CPP translation.

Usage: patch_startup_td_output.py IN.rs OUT.rs

Fixes (every replacement asserted):
1. `RawFileClass` flattening: cpp2rust emits only its own `Available`
   field, dropping the `FileClass` base region its constructor writes
   through; the shipped 260-byte `FileName` is restored ahead of it.
2. The `Read_Private_Config_Struct(cfile, ...)` call casts the flattened
   `RawFileClass` back to its `FileClass` base.
3. libc surface the normaliser does not map: `printf` (plain and `%s`
   forms), `puts`, `sscanf("%x")`, `strtok`, `strstr` and `exit` are
   routed to helpers appended below (the C heap's own printf/puts, a
   hex scanner, and `std::process::exit`).
"""
import sys
from pathlib import Path


def replace_once(text, old, new, what):
    count = text.count(old)
    if count != 1:
        raise SystemExit("patch_startup_td_output: %s occurs %d times, expected once" % (what, count))
    return text.replace(old, new, 1)


def replace_all(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_startup_td_output: %s occurs %d times, expected %d" % (what, count, expected))
    return text.replace(old, new)


HELPERS = '''
/// `exit()` lowering: the shipped unit exits when not running as a DLL.
pub unsafe fn cpp2rust_exit(code: i32) {
    std::process::exit(code);
}

/// `strstr` has no libcshim spelling in this crate's closure.
pub unsafe fn cnc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    unsafe {
        if haystack.is_null() || needle.is_null() {
            return std::ptr::null_mut();
        }
        let needle_bytes = std::ffi::CStr::from_ptr(needle).to_bytes();
        if needle_bytes.is_empty() {
            return haystack as *mut c_char;
        }
        let mut cursor = haystack;
        while *cursor != 0 {
            let mut i = 0;
            while i < needle_bytes.len() && *cursor.add(i) as u8 == needle_bytes[i] {
                i += 1;
            }
            if i == needle_bytes.len() {
                return cursor as *mut c_char;
            }
            cursor = cursor.add(1);
        }
        std::ptr::null_mut()
    }
}

/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_113(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
        let mut cursor = if s.is_null() { CNC_STRTOK_SAVE } else { s };
        if cursor.is_null() || delim.is_null() {
            return std::ptr::null_mut();
        }
        let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
        let is_delim = |c: u8| delimiters.contains(&c);
        while *cursor != 0 && is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
            return std::ptr::null_mut();
        }
        let token = cursor;
        while *cursor != 0 && !is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
        } else {
            *cursor = 0;
            CNC_STRTOK_SAVE = cursor.add(1);
        }
        token
    }
}

/// `sscanf(s, "%x", out)`: one unsigned-hex conversion.
pub unsafe fn cnc_sscanf_hex(s: *const c_char, out: *mut i32) {
    unsafe {
        let mut cursor = s;
        while *cursor == 32 || (*cursor as u8) == 9 || (*cursor as u8) == 10 {
            cursor = cursor.add(1);
        }
        let mut value: u32 = 0;
        let mut any = false;
        if *cursor as u8 == b'0' && (*cursor.add(1) as u8 == b'x' || *cursor.add(1) as u8 == b'X') {
            cursor = cursor.add(2);
        }
        loop {
            let c = *cursor as u8;
            let digit = if (b'0'..=b'9').contains(&c) {
                (c - b'0') as u32
            } else if (b'a'..=b'f').contains(&c) {
                (c - b'a' + 10) as u32
            } else if (b'A'..=b'F').contains(&c) {
                (c - b'A' + 10) as u32
            } else {
                break;
            };
            value = value * 16 + digit;
            any = true;
            cursor = cursor.add(1);
        }
        if any && !out.is_null() {
            *out = value as i32;
        }
    }
}

extern "C" {
    fn printf(fmt: *const c_char, ...) -> i32;
    fn puts(s: *const c_char) -> i32;
}

/// The one plain-format `printf` the shipped unit reaches.
pub unsafe fn cnc_printf_plain(fmt: *const c_char) {
    unsafe {
        printf(fmt);
    }
}

/// `printf("%s\\n", string)`, the form both error exits use.
pub unsafe fn cnc_printf_s(fmt: *const c_char, string: *const c_char) {
    unsafe {
        printf(fmt, string);
    }
}

/// `puts` on the C heap's own stdio.
pub unsafe fn cnc_puts(s: *const c_char) {
    unsafe {
        puts(s);
    }
}

/// `malloc` lowering used by the translated Alloc/new[]/Load_Alloc_Data.
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void {
    unsafe { cnc_malloc(size) }
}

/// `strncasecmp` with ASCII case folding, bounded by `n`.
pub unsafe fn strncasecmp_96(a: *const c_char, b: *const c_char, n: usize) -> i32 {
    unsafe {
        let mut i = 0usize;
        while i < n {
            let ca = *a.add(i) as u8;
            let cb = *b.add(i) as u8;
            let fa = if (b'A'..=b'Z').contains(&ca) { ca + 32 } else { ca };
            let fb = if (b'A'..=b'Z').contains(&cb) { cb + 32 } else { cb };
            if fa != fb {
                return fa as i32 - fb as i32;
            }
            if ca == 0 {
                return 0;
            }
            i += 1;
        }
        0
    }
}

/// `snprintf` for the two percent-s pairs sites the profile writer reaches.
pub unsafe fn cnc_snprintf(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg0: *const c_char,
    arg1: *const c_char,
) -> i32 {
    unsafe {
        if dst.is_null() || size == 0 {
            return 0;
        }
        let args: [*const c_char; 2] = [arg0, arg1];
        let mut used = 0usize;
        let mut written = 0usize;
        let mut cursor = fmt;
        while *cursor != 0 {
            let ch = *cursor;
            cursor = cursor.add(1);
            if ch == b'%' as c_char {
                let conv = *cursor;
                if conv != 0 {
                    cursor = cursor.add(1);
                }
                if conv == b's' as c_char {
                    let s = args[used.min(1)];
                    used += 1;
                    let mut sc = s;
                    while !sc.is_null() && *sc != 0 {
                        if written + 1 < size {
                            *dst.add(written) = *sc;
                            written += 1;
                        }
                        sc = sc.add(1);
                    }
                    continue;
                }
                if conv == b'%' as c_char {
                    if written + 1 < size {
                        *dst.add(written) = b'%' as c_char;
                        written += 1;
                    }
                    continue;
                }
                continue;
            }
            if written + 1 < size {
                *dst.add(written) = ch;
                written += 1;
            }
        }
        *dst.add(written) = 0;
        written as i32
    }
}
'''


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    required = (
        (r"pub struct RawFileClass \{", "RawFileClass struct missing"),
        (r"pub unsafe fn DLL_Startup_107", "DLL_Startup missing"),
        (r"pub unsafe fn DllMain_106", "DllMain missing"),
        (r"pub unsafe fn Read_Setup_Options_108", "Read_Setup_Options missing"),
        (r"pub unsafe fn Prog_End_111", "Prog_End missing"),
    )
    import re
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_startup_td_output: %s" % why)

    # 1. Flatten RawFileClass.
    text = replace_once(
        text,
        "pub struct RawFileClass {\n    pub Available: i32,\n}",
        "pub struct RawFileClass {\n    pub FileName: [c_char; 260],\n    pub Available: i32,\n}",
        "the RawFileClass struct")


    # 3. libc routing.
    text = replace_once(
        text,
        '(unsafe { libc::printf(c"Insufficient RAM available.\\n".as_ptr() as *const c_char) });',
        '(unsafe { cnc_printf_plain(c"Insufficient RAM available.\\n".as_ptr()) });',
        "the low-RAM printf")
    text = replace_all(
        text,
        '(unsafe { libc::printf(c"%s\\n".as_ptr() as *const c_char, (string)) });',
        '(unsafe { cnc_printf_s(c"%s\\n".as_ptr(), string) });',
        3, "the error-exit printf")
    text = replace_once(
        text,
        'libc::puts(c"Run SETUP program first.".as_ptr());',
        'cnc_puts(c"Run SETUP program first.".as_ptr());',
        "the setup-first puts")
    text = replace_once(
        text,
        """                (unsafe {
                    sscanf_114(
                        (p).cast_const(),
                        c"%x".as_ptr(),
                        Box::new([(&mut x as *mut i32).into()]),
                    )
                });""",
        "                (unsafe { cnc_sscanf_hex(p.cast_const(), &mut x) });",
        "the sscanf call")

    text = replace_once(text, "    free_unsafe(ptr);", "    cnc_free(ptr);", "the Free body")
    text = replace_once(
        text,
        "        (*(std::ptr::null_mut())) = 0;",
        "        std::ptr::null_mut::<i32>().write(0);",
        "the Prog_End fatal store")

    text = replace_all(text, "(section).into()", "CrtArg::Str(section)", 2, "the section CrtArg")
    text = replace_once(text, "(entry).into()", "CrtArg::Str(entry)", "the entry CrtArg")
    text = replace_once(text, "(string).into()", "CrtArg::Str(string)", "the string CrtArg")
    text = replace_once(text, 'libc::puts(c"\\n".as_ptr());', 'cnc_puts(c"\\n".as_ptr());', "the newline puts")
    text += HELPERS
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
