#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/BUFFER.CPP (cnc_buffer_w32_td).

The normaliser drops the DefaultConstructible/Destructible trait impls,
taking the default constructor and the destructor with them. Restore both
from the raw translation: the default ctor nulls/zeroes the fields; the
destructor frees the Vec allocation (cap == len == Size, as allocated by
the generated `new BYTE[Size]`) only when Allocated.
"""
import sys
from pathlib import Path
POSTLUDE = '''
impl BufferClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
    pub unsafe fn destroy_buffer(this: *mut Self) {
        if ((*this).Allocated != 0) && !((*this).Buffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).Buffer as *mut u8,
                (*this).Size as usize,
                (*this).Size as usize,
            ));
        }
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert "construct_1" in text and "construct_2" in text, "ctors missing"
    assert "construct_0" not in text, "construct_0 already present"
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
