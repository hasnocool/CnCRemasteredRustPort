#!/usr/bin/env python3
"""Normalise the `shape` extraction for cpp2rust.

`REDALERT/SHAPE.CPP` is the C++ replacement for the `SHAPE.ASM` module: it owns
the two globals the shape compressor builds its frames into (`_ShapeBuffer` and
`_ShapeBufferSize`) and the one setter that installs them (`Set_Shape_Buffer`).
There is no `shape.h` -- the declarations are `extern "C"` in the `.cpp` itself,
and the game core (`conquer.cpp`) reaches the globals directly -- so the closure
is this one file and nothing else.

The one thing that has to be pinned before translation is the width of `long`.
The original is 32-bit Windows code; on x86_64 Linux `long` is 64 bits, so
`static long _ShapeBufferSize` would become an 8-byte global where the original
has a 4-byte one. Nothing observable changes for the values the game stores (the
setter takes an `int`), but the width is part of the ABI the rest of the game
was built against, so it is pinned the same way `prepare_crc.py` pins it.

Usage: prepare_shape.py <extraction-dir>
"""
import re
import sys
from pathlib import Path

HELPER = """/*
**	cpp2rust pre-pass: CnC targets 32-bit Windows, where `long` is 32 bits.
**	cpp2rust runs natively on x86_64 Linux, where it is 64, so the two shape
**	globals would silently become 8 bytes wide.
*/
#include <stdint.h>
typedef int32_t cnc_long;
"""

LONG = re.compile(r"\blong\b")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    directory = Path(sys.argv[1])
    path = directory / "shape.cpp"
    if not path.exists():
        raise SystemExit(f"prepare_shape: shape.cpp not found in {directory}")
    text = path.read_text()
    if "cnc_long" in text:
        print("prepare_shape: already prepared")
        return 0
    pinned = LONG.sub("cnc_long", text)
    # `shape.cpp` has no includes at all -- the globals it owns are declared
    # `extern "C"` in the file itself -- so the helper goes at the top, before
    # the first declaration that uses the pinned type.
    marker = 'extern "C" unsigned char *_ShapeBuffer'
    if marker not in pinned:
        raise SystemExit("prepare_shape: the shape globals were not found")
    pinned = pinned.replace(marker, HELPER + "\n" + marker, 1)
    if "typedef int32_t cnc_long;" not in pinned:
        raise SystemExit("prepare_shape: the width pin was not inserted")
    path.write_text(pinned)
    print("prepare_shape: pinned `long` to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())