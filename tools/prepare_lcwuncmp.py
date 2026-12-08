#!/usr/bin/env python3
"""Normalise the CnC `LCW_Uncompress` extraction for cpp2rust.

Two pre-passes, the same two `LCW.CPP` needed:

1. **The Win32 width pin.** The return type is `unsigned long`, 32 bits on the
   target the original runs on and 64 on x86_64 Linux, so the decoded byte count
   would be sign-extended. Rewrite `long` to fixed-width types.
2. **A pointer truncated to 32 bits.** The long-run branch aligns the
   destination with `((unsigned) dest_ptr & 0x3)`, which is a clang error on
   x86_64. `uintptr_t` keeps the `& 0x3` semantics identical (truncation to 32
   bits preserves the low two bits) and compiles.

`__cdecl` is also dropped: it is a Windows calling convention with no meaning
here.

Usage: prepare_lcwuncmp.py lcwuncmp.cpp
"""
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    path = Path(sys.argv[1])
    text = path.read_text()
    original = text

    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    text = text.replace("__cdecl ", "")
    if "#include <stdint.h>" not in text:
        text = "#include <stdint.h>\n" + text

    old = "((unsigned) dest_ptr & 0x3)"
    if old in text:
        if text.count(old) != 1:
            print("prepare_lcwuncmp: expected exactly 1 pointer cast", file=sys.stderr)
            return 1
        text = text.replace(old, "((uintptr_t) dest_ptr & 0x3)", 1)

    if text == original:
        print(f"already prepared {path}")
        return 0
    path.write_text(text)
    print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())