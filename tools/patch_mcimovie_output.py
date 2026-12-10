#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MCIMOVIE.CPP (cnc_mcimovie).

  * widens MCIMovie's fields for the crate ABI snapshot;
  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call sites
    share the suffixes);
  * reroutes the stub's two snprintf("%d") sites to cnc_sprintf and
    free_unsafe to cnc_free;
  * makes SizeDestination/AttachWindow public for the harness.
  * Win32 width pin: LONG is 32-bit, so the restored POINT/RECT fields
    are i32 (prepare pins mWidth/mHeight/GetWidth/GetHeight in the
    header). SizeDestination's RECT-as-POINT cast + offset(1) then
    lands on right/bottom exactly as in Win32 (POINT is 8 bytes).

Usage: patch_mcimovie_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mcimovie_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Widen MCIMovie fields (scoped to its struct).
    m = re.search(r"pub struct MCIMovie \{.*?\n\}\n", text, re.S)
    if m is None:
        raise SystemExit("patch_mcimovie_output: MCIMovie struct not found")
    body = m.group(0)
    widened, n = re.subn(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", body)
    if n != 8:
        raise SystemExit("patch_mcimovie_output: widened %d fields, want 8" % n)
    text = text[:m.start()] + widened + text[m.end():]

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_MCIMOVIE_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("mciSendCommand", "mciGetErrorString", "GetClientRect",
                 "ClientToScreen"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("free_unsafe(", "cnc_free(")
    text = replace_n(text, "(Default::default() as u64)", "(0_u64)", 8,
                     "Default::default() as u64 casts")
    # cpp2rust drops the win32shim <windows.h> C structs; restore the
    # POINT/RECT layouts SizeDestination casts between.
    text = replace_n(text,
        "use std::ffi::{c_char, c_void};\n",
        "use std::ffi::{c_char, c_void};\n"
        "#[repr(C)]\n#[derive(Copy, Clone, Default)]\n"
        "pub struct tagPOINT {\n    pub x: i32,\n    pub y: i32,\n}\n"
        "pub type POINT = tagPOINT;\n"
        "#[repr(C)]\n#[derive(Copy, Clone, Default)]\n"
        "pub struct tagRECT {\n    pub left: i32,\n    pub top: i32,\n    pub right: i32,\n    pub bottom: i32,\n}\n"
        "pub type RECT = tagRECT;\n",
        1, "POINT/RECT definitions")

    # Stub recorder ints land in the pinned i32 RECT/POINT fields.
    for field in ("WhereLeft", "WhereTop", "WhereRight", "WhereBottom",
                  "ClientLeft", "ClientTop", "ClientRight", "ClientBottom",
                  "ScreenOffX", "ScreenOffY"):
        text = replace_n(text, ".%s as i64" % field, ".%s as i32" % field, 1,
                         "%s cast" % field)

    # snprintf("%d") sites -> cnc_sprintf (both stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"MCIERR %%d".as_ptr(), '
                'Box::new([CrtArg::Signed((wError as i32) as i64)]))' % m.group(1))
    text, n = re.subn(
        r"cnc_snprintf\(\s*([^,]+(?:\n[^,]*)*?),\s*(::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize|\(cchText as usize\) as usize),\s*c\"MCIERR %d\"\.as_ptr\(\) as \*const c_char,\s*\(wError as i32\),\s*\)",
        _sprintf_repl,
        text)
    if n != 2:
        raise SystemExit("patch_mcimovie_output: snprintf sites patched %d, want 2" % n)

    text = text.replace("unsafe fn SizeDestination(this: *mut Self)",
                        "pub unsafe fn SizeDestination(this: *mut Self)", 1)
    text = text.replace("unsafe fn AttachWindow(this: *mut Self",
                        "pub unsafe fn AttachWindow(this: *mut Self", 1)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
