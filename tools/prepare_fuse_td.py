#!/usr/bin/env python3
"""Normalise the ``fuse_td`` extraction for cpp2rust.

``TIBERIANDAWN/FUSE.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 46 own live lines whose only external names are
``COORDINATE``, ``Distance``, ``MAX``, ``MIN``, ``ICON_LEPTON_W``, ``Coord_X``,
``Coord_Y`` and ``FileClass``. Every one is supplied by ``fusestub.h``, and all
but none comes from shipped source:

* ``COORDINATE`` is ``DEFINES.H:1648``'s ``unsigned long``, pinned to 32 bits.
* ``Coord_X``/``Coord_Y`` are ``FUNCTION.H``'s one-liners over ``LOW_WORD``/
  ``HIGH_WORD`` (``WIN32LIB/WWSTD.H``), with their Win32 widths pinned.
* ``MAX``/``MIN`` are ``WIN32LIB/WWSTD.H``'s upper-case templates, verbatim.
  This is the twin's first real difference from Red Alert: the RA copy passes
  its arguments to ``JSHELL.H``'s lower-case ``max``/``min``.
* ``ICON_LEPTON_W`` is ``DISPLAY.H``'s 256.
* ``Distance`` is ``COORD.CPP``'s live body, the near-metric; the shipped TD
  ``FUNCTION.H`` spells the same arithmetic as the ``#ifdef NEVER`` fallback
  around an inline-assembly ``Distance_Coord``. ``fusestub.cpp`` carries the
  portable body.
* ``FileClass`` is the closure's second ``*Class`` -- the pure abstract base
  ``wwfile.h`` declares, spelled non-virtual and inline over stdio exactly as
  ``cpp/extracted/fuse/fusestub.h`` declares it for the RA twin.

What the pre-pass does:

1. routes ``function.h`` at ``fuse.h`` plus ``fusestub.h`` in the source, and
   inserts the stub include into ``fuse.h`` after its ``#ifndef`` guard;
2. asserts the umbrella is gone and the extraction compiles to **0 errors**
   under the exact flags ``compile_commands.json`` uses;
3. asserts every closure name is still reached and that the stub carries
   exactly that closure -- no Red Alert leftovers (``NoInitClass``,
   ``COORD_COMPOSITE``, lower-case ``max``/``min``) and no missing name.

Idempotent: every rewrite is guarded, and the post state is asserted on every
run, not the reduction.

Usage: prepare_fuse_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "fuse_td"
REPO = Path(__file__).resolve().parent.parent

STUB = '#include "fuse.h"\n#include "fusestub.h"'
UMBRELLA = '#include\t"function.h"'

# The names the object model supplied, and where each shipped spelling lives.
SUPPLIED = {
    "COORDINATE": "DEFINES.H (pinned to 32 bits)",
    "Distance": "COORD.CPP's live body (the FUNCTION.H NEVER fallback)",
    "MAX": "WIN32LIB/WWSTD.H (upper-case template)",
    "MIN": "WIN32LIB/WWSTD.H (upper-case template)",
    "ICON_LEPTON_W": "DISPLAY.H",
    "Coord_X": "FUNCTION.H",
    "Coord_Y": "FUNCTION.H",
    "FileClass": "spelled here, non-virtual, over stdio",
}

# Macros expand at the use site and never survive preprocessing.
SOURCE_ONLY = {"ICON_LEPTON_W"}

# What the stub itself supplies. Both directions are asserted, so the stub can
# neither lose a member nor drift into the Red Alert closure.
STUB_SYMBOLS = {
    "COORDINATE", "LEPTON", "cnc_long", "cnc_ulong", "LOW_WORD", "HIGH_WORD",
    "Coord_X", "Coord_Y", "MIN", "MAX", "ICON_LEPTON_W", "Distance",
    "FileClass", "HANDLE_TYPE", "NULL_HANDLE", "READ", "WRITE",
}
RA_ONLY = {"NoInitClass", "LEPTON_COMPOSITE", "COORD_COMPOSITE"}

# The exact flags the regen script writes into compile_commands.json.
def compile_flags(root: Path, file: str):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", str(REPO / "cpp" / "win32shim"),
        "-fsyntax-only", file,
    ]


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees, which is the only way to know the closure."""
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    return out.stdout if out.returncode == 0 else ""


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_fuse_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("fuse.cpp", "fuse.h", "fusestub.h", "fusestub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_fuse_td: %s is missing" % (root / name))

    cpp = root / "fuse.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    cpp.write_text(text)

    # `fuse.h` spells `COORDINATE` and `FileClass` before the class and has no
    # includes of its own, so the stub goes after the guard, in front of it.
    header = root / "fuse.h"
    htext = header.read_text()
    if '#include "fusestub.h"' not in htext:
        htext = htext.replace(
            "#ifndef FUSE_H\n",
            '#ifndef FUSE_H\n\n// The names the umbrella `function.h` used to '
            'supply.\n#include "fusestub.h"\n', 1)
        if '#include "fusestub.h"' not in htext:
            raise SystemExit("prepare_fuse_td: could not route fuse.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("fuse.cpp", "fuse.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_fuse_td: %s still includes %s" % (name, bad))

    # The extraction must compile, not merely preprocess, under exactly the
    # flags the regen script hands cpp2rust. `-fsyntax-only` keeps the objects
    # out of the tree; the flag list is otherwise identical.
    for name in ("fuse.cpp", "fusestub.cpp"):
        proc = subprocess.run(compile_flags(root, name), cwd=root,
                              capture_output=True, text=True, timeout=120)
        if proc.returncode != 0:
            first = next((line for line in proc.stderr.splitlines()
                          if "error:" in line), proc.stderr.strip()[:200])
            raise SystemExit(
                "prepare_fuse_td: %s does not compile (0 errors required): %s"
                % (name, first))

    # The closure names are still reached. Macros are checked in the source
    # because they expand at the use site; the rest in the preprocessed output.
    live = preprocess(root / "fuse.cpp")
    source = (root / "fuse.cpp").read_text(errors="replace")
    for name in SUPPLIED:
        haystack = source if name in SOURCE_ONLY else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_fuse_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own members must still be there.
    for marker in ("FuseClass::FuseClass", "FuseClass::Arm_Fuse",
                   "FuseClass::Fuse_Checkup", "FuseClass::Fuse_Write",
                   "FuseClass::Fuse_Read"):
        if marker not in live:
            raise SystemExit(
                "prepare_fuse_td: %r is missing from the source" % marker)

    # Exactly the closure, in both directions. The stub may not lose one of
    # its own names, and it may not carry the RA twin's extra spellings.
    stub = strip_comments((root / "fusestub.h").read_text()
                          + (root / "fusestub.cpp").read_text())
    for name in STUB_SYMBOLS:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_fuse_td: the stub no longer carries `%s`" % name)
    for name in RA_ONLY:
        if re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_fuse_td: the stub carries `%s`, which belongs to the "
                "Red Alert closure, not the Tiberian Dawn one" % name)
    for name in ("max", "min"):
        if re.search(r"\b%s\b" % name, stub):
            raise SystemExit(
                "prepare_fuse_td: the stub carries lower-case `%s`; the TD copy "
                "reaches the upper-case WIN32LIB/WWSTD.H template" % name)

    print("prepare_fuse_td: function.h routed at the closure stub (COORDINATE "
          "pinned to 32 bits, the TD Coord_X/Coord_Y, the upper-case MAX/MIN, "
          "ICON_LEPTON_W=256, Distance, and a non-virtual FileClass over stdio); "
          "fuse.cpp and fusestub.cpp compile to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
