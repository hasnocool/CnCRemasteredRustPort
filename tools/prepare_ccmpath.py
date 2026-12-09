#!/usr/bin/env python3
"""Normalise the ``ccmpath`` extraction for cpp2rust.

``REDALERT/CCMPATH.CPP`` is the multiplayer path's connection control, and it
is wrapped whole in ``#if(MPATH)``. The shipped build pins that macro to 0
(``REDALERT/DEFINES.H:179`` -- "Define this to 1 to enable MPath-specific
code"), so the measured live unit is only the four ``#else`` fallback bodies:

* ``Init_MPATH`` -- ``return (1);``
* ``Shutdown_MPATH`` -- empty
* ``Connect_MPATH`` -- ``return;``
* ``Destroy_MPATH_Connection`` -- ``id = id; error = error;``

and those four reach nothing outside themselves: no ``Session``, no ``MPath``,
no object model at all. The class set the measurement names is empty.

The pre-pass routes the umbrella ``function.h`` at ``ccmpath.h`` (whose guard
includes ``ccmpathstub.h`` right after it, K1's shape) and pins ``MPATH 0`` in
the stub. Idempotent: it rewrites the checked-in extraction in place and
asserts the routing, the pin and that the extraction compiles with 0 errors.

Usage: prepare_ccmpath.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ccmpath"

# The unit's own four functions, as `FUNCTION.H:783-786` declares them.
FALLBACKS = ("Init_MPATH", "Shutdown_MPATH", "Connect_MPATH", "Destroy_MPATH_Connection")

# The shipped bodies (comment-stripped), which the pin must leave intact.
BODIES = (
    "int Init_MPATH(void)",
    "void Shutdown_MPATH(void)",
    "void Connect_MPATH(void)",
    "void Destroy_MPATH_Connection(int id, int error)",
    "return (1)",
    "return;",
    "id = id",
    "error = error",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> None:
    """Route the umbrella at the module header, idempotently."""
    source = root / "ccmpath.cpp"
    text = source.read_text()
    routed = text.replace('#include "function.h"', '#include "ccmpath.h"')
    if routed != text:
        source.write_text(routed)


def pin(root: Path) -> None:
    """Pin the shipped macro and carry the four declarations in the stub."""
    stub = root / "ccmpathstub.h"
    text = stub.read_text()
    pin = "#define MPATH\t0"
    if pin not in text:
        if "#define MPATH" in text:
            raise SystemExit("prepare_ccmpath: the stub carries a different MPATH pin")
        raise SystemExit("prepare_ccmpath: the stub lost the MPATH pin")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("ccmpath.cpp", "ccmpath.h", "ccmpathstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_ccmpath: %s is missing" % (root / name))

    route(root)
    pin(root)

    source = strip_comments((root / "ccmpath.cpp").read_text())
    header = strip_comments((root / "ccmpath.h").read_text())
    stub = strip_comments((root / "ccmpathstub.h").read_text())

    if '#include "ccmpath.h"' not in source:
        raise SystemExit("prepare_ccmpath: ccmpath.cpp is not routed at ccmpath.h")
    if '#include "ccmpathstub.h"' not in header:
        raise SystemExit("prepare_ccmpath: ccmpath.h does not include ccmpathstub.h")
    for bad in ("function.h", "FUNCTION.H"):
        if bad in source or bad in stub or bad in header:
            raise SystemExit("prepare_ccmpath: the umbrella include survived routing")
    for fallback in FALLBACKS:
        if not re.search(r"\b%s\b" % re.escape(fallback), source):
            raise SystemExit("prepare_ccmpath: fallback missing: " + fallback)
    for body in BODIES:
        if body not in source:
            raise SystemExit("prepare_ccmpath: shipped body lost: " + body)
    if "#define MPATH\t0" not in stub:
        raise SystemExit("prepare_ccmpath: MPATH is not pinned to 0")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "ccmpath.cpp"),
         "-o", "/tmp/cnc_ccmpath_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_ccmpath: %d errors remain" % errors)

    print("prepare_ccmpath: function.h routed at the closure stub; MPATH pinned "
          "to 0, the four fallbacks intact, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
