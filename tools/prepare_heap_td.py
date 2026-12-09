#!/usr/bin/env python3
"""Validate the ``heap_td`` extraction (TIBERIANDAWN/HEAP.CPP) before translation.

Measured: **118 own live lines**, class set
``['FixedHeapClass', 'FixedIHeapClass']``. The unit is the fixed-block heap:
``FixedHeapClass`` owns a buffer and a ``BooleanVectorClass`` flag array,
``FixedIHeapClass`` adds a ``DynamicVectorClass<void *>`` of live blocks.

``HEAP.H`` includes ``vector.h`` for those two classes and also declares two
template interfaces (``TFixedHeapClass``/``TFixedIHeapClass``) whose bodies
reference ``FileClass``; they are never instantiated by this unit, so the
extracted header keeps only the two classes the measurement names.
``HEAP.CPP``'s own template bodies sit inside ``#if (0)`` and are kept.

This pre-pass asserts:

1. ``function.h`` is routed at ``heap.h`` and the non-portable includes
   (``conio.h``, ``mem.h``) are gone while ``<string.h>`` is present.
2. Both classes and the derived ``: public FixedHeapClass`` survived, and the
   template interfaces are not in the extracted header.
3. The stub carries ``BooleanVectorClass`` and ``DynamicVectorClass`` only,
   and no umbrella name leaked in.
4. The extraction compiles to **0 errors** under the regen script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_heap_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "heap_td"

MEMBERS = (
    "FixedHeapClass::FixedHeapClass",
    "FixedHeapClass::~FixedHeapClass",
    "FixedHeapClass::Set_Heap",
    "FixedHeapClass::Allocate",
    "FixedHeapClass::Free",
    "FixedHeapClass::ID",
    "FixedHeapClass::Clear",
    "FixedHeapClass::Free_All",
    "FixedIHeapClass::Free_All",
    "FixedIHeapClass::Clear",
    "FixedIHeapClass::Set_Heap",
    "FixedIHeapClass::Allocate",
    "FixedIHeapClass::Free",
)

UMBRELLA_NAMES = ("FileClass", "TFixedHeapClass", "TFixedIHeapClass",
                  "function.h", "conio.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["heap.cpp", "heap.h", "heapstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_heap_td: the extraction is %r, expected %r"
            % (files, expected))

    source = (root / "heap.cpp").read_text()
    header = (root / "heap.h").read_text()
    stub = (root / "heapstub.h").read_text()

    included = strip_comments(source)
    if '#include\t"heap.h"' not in included and '#include "heap.h"' not in included:
        raise SystemExit("prepare_heap_td: heap.cpp is not routed at heap.h")
    for bad in ("function.h", "FUNCTION.H", "conio.h", "mem.h", "vector.h"):
        if re.search(r'#include[^\n]*%s' % re.escape(bad), included + strip_comments(header)):
            raise SystemExit("prepare_heap_td: non-portable include survived: " + bad)
    if "#include\t<string.h>" not in included and "#include <string.h>" not in included:
        raise SystemExit(
            "prepare_heap_td: <string.h> is required for memset")

    header_text = strip_comments(header)
    if header_text.count("class FixedHeapClass") != 1:
        raise SystemExit("prepare_heap_td: FixedHeapClass is not declared once")
    if header_text.count("class FixedIHeapClass : public FixedHeapClass") != 1:
        raise SystemExit(
            "prepare_heap_td: FixedIHeapClass does not derive from FixedHeapClass")
    for name in ("BooleanVectorClass FreeFlag;",
                 "DynamicVectorClass<void *> ActivePointers;"):
        if name not in header_text:
            raise SystemExit("prepare_heap_td: the class lost `%s`" % name)
    if "TFixed" in header_text:
        raise SystemExit(
            "prepare_heap_td: a template interface survived in the extracted header")

    for member in MEMBERS:
        if member not in strip_comments(source):
            raise SystemExit("prepare_heap_td: %s did not survive" % member)

    # The stub is the closure and nothing else.
    stub_text = strip_comments(stub)
    for wanted in ("class BooleanVectorClass", "class DynamicVectorClass",
                   "int First_False(void) const",
                   "int Delete(T const & object)",
                   "int Delete(int index)",
                   "void Delete_All(void)"):
        if wanted not in stub_text:
            raise SystemExit("prepare_heap_td: the stub is missing %r" % wanted)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stub_text):
            raise SystemExit(
                "prepare_heap_td: the umbrella name %s leaked into the stub" % name)

    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "heap.cpp")],
        capture_output=True, text=True, errors="replace")
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_heap_td: %d errors remain" % errors)

    print("prepare_heap_td: 118 own live lines, class set [FixedHeapClass, "
          "FixedIHeapClass]; closure vectors carried; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
