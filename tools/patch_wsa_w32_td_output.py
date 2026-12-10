#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/WSA.CPP (cnc_wsa_w32_td).

Stable names for suffixed unit and stub functions. The two Buffer_To_Page
overloads (the GBUFFER.H inline taking GraphicViewPortClass& and the C
form taking void*) must stay distinct: the C form becomes Buffer_To_Page_C.
::libc::SEEK_* map to literals and malloc_unsafe/free_unsafe wrap the
cnc_support shim (load_w32_td precedent).
"""
import re, sys
from pathlib import Path
NAMES = ("Apply_XOR_Delta_To_Page_Or_Viewport", "Get_Resident_Frame_Offset", "Get_File_Frame_Offset",
         "Get_Animation_Frame_Count", "Get_Animation_Palette", "Get_Animation_Width", "Get_Animation_Height",
         "Get_Animation_Size", "Get_Animation_X", "Get_Animation_Y", "Open_Animation", "Close_Animation",
         "Animate_Frame", "Apply_XOR_Delta", "LCW_Uncompress", "Open_File", "Close_File",
         "Read_File", "Seek_File", "Ram_Free", "Mem_Copy", "Add_Long_To_Pointer", "Apply_Delta", "Alloc", "Free")
POSTLUDE = '''
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_WSA_W32_TD_Reset" in text, "recorder missing"
    # Buffer_To_Page overloads: _0 is the inline (GraphicViewPortClass&),
    # _1 is the C form (void* view) defined in the stub TU.
    assert "view: *mut GraphicViewPortClass,\n) -> i64 {\n    let mut return_code: i64 = 0_i64;" in text, "inline BTP shape"
    m = re.search(r"pub unsafe fn Buffer_To_Page_(\d+)\(\s*mut x: i32,\s*mut y: i32,\s*mut w: i32,\s*mut h: i32,\s*mut Buffer: \*mut c_void,\s*mut view: \*mut c_void,", text)
    assert m, "C-form BTP shape"
    c_suffix = m.group(1)
    text = re.sub(r"\bBuffer_To_Page_0\b", "Buffer_To_Page", text)
    text = re.sub(r"\bBuffer_To_Page_%s\b" % c_suffix, "Buffer_To_Page_C", text)
    assert "Buffer_To_Page_C" in text
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_WSA_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\bABS_\d+\b", "ABS", text)
    text = text.replace("::libc::SEEK_SET", "0").replace("::libc::SEEK_CUR", "1").replace("::libc::SEEK_END", "2")
    assert "libc::" not in text, "unmapped libc reference remains"
    assert "malloc_unsafe" in text and "free_unsafe" in text, "malloc wrappers needed"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
