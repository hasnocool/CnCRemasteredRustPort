#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/LOAD.CPP (cnc_load_w32_td).

  * `libc::fopen/fclose/fseek/ftell` and `::libc::FILE/c_long/SEEK_*` have
    no libc crate in the generated crate: map them onto the cnc_support
    libcshim cnc_f* wrappers (FILE* becomes c_void* throughout);
  * fread_unsafe/fwrite_unsafe -> cnc_fread/cnc_fwrite;
  * malloc_unsafe/free_unsafe wrappers over cnc_malloc/cnc_free;
  * the `&c"wb"`/`&c"rb"` casts cpp2rust emits for string literals (drop
    the invalid cast, keep the CStr literal);
  * `(Default::default() as u32)` for the shipped NULL initializers
    (cnc_ulong pinned to u32; ambiguous type inference: spell 0u32);
  * stable names for the suffixed unit and stub functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Load_Data", "Write_Data", "Load_Alloc_Data", "Load_Uncompress", "Uncompress_Data",
         "Open_File", "Close_File", "Read_File", "Write_File", "Seek_File", "File_Size",
         "Alloc", "Free", "Mem_Copy", "LCW_Uncompress", "Add_Long_To_Pointer")
POSTLUDE = '''
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_LOAD_W32_TD_Reset" in text, "recorder missing"
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("libc::fopen(", "cnc_fopen(")
    text = text.replace("libc::fclose(", "cnc_fclose(")
    text = text.replace("libc::fseek(", "cnc_fseek(")
    text = text.replace("libc::ftell(", "cnc_ftell(")
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::SEEK_END", "2")
    text = text.replace("::libc::SEEK_SET", "0")
    text = text.replace("::libc::SEEK_CUR", "1")
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    assert "libc::" not in text, "unmapped libc reference remains"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_LOAD_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    assert text.count('(&c"wb" as *const [c_char; 3])') == 1, "wb cast"
    assert text.count('(&c"rb" as *const [c_char; 3])') == 1, "rb cast"
    text = text.replace('(&c"wb" as *const [c_char; 3])', 'c"wb"')
    text = text.replace('(&c"rb" as *const [c_char; 3])', 'c"rb"')
    # cnc_long pin: cnc_ulong -> u32, so NULL inits are `as u32` (was u64 pre-pin).
    assert text.count("(Default::default() as u32)") == 1, "uncomp_size init"
    assert text.count("((Default::default()) as u32)") == 1, "null return"
    text = text.replace("(Default::default() as u32)", "0u32")
    text = text.replace("((Default::default()) as u32)", "0u32")
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
