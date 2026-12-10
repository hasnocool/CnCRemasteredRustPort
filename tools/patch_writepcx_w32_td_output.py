#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP (cnc_writepcx_w32_td).

  * `libc::fopen/fclose` and `::libc::FILE` mapped onto the cnc_support
    libcshim cnc_f* wrappers (FILE* becomes c_void* throughout);
  * fwrite_unsafe -> cnc_fwrite;
  * the `&c"wb"`/`&c"rb"` casts cpp2rust emits for string literals (drop
    the invalid cast, keep the CStr literal);
  * `&mut pool[2048]` one-past-end pointers (rustc denies the indexing
    form: spell pool.as_mut_ptr().add(2048), same pointer);
  * stable names for the suffixed unit and stub functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Write_PCX_File", "Write_Pcx_ScanLine", "Open_File", "Close_File", "Write_File", "Mem_Copy")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_WRITEPCX_W32_TD_Reset" in text, "recorder missing"
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("libc::fopen(", "cnc_fopen(")
    text = text.replace("libc::fclose(", "cnc_fclose(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    assert text.count('(&c"wb" as *const [c_char; 3])') == 1, "wb cast"
    assert text.count('(&c"rb" as *const [c_char; 3])') == 1, "rb cast"
    text = text.replace('(&c"wb" as *const [c_char; 3])', 'c"wb"')
    text = text.replace('(&c"rb" as *const [c_char; 3])', 'c"rb"')
    assert "libc::" not in text, "unmapped libc reference remains"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_WRITEPCX_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    old_pool = "(&mut pool[(2048) as usize] as *mut u8)"
    assert text.count(old_pool) == 8, "pool end sites"
    text = text.replace(old_pool, "(pool.as_mut_ptr().add(2048))")
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
