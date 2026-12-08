#!/usr/bin/env python3
"""Prepare the `Buffer` closure for translation.

`REDALERT/BUFF.CPP` is the smallest class in the stream layer: a pointer, a
size, and a flag saying whether the memory is the object's own. Nothing in it
needs a pre-pass -- no `function.h`, no bitfields, no inheritance, and the
extraction `cpp/extracted/buff/` is already the module and its header alone.

What the module *does* need is a note about its lifetime contract, which the
translation gets wrong in a way the patch script fixes rather than the pre-pass:
`new char[size]` is lowered as a Rust allocation while `delete[]` is lowered as a
libc one, and the two do not match. See `tools/patch_buff_output.py`.

Usage: prepare_buff.py <extraction-dir>
"""
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    directory = Path(sys.argv[1])
    for name in ("buff.cpp", "buff.h"):
        if not (directory / name).exists():
            raise SystemExit(f"prepare_buff: {name} not found in {directory}")
    print("prepare_buff: nothing to rewrite; the closure is already self-contained")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())