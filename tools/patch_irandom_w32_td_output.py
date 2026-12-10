#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/IRANDOM.CPP (cnc_irandom_w32_td).

rand() lowers to rand_unsafe with no definition in the generated crate:
wrap libc rand directly. Stable names for the suffixed unit functions.
"""
import re, sys
from pathlib import Path
NAMES = ("IRandom", "Random", "Get_Random_Mask")
POSTLUDE = '''
pub unsafe fn rand_unsafe() -> i32 {
    unsafe {
        unsafe extern "C" {
            #[link_name = "rand"]
            fn libc_rand() -> i32;
        }
        libc_rand()
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    assert text.count("rand_3()") == 1, "rand_3 call site"
    text = text.replace("rand_3()", "rand_unsafe()")
    if "rand_unsafe" in text and "pub unsafe fn rand_unsafe" not in text:
        text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
