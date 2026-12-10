#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/NEWDEL.CPP (cnc_newdel_w32_td).

Stable names for suffixed recorder controls, plus malloc/free wrappers
over the cnc_support libcshim (cnc_malloc/cnc_free) -- cpp2rust lowers the
stub's C library calls to *_unsafe names with no definition in the crate.
"""
import re, sys
from pathlib import Path
POSTLUDE = '''
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "operator_new" in text or "Alloc" in text, "operator new missing"
    assert "CNC_NEWDEL_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_NEWDEL_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Alloc|Free)_\d+\b", r"\1", text)
    text = re.sub(r"\b(operator_new_arr|operator_new|operator_delete_arr|operator_delete)_\d+\b", r"\1", text)
    assert "pub unsafe fn malloc_unsafe" not in text, "wrapper already present"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
