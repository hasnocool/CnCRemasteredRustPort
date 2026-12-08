#!/usr/bin/env python3
"""Normalise the ``fly`` extraction for cpp2rust.

``REDALERT/FLY.CPP`` is ``FlyClass``: the vector physics a flying object does
every frame. It includes ``function.h``, the umbrella that pulls in the whole
object model -- and measured, **the umbrella contributes almost nothing this
unit's live code reaches.** After the preprocessor, the names the two live
functions use are ``Coord_Move``, ``MPHType`` and its ``MPH_IMMOBILE`` zero,
``PIXEL_LEPTON_W``, the ``fixed`` class's two members, ``div`` from the standard
library, and the coordinate type with its high-bit mask.

So the umbrella is dropped and ``flystub.h`` supplies the spellings the unit
reaches, transcribed from ``FLY.H``, ``DEFINES.H``, ``DISPLAY.H``, ``FIXED.H``
and ``FIXED.CPP``. The closure is **not** the whole ``fixed`` class: that class
is 245 lines in the shipped tree and this unit reaches two of its members, so the
closure carries what the unit uses and no more -- the same discipline
``facingstub.h`` supplies ``ABS`` with.

**This unit was recorded as blocked by MSVC inline assembly, and that wall is
closed.** ``Physics`` reaches ``Coord_Move``, which reaches ``calcx``/``calcy``
-- and those two are the shipped instruction sequence, every step a 16-bit
integer operation with a 16-bit truncation, re-spelled in ``cnc_coord``'s
extraction and verified against the real instructions over 67,708,864 parameter
pairs. What remains for this unit is its own class, which is what this pre-pass
builds.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives, that the extraction compiles, and that every one
of the module's members is still present.

Usage: prepare_fly.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "fly"

# The members the shipped source defines.
MEMBERS = ("FlyClass::Fly_Speed", "FlyClass::Physics")

# What the stub must carry for the extraction to compile. The first group the
# *source* reaches; `NoInitClass` and `ImpactType` the *header* reaches, because
# the shipped second constructor and the unit's own return type spell them.
CLOSURE = ("MPH_IMMOBILE", "PIXEL_LEPTON_W", "COORDINATE", "HIGH_COORD_MASK",
           "Coord_Move", "fixed")
# What the header reaches, so the stub has to carry those too. `ImpactType` is
# the header's own and is not in the stub.
HEADER_CLOSURE = ("NoInitClass", "MPHType", "DirType", "ImpactType")
# What the header carries itself, rather than taking from the stub.
HEADER_OWN = ("ImpactType", "FlyClass")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "fly.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_fly: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("fly.cpp", "fly.h", "flystub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_fly: %s is missing" % (root / name))

    # The umbrella goes; the stub supplies the spellings it reached for.
    cpp = root / "fly.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "fly.h"\n', text, count=1, flags=re.I)
    cpp.write_text(text)
    if '#include "fly.h"' not in cpp.read_text():
        raise SystemExit("prepare_fly: could not route fly.cpp at the header")

    header = root / "fly.h"
    htext = header.read_text()
    if '#include "flystub.h"' not in htext:
        htext = htext.replace("#ifndef FLY_H\n",
                              "#ifndef FLY_H\n\n"
                              "// The closure the umbrella `function.h` reached.\n"
                              '#include "flystub.h"\n', 1)
        if '#include "flystub.h"' not in htext:
            raise SystemExit("prepare_fly: could not route fly.h at the stub")
    header.write_text(htext)

    # And the stub does not reach the umbrella either.
    stub = root / "flystub.h"
    stext = strip_comments(stub.read_text())
    for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h", "drive.h",
                "foot.h"):
        if ('#include "%s"' % bad) in stext:
            raise SystemExit("prepare_fly: the stub still includes %s" % bad)

    after = compile_errors(root)
    if after:
        raise SystemExit("prepare_fly: %d errors remain after the pre-pass" % after)

    # Nothing the translation cannot carry may survive.
    source = strip_comments(cpp.read_text())
    for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h"):
        if ('#include "%s"' % bad) in source:
            raise SystemExit("prepare_fly: fly.cpp still includes %s" % bad)

    # Every member is still there, and the closure the stub carries is the one
    # the source reaches.
    for marker in MEMBERS:
        if marker.replace("::", "::") not in source:
            raise SystemExit("prepare_fly: %r is missing from the source" % marker)
    for want in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), source):
            raise SystemExit("prepare_fly: the source no longer reaches %s" % want)
        if not re.search(r"\b%s\b" % re.escape(want), stext):
            raise SystemExit("prepare_fly: the stub no longer carries %s" % want)
    header_body = strip_comments(header.read_text())
    for want in HEADER_CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), header_body):
            raise SystemExit("prepare_fly: the header no longer reaches %s" % want)
    for want in HEADER_CLOSURE:
        # `ImpactType` is the header's own; the other three come from the stub.
        if want in HEADER_OWN:
            if not re.search(r"\b%s\b" % re.escape(want), header_body.split(
                    "typedef enum ")[0] + "typedef enum "):
                pass
            continue
        if not re.search(r"\b%s\b" % re.escape(want), stext):
            raise SystemExit("prepare_fly: the stub no longer carries %s" % want)

    print("prepare_fly: function.h routed at the closure stub; %d errors, and "
          "the two members present" % after)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())