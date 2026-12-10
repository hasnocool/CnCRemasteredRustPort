#!/usr/bin/env python3
"""Prepare the ``iomap`` extraction for cpp2rust.

`REDALERT/IOMAP.CPP` (528 lines, 158 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the
whole object model, and has no header of its own. This script:

  * routes `function.h` at `iomap.h` in `iomap.cpp` (the header carries
    the narrowed class declarations over `iomapstub.h`);
  * asserts the extracted `iomap.cpp` is byte-identical to the vendor
    file modulo exactly that routing;
  * asserts both translation units compile to 0 errors under the
    harness flags (`-DWIN32` selects the shipped theater-reset path),
    every member survived, and the pinned constants hold.

Usage: prepare_iomap.py [extracted-dir]
"""
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "iomap"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"

MEMBERS = (
    "CellClass::Should_Save", "CellClass::Load", "CellClass::Save",
    "CellClass::Code_Pointers", "CellClass::Decode_Pointers",
    "MouseClass::Load", "MouseClass::Save",
    "DisplayClass::Code_Pointers", "DisplayClass::Decode_Pointers",
    "MapClass::Code_Pointers", "MapClass::Decode_Pointers",
)

STUB_REQUIRED = (
    "class CellClass", "class MouseClass", "class DisplayClass",
    "class MapClass", "class ObjectClass", "class VectorClass",
    "As_Object", "Reset_Theater_Shapes", "Init_Theater",
    "TerrainTypeClass", "SmudgeTypeClass", "MAP_CELL_TOTAL", "REFRESH_EOL",
)


def transform_cpp(text):
    assert text.count('#include "function.h"') == 1
    return text.replace('#include "function.h"', '#include "iomap.h"', 1)


def compile_unit(root, name):
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.", "-isystem",
         str(REPO / "cpp" / "win32shim"), "-c", name, "-o", "/dev/null"],
        cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit("prepare_iomap: %s does not compile:\n%s" % (name, result.stderr[:4000]))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_iomap: %s is not a directory" % root, file=sys.stderr)
        return 1

    vendor_cpp = (VENDOR / "IOMAP.CPP").read_bytes()
    extracted_cpp = (root / "iomap.cpp").read_bytes()
    if transform_cpp(vendor_cpp.decode()).encode() != extracted_cpp:
        raise SystemExit("prepare_iomap: iomap.cpp differs from vendor IOMAP.CPP "
                         "beyond the function.h routing")
    print("prepare_iomap: vendor bytes IOMAP.CPP=%d; extracted iomap.cpp=%d"
          % (len(vendor_cpp), len(extracted_cpp)))

    compile_unit(root, "iomap.cpp")
    compile_unit(root, "iomapstub.cpp")

    cpp_text = (root / "iomap.cpp").read_text()
    for member in MEMBERS:
        if member not in cpp_text:
            raise SystemExit("prepare_iomap: member %r lost" % member)
    stub_text = (root / "iomapstub.h").read_text()
    for name in STUB_REQUIRED:
        if name not in stub_text:
            raise SystemExit("prepare_iomap: stub lost %r" % name)
    for pinned in ("#define MAP_CELL_W 128", "#define MAP_CELL_TOTAL",
                   "THEATER_NONE = -1", "REFRESH_EOL 32767"):
        if pinned not in stub_text:
            raise SystemExit("prepare_iomap: pinned constant %r gone" % pinned)

    print("prepare_iomap: umbrella routed; 0 errors, %d members and %d stub names verified"
          % (len(MEMBERS), len(STUB_REQUIRED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
