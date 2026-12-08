#!/usr/bin/env python3
"""Normalise the CnC `LCW_Uncomp` extraction for cpp2rust.

`LCW.CPP` compresses pointers to `unsigned int` (32-bit) when aligning the
destination for the long-run opcode. On x86_64 that is both a clang error
("cast from pointer to smaller type loses information") and a latent bug if the
result were ever used for more than `& 0x3`. Replacing the cast with `uintptr_t`
keeps the `& 0x3` semantics identical (truncating to 32 bits preserves the low
two bits) while making the intent explicit and the code compilable.

Every other cast in the file is on `unsigned char` values, so it is left alone.

Usage: prepare_lcw.py path/to/lcw.cpp
"""
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    path = Path(sys.argv[1])
    text = path.read_text()
    if "uintptr_t" in text:
        print(f"already prepared {path}")
        return 0
    if "#include <stdint.h>" not in text:
        # Insert before the first function comment block.
        marker = "/***************************************************************************\n * LCW_Uncomp"
        if marker not in text:
            print("prepare_lcw: header comment block not found", file=sys.stderr)
            return 1
        text = text.replace(marker, "#include <stdint.h>\n\n" + marker, 1)
    old = "((unsigned) dest_ptr & 0x3)"
    if text.count(old) != 1:
        print(f"prepare_lcw: expected exactly 1 occurrence of {old!r}", file=sys.stderr)
        return 1
    text = text.replace(old, "((uintptr_t) dest_ptr & 0x3)", 1)
    path.write_text(text)
    print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())