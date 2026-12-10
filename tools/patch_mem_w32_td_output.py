#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/MEM.CPP (cnc_mem_w32_td).

Stable names for suffixed unit/stub functions and the MAX template
instantiation. Drops the residual register_static_destructor registration
for TickCount (its shipped destructor is empty) and fixes
__cpp2rust_init_globals moving the TickCount class object out of its
static cell. Width pin lives in prepare_mem_w32_td.py (`long`/`unsigned long`
-> `int32_t`/`uint32_t`; sentinel -1 is 0xFFFFFFFF). Generated unsigned pool
arithmetic already uses wrapping_sub/wrapping_add for FreeMem/Size updates;
signed TimerClass tick arithmetic stays plain (stub tick starts at 16000 and
advances 16/call, so i32 overflow needs ~10^8 calls -- unreachable here).
"""
import re, sys
from pathlib import Path
NAMES = ("Mem_Free_Oldest", "Mem_Find_Oldest", "Mem_Largest_Avail", "Mem_Pool_Size",
         "Mem_Lock_Block", "Mem_Reference", "Mem_Cleanup", "Mem_Get_ID", "Mem_In_Use",
         "Mem_Init", "Mem_Alloc", "Mem_Free", "Mem_Find", "Mem_Avail",
         "MemNode_Unlink", "MemNode_Insert", "Mem_Copy", "Add_Long_To_Pointer")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_MEM_W32_TD_Reset" in text, "recorder missing"
    assert re.search(r"\bMAX_\d+\b", text), "MAX missing"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\bMAX_\d+\b", "MAX", text)
    text = re.sub(r"\b(CNC_MEM_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text, n = re.subn(r"\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)
    assert n == 1, f"register_static_destructor count {n}"
    assert text.count("    *TickCount_0_get();\n") == 1, "TickCount init_globals move missing"
    text = text.replace("    *TickCount_0_get();\n", "    let _ = TickCount_0_get();\n")
    # Pinned long returns make cpp2rust emit `((Default::default()) as i32)`,
    # which no longer infers; the shipped body returns 0 there.
    text, n = re.subn(r"\(\(Default::default\(\)\) as i32\)", "(0_i32)", text)
    assert n == 3, f"Default::default() as i32 count {n}"
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
