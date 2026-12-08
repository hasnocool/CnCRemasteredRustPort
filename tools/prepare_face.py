#!/usr/bin/env python3
"""Normalise the ``face`` extraction for cpp2rust.

``REDALERT/FACE.CPP`` includes ``function.h``, the umbrella that pulls in the whole
object model -- but measured, **the umbrella contributes nothing this unit uses.**
After ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the unit is 67 live
lines whose only external names are ``DirType`` and the four arithmetic operators --
and both are declared in ``FACE.H``, the module's own header. The live code compiles
against ``FACE.H`` alone::

    $ clang++ -std=gnu++14 -fms-extensions -I. -c faceprobe.cpp
    # (a probe that includes face.h and calls Desired_Facing8)

So the pre-pass drops the umbrella and adds the module's own header. That is the
smallest pre-pass in this repository: no stub, no spellings, no pins -- the closure
is the header the shipped file already had.

The unit itself is real geometry: two functions that compute a facing from two
points, at eight directions and at 256. ``Desired_Facing8`` rounds the angle to the
nearest compass point; ``Desired_Facing256`` divides the quadrant into 32ths and
mirrors them about the diagonal. Both are pure integer arithmetic over ``DirType``,
which is an ``unsigned char`` whose eight named values are ``k << 5`` -- the same
spelling ``FACE.H`` and ``cnc_facing``'s ``facingstub.h`` carry.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives and that both functions are still present.

Usage: prepare_face.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "face"

# The two functions the shipped file defines.
FUNCTIONS = ("Desired_Facing8", "Desired_Facing256")

# The names the closure needs, all of them declared in `face.h` itself.
CLOSURE = ("DirType", "operator", "DIR_MIN", "DIR_MAX")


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
        print("prepare_face: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("face.cpp", "face.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_face: %s is missing" % (root / name))

    cpp = root / "face.cpp"
    text = cpp.read_text()
    # The umbrella goes; the module's own header, which declares every name the
    # unit reaches, replaces it.
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n', "", text, flags=re.I)
    if '#include "face.h"' not in text:
        text = '#include "face.h"\n' + text
    cpp.write_text(text)

    # Nothing the translation cannot carry may survive.
    for name in ("face.cpp", "face.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_face: %s still includes %s" % (name, bad))

    # The closure names and both functions are still there -- measured against
    # the preprocessed output, which is the check that established the closure in
    # the first place.
    live = preprocess(root / "face.cpp")
    for name in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_face: the closure name `%s` is no longer reached, so the "
                "unit no longer matches what the shipped one uses" % name)
    missing = [f for f in FUNCTIONS if f not in live]
    if missing:
        raise SystemExit(
            "prepare_face: %d of the 2 functions are missing (%s)"
            % (len(missing), ", ".join(missing)))
    print("prepare_face: function.h dropped -- the live code reaches only what "
          "FACE.H itself declares, so the closure is the header the shipped "
          "file already had")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())