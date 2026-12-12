#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/ICONSET.CPP (cnc_iconset_w32_td).

`libc::fopen/fclose/fseek/ftell` and `::libc::FILE/c_long/SEEK_*` mapped
onto the cnc_support libcshim cnc_f* wrappers (FILE* becomes c_void*
throughout); fread_unsafe/fwrite_unsafe -> cnc_fread/cnc_fwrite;
malloc_unsafe/free_unsafe wrappers over cnc_malloc/cnc_free; stable
names for the suffixed unit and stub functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Load_Icon_Set", "Free_Icon_Set", "Get_Icon_Set_Size", "Get_Icon_Set_Width", "Get_Icon_Set_Height",
         "Get_Icon_Set_Icondata", "Get_Icon_Set_Trans", "Get_Icon_Set_Count", "Get_Icon_Set_Map",
         "Open_Iff_File", "Close_Iff_File", "Get_Iff_Chunk_Size", "Read_Iff_Chunk",
         "Open_File", "Close_File", "Read_File", "Write_File", "Seek_File", "Reverse_Long", "Alloc", "Free")
POSTLUDE = '''
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_ICONSET_W32_TD_Reset" in text, "recorder missing"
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
    text = re.sub(r"\b(CNC_ICONSET_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    old_icons = "Add_Long_To_Pointer_1(iconset, (((*icontrol).Icons as i64) as i32))"
    assert text.count(old_icons) == 1, "Icons pointer cast"
    text = text.replace(old_icons, "((iconset as *mut u8).wrapping_add((*icontrol).Icons as usize) as *mut c_void)")
    old_map = "Add_Long_To_Pointer_1(iconset, (((*icontrol).Map as i64) as i32))"
    assert text.count(old_map) == 1, "Map pointer cast"
    text = text.replace(old_map, "((iconset as *mut u8).wrapping_add((*icontrol).Map as usize) as *mut c_void)")
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
