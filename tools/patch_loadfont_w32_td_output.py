#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/LOADFONT.CPP (cnc_loadfont_w32_td).

`libc::fopen/fclose` and `::libc::FILE` mapped onto the cnc_support
libcshim cnc_f* wrappers (FILE* becomes c_void* throughout);
fread_unsafe -> cnc_fread; malloc_unsafe -> cnc_malloc;
(*cpp2rust_errno_unsafe()) -> cnc_errno(); MemoryFlagType_MEM_* enum
constants unprefixed; READ/WRITE constants restored (cpp2rust inlines
the macros); stable names for suffixed unit/stub functions; failed-Alloc
guard in Load_Font (original dereferences ptr unchecked -- UB there,
guarded NULL here).
"""
import re, sys
from pathlib import Path
NAMES = ("Open_File", "Close_File", "Read_File", "Alloc", "Load_Font")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_LOADFONT_W32_TD_Reset" in text, "recorder missing"
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("libc::fopen(", "cnc_fopen(")
    text = text.replace("libc::fclose(", "cnc_fclose(")
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    assert "libc::" not in text, "unmapped libc reference remains"
    assert "_unsafe(" not in text, "unmapped *_unsafe call remains"
    assert "cpp2rust_errno_unsafe" not in text, "unmapped errno reference remains"
    text = text.replace("MemoryFlagType_MEM_", "MEM_")
    assert "pub type MemoryFlagType = u32;" in text, "MemoryFlagType alias missing"
    text = text.replace("pub type MemoryFlagType = u32;",
                        "pub const READ: i32 = 1;\npub const WRITE: i32 = 2;\npub type MemoryFlagType = u32;", 1)
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_LOADFONT_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    guard = ("\n        // Original dereferences ptr unchecked (UB when Alloc fails);\n"
             "        // the guard only covers that UB case.\n"
             "        if (ptr).is_null() {\n"
             "            return std::ptr::null_mut();\n"
             "        }")
    text, n = re.subn(r"(ptr\s*=\s*\(\(unsafe \{ Alloc\((?:[^()]|\([^()]*\))*\) \}\) as \*mut c_char\);)", r"\1" + guard, text, count=1)
    assert n == 1, "Alloc assignment not found for guard insertion"
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
