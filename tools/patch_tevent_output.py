#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/TEVENT.CPP (cnc_tevent).

The normaliser leaves `strtok` undefined; the saved-cursor helper
below restores the C semantics `Read_INI` relies on (successive
`strtok(NULL, ",")` calls walk one buffer). Everything else the
translation needs (LazyCell globals, CDTimerClass/CCPtr mirrors) is
already in the generated module via the stub TU.

Usage: patch_tevent_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_tevent_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "strtok_23(" not in text:
        raise SystemExit("patch_tevent_output: strtok_23 call sites missing")

    text += '''
/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_23(s: *mut c_char, delim: *const c_char) -> *mut c_char {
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
'''
    # cpp2rust mis-translates `ptr->Class == Team` (CCPtr equality):
    # the generated snippet is truncated/unbalanced. Compare the
    # wrapped pointers directly, as the header's operator== does.
    old = """                                if ((unsafe {
                                    ((*ptr).Clas)) == ((*this).Team)
                                }) && (unsafe {
                                    TeamClass::Is_Empty(&raw const (*(ptr).cast_const()))
                                })) && ((*ptr).IsLeaveMap)"""
    new = """                                if (((*ptr).Class.Ptr_) == ((*this).Team.Ptr_))
                                    && (unsafe {
                                        TeamClass::Is_Empty(&raw const (*(ptr).cast_const()))
                                    })
                                    && ((*ptr).IsLeaveMap)"""
    if text.count(old) != 1:
        raise SystemExit("patch_tevent_output: broken CCPtr compare not found once")
    text = text.replace(old, new, 1)

    # Conquer_Clip_Text_Print's snprintf("%s", text): route to cnc_sprintf.
    text = replace_n(text,
        """            cnc_snprintf(
                (*record_6_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 64]>() as usize,
                c"%s".as_ptr() as *const c_char,
                (text),
            )""",
        """            cnc_sprintf(
                (*record_6_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )""",
        1, "snprintf %s site")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
