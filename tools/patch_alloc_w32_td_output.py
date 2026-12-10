#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/ALLOC.CPP (cnc_alloc_w32_td).

Stable names for the suffixed unit functions, plus malloc/free/realloc
wrappers over the cnc_support libcshim (cnc_malloc/cnc_free) and libc
realloc -- cpp2rust lowers the C library calls to *_unsafe names with no
definition in the generated crate.
"""
import re, sys
from pathlib import Path
POSTLUDE = '''
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn realloc_unsafe(p: *mut c_void, size: usize) -> *mut c_void {
    unsafe {
        unsafe extern "C" {
            #[link_name = "realloc"]
            fn libc_realloc(p: *mut c_void, size: usize) -> *mut c_void;
        }
        libc_realloc(p, size)
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in ("Alloc", "Free", "Resize_Alloc", "Ram_Free", "Heap_Size", "Total_Ram_Free"):
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    text = re.sub(r"\b(Alloc|Free|Resize_Alloc|Ram_Free|Heap_Size|Total_Ram_Free|DPMI_Lock|DPMI_Unlock)_\d+\b", r"\1", text)
    assert "malloc_unsafe" not in text.split("pub unsafe fn Alloc")[0], "wrapper already present"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
