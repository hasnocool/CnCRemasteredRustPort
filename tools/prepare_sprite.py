#!/usr/bin/env python3
"""Normalise the ``sprite`` extraction for cpp2rust.

``REDALERT/SPRITE.CPP`` is one member, ``GraphicBufferClass::Scale_Rotate``:
the bilinear interpolation that draws a scaled and rotated bitmap into a
graphic buffer. Measured: 186 own live lines, and the two classes the
measurement names (``BitmapClass`` and ``GraphicBufferClass``) are the source
and destination of that one function. There is no object model behind it, no
virtual call, and no file or window: the module's whole output is the
destination buffer.

Two pre-pass changes, both visible in the diff against the shipped file:

1. **``<wwlib32.h>`` is routed at ``sprite.h``.** The shipped unit includes the
   Win32 vendor library for three plain classes and uses ``BitmapClass``'s
   ``Width``/``Height``/``Data``, ``TPoint2D``'s ``x``/``y``, and
   ``GraphicBufferClass``'s ``Width``/``Get_Buffer()``. ``spritestub.h`` is
   that de-virtualised closure, and the differential harness supplies the same
   buffer on both sides. The build defines ``WIN32`` -- the shipped build does
   -- so the source's non-Windows class definitions are skipped and the stub is
   the one definition.

2. **``long`` is pinned to 32 bits.** The shipped target is Windows, where
   ``long`` is 32 bits, and the interpolation's ``scale``, the two table
   entries and the corner arithmetic are all written against that width. On
   x86_64 Linux ``long`` is 64 bits, so the fixed-point shifts would widen and
   the corner positions would drift. The extraction spells ``int32_t``
   throughout, and both halves of the differential compile the same spelling.

Idempotent: the include rewrite and the width pin are asserted, and a re-run
changes nothing.

Usage: prepare_sprite.py [DIR]
"""
import re
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "sprite"

VENDOR = "#include\t<wwlib32.h>"
ROUTED = '#include "sprite.h"'

MEMBERS = ("GraphicBufferClass::Scale_Rotate", "_SineTab", "_CosineTab")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_sprite: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("sprite.cpp", "sprite.h", "spritestub.h", "spritestub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_sprite: %s is missing" % (root / name))

    cpp = root / "sprite.cpp"
    text = cpp.read_text()

    # The vendor include becomes the de-virtualised closure.
    if VENDOR in text:
        text = text.replace(VENDOR, ROUTED, 1)
    if VENDOR in text:
        raise SystemExit("prepare_sprite: the vendor include survived")
    if ROUTED not in text:
        raise SystemExit("prepare_sprite: sprite.h is not included")

    # 32-bit `long`, as the Windows build has it.
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    # The stub already spells the pinned width; assert it, and assert the two
    # tables and the module's one body are still there.
    live = strip_comments(cpp.read_text())
    if re.search(r"\blong\b", live):
        raise SystemExit("prepare_sprite: an unpinned long survived in sprite.cpp")
    stub = strip_comments((root / "spritestub.h").read_text())
    if re.search(r"\blong\b", stub):
        raise SystemExit("prepare_sprite: an unpinned long survived in spritestub.h")
    for name in MEMBERS:
        if name not in live:
            raise SystemExit("prepare_sprite: %s is missing" % name)
    for name in ("#include <wwlib32.h>", "#include\t<wwlib32.h>"):
        if name in live:
            raise SystemExit("prepare_sprite: %s survived" % name)

    print("prepare_sprite: <wwlib32.h> routed at sprite.h, long pinned to "
          "int32_t, Scale_Rotate and both tables present")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
