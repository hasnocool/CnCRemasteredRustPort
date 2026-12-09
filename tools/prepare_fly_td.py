#!/usr/bin/env python3
"""Normalise the ``fly_td`` extraction for cpp2rust.

``TIBERIANDAWN/FLY.CPP`` is ``FlyClass``: the vector physics a flying object does
every frame. It includes ``function.h``, the umbrella that pulls in the whole
object model -- and measured, **the umbrella contributes nothing this unit's live
code reaches.** After the preprocessor, the names the two live functions use are
``Coord_Move`` (from ``COORD.CPP``), ``Fixed_To_Cardinal`` (from ``MiscAsm.cpp``),
``MPHType`` and its ``MPH_IMMOBILE`` zero, ``PIXEL_LEPTON_W``, ``div`` from the
standard library, and the coordinate type and its literal high-bit mask.

**This is the Tiberian Dawn twin, and the two deltas that matter are constants.**
The Red Alert copy reaches ``HIGH_COORD_MASK`` (0xF0000000) and throttles with
``maximum * fixed(speed, 256)``; the Tribune Dawn copy masks with the literal
``0xC000C000L`` and throttles with ``Fixed_To_Cardinal((int)maximum, speed)``.
The two masks are different bit sets and the two throttles are different
functions. Nothing about the closure is carried over from ``cnc_fly``; the plan's
provisional closure list names ``fixed(int,int)``, which this source does **not**
reach -- ``Fixed_To_Cardinal`` is the throttle here -- and that disagreement is
recorded in the evidence file.

``prepare_fly_td.py`` builds that closure: it routes ``function.h`` at the stub,
asserts the stub carries exactly the names the source and header reach, and
asserts the extraction compiles to zero errors under the flags
``compile_commands.json`` uses. ``flystub.cpp`` is the second translation unit,
because two closure members carry behaviour (``Coord_Move`` routes onto
``cnc_coord``; ``Fixed_To_Cardinal`` is spelled from the shipped assembly).

Idempotent: it rewrites the checked-in extraction in place and asserts the
**post** state -- the umbrella gone, the members present, the closure matched --
rather than reducing anything.

Usage: prepare_fly_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "fly_td"

# The members the shipped source defines. `Code_Pointers`/`Decode_Pointers` are
# declared in FLY.H but defined in IOOBJ.CPP, a different unit, so they are not
# this translation unit's members.
MEMBERS = ("FlyClass::Fly_Speed", "FlyClass::Physics")

# The names the *source* reaches that the stub must carry, exactly.
CLOSURE = ("MPHType", "MPH_IMMOBILE", "PIXEL_LEPTON_W", "COORDINATE",
           "DirType", "Coord_Move", "Fixed_To_Cardinal")
# The names the source reaches that the module's own header carries, so they are
# checked for survival in the source but not required in the stub.
SOURCE_OWN = ("SpeedAccum", "SpeedAdd", "IMPACT_NONE", "IMPACT_NORMAL",
              "IMPACT_EDGE")
# The names the *header* reaches from the stub. `ImpactType` is the header's own.
HEADER_CLOSURE = ("MPHType", "COORDINATE", "DirType")

# MACROS expand at the use site, so they are checked in the source text rather
# than in the preprocessed output. `PIXEL_LEPTON_W` and `MPH_IMMOBILE` are the
# two that would otherwise "vanish" and look unreached.
MACROS = {"PIXEL_LEPTON_W", "MPH_IMMOBILE"}

# The Red Alert closure members this TwinD DOES NOT carry. Asserting their
# absence is what keeps a copied stub from smuggling RA's arithmetic in.
RA_ONLY = ("HIGH_COORD_MASK", "class fixed", "NoInitClass")
# And the Tiberian Dawn literal the shipped source masks with, which is not a
# macro and so must survive verbatim.
TD_MASK = "0xC000C000L"

UMBRELLA_TAB = '#include\t"function.h"'
UMBRELLA_SPACE = '#include "function.h"'


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path, name: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-isystem", str(root.parent.parent / "win32shim"),
         "-c", str(root / name), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_fly_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("fly.cpp", "fly.h", "flystub.h", "flystub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_fly_td: %s is missing" % (root / name))

    # The umbrella goes; the module's own header supplies the closure. Guard the
    # rewrite so a second run is a no-op, and assert the post state either way.
    cpp = root / "fly.cpp"
    text = cpp.read_text()
    if UMBRELLA_TAB in text:
        text = text.replace(UMBRELLA_TAB, '#include "fly.h"', 1)
    elif UMBRELLA_SPACE in text:
        text = text.replace(UMBRELLA_SPACE, '#include "fly.h"', 1)
    cpp.write_text(text)
    if '#include "fly.h"' not in cpp.read_text():
        raise SystemExit("prepare_fly_td: could not route fly.cpp at the header")

    # The header has no includes of its own and spells the closure names before
    # the class, so the stub goes right after the `#ifndef` guard (K1).
    header = root / "fly.h"
    htext = header.read_text()
    if '#include "flystub.h"' not in htext:
        htext = htext.replace(
            "#ifndef FLY_H\n",
            "#ifndef FLY_H\n\n// The closure the umbrella `function.h` reached.\n"
            '#include "flystub.h"\n', 1)
        if '#include "flystub.h"' not in htext:
            raise SystemExit("prepare_fly_td: could not route fly.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive, in either source.
    for name in ("fly.cpp", "fly.h", "flystub.h", "flystub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h",
                    "drive.h", "foot.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_fly_td: %s still includes %s" % (name, bad))

    source = strip_comments(cpp.read_text())
    stub = strip_comments((root / "flystub.h").read_text())
    stub_cpp = strip_comments((root / "flystub.cpp").read_text())

    # Every member is still there.
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit("prepare_fly_td: %r is missing from the source" % marker)

    # The closure the source reaches is exactly the closure the stub carries.
    for want in CLOSURE + SOURCE_OWN:
        if not re.search(r"\b%s\b" % re.escape(want), source):
            raise SystemExit(
                "prepare_fly_td: the source no longer reaches %s" % want)
    for want in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), stub):
            raise SystemExit(
                "prepare_fly_td: the stub no longer carries %s" % want)

    header_body = strip_comments(header.read_text())
    for want in HEADER_CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(want), header_body):
            raise SystemExit(
                "prepare_fly_td: the header no longer reaches %s" % want)
        if not re.search(r"\b%s\b" % re.escape(want), stub):
            raise SystemExit(
                "prepare_fly_td: the stub no longer carries %s" % want)

    # The two behaviour-carrying members have their definitions in the second TU.
    for want in ("Coord_Move", "Fixed_To_Cardinal"):
        if not re.search(r"\b%s\s*\(" % re.escape(want), stub_cpp):
            raise SystemExit(
                "prepare_fly_td: flystub.cpp does not define %s" % want)

    # The Tiberian Dawn spellings, and the absence of the Red Alert ones.
    if TD_MASK not in source:
        raise SystemExit(
            "prepare_fly_td: the shipped mask %s is gone; that is the Red Alert "
            "spelling (HIGH_COORD_MASK), not the Tiberian Dawn one" % TD_MASK)
    for bad in RA_ONLY:
        if re.search(r"\b%s\b" % re.escape(bad), stub):
            raise SystemExit(
                "prepare_fly_td: the stub carries the Red Alert closure member "
                "%r, which this twin does not reach" % bad)

    # And the extraction compiles, both translation units, under the flags
    # compile_commands.json uses.
    for name in ("fly.cpp", "flystub.cpp"):
        errors = compile_errors(root, name)
        if errors:
            raise SystemExit(
                "prepare_fly_td: %s has %d compile errors" % (name, errors))

    print("prepare_fly_td: function.h routed at the closure stub; 0 errors; "
          "both members present; TD mask %s and the Fixed_To_Cardinal throttle "
          "carried, RA's HIGH_COORD_MASK/fixed/NoInitClass absent" % TD_MASK)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
