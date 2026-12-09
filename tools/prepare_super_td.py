#!/usr/bin/env python3
"""Prepare the ``super_td`` extraction for cpp2rust.

``TIBERIANDAWN/SUPER.CPP`` is ``SuperClass``. It includes ``function.h``, the
umbrella that pulls in the whole object model, and its own header includes
``ftimer.h``. Measured: 137 own live lines, one ``*Class`` (``SuperClass``), and
a closure of exactly five names besides the class: ``VoxType``,
``TCountDownTimerClass``, ``Frame``, ``Speak``, ``Fixed_To_Cardinal`` and
``Cardinal_To_Fixed``. Every one is transcribed from shipped source:

* ``VoxType``/``VOX_NONE`` -- ``DEFINES.H:2326-2428``, verbatim.
* ``TCountDownTimerClass`` -- ``FTIMER.H:41-87``, narrowed to the reached
  members. Its frame counters are the shipped four-byte ``long``, pinned to
  ``int32_t`` because this host's ``long`` is eight bytes.
* ``Frame`` -- ``EXTERNS.H:112``'s ``extern long Frame``, pinned the same way.
* ``Speak`` -- ``FUNCTION.H:325``, at the one-argument call this unit makes.
* ``Fixed_To_Cardinal``/``Cardinal_To_Fixed`` -- ``JSHELL.H:221-242``'s MSVC
  inline assembly, transcribed statement for statement. The zero-base
  pass-through in ``Cardinal_To_Fixed`` is the one that is easy to lose and
  ``Anim_Stage`` can reach.

What the pre-pass does:

1. routes ``function.h`` at ``super.h`` plus ``superstub.h`` in the source, and
   ``ftimer.h`` at ``superstub.h`` in the header;
2. asserts both are gone, that the extraction compiles to **0 errors** under
   exactly the flags ``compile_commands.json`` uses, and that the class's own
   member functions are still present;
3. asserts every closure name is reached and that the stub carries exactly that
   closure -- no Red Alert timer machinery, no umbrella leftovers.

Idempotent: every rewrite is guarded, and the post state is asserted on every
run, not the reduction.

Usage: prepare_super_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "super_td"
REPO = Path(__file__).resolve().parent.parent

STUB = '#include\t"super.h"\n#include\t"superstub.h"'
UMBRELLA = '#include\t"function.h"'
TIMER = '#include\t"ftimer.h"'

# The names the object model supplied, and where each shipped spelling lives.
SUPPLIED = {
    "VoxType": "DEFINES.H:2326-2428",
    "VOX_NONE": "DEFINES.H:2327",
    "TCountDownTimerClass": "FTIMER.H:41-87",
    "Frame": "EXTERNS.H:112",
    "Speak": "FUNCTION.H:325",
    "Fixed_To_Cardinal": "JSHELL.H:221-231",
    "Cardinal_To_Fixed": "JSHELL.H:234-242",
}

# What the stub itself supplies. Both directions are asserted, so the stub can
# neither lose a member nor drift into the Red Alert closure.
STUB_SYMBOLS = set(SUPPLIED) | {
    "cnc_long", "Started", "DelayTime",
}

# `REDALERT/FTIMER.H`'s template pair and the RA umbrella's classes are not in
# this closure.
RA_ONLY = {"CDTimerClass", "FrameTimerClass", "function.h", "ftimer.h"}

# The unit's own live member functions.
MEMBERS = (
    "SuperClass::SuperClass",
    "SuperClass::Suspend",
    "SuperClass::Enable",
    "SuperClass::Remove",
    "SuperClass::Recharge",
    "SuperClass::Discharged",
    "SuperClass::AI",
    "SuperClass::Anim_Stage",
    "SuperClass::Impatient_Click",
    "SuperClass::Forced_Charge",
)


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
        print("prepare_super_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("super.cpp", "super.h", "superstub.h", "superstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_super_td: %s is missing" % (root / name))

    cpp = root / "super.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    if '#include "super.h"' not in text and '#include\t"super.h"' not in text:
        raise SystemExit("prepare_super_td: could not route super.cpp at the "
                         "extraction header")
    cpp.write_text(text)

    header = root / "super.h"
    htext = header.read_text()
    if TIMER in htext:
        htext = htext.replace(TIMER, '#include\t"superstub.h"', 1)
    elif '#include "ftimer.h"' in htext:
        htext = htext.replace('#include "ftimer.h"', '#include "superstub.h"', 1)
    if '#include	"superstub.h"' not in htext and '#include "superstub.h"' not in htext:
        raise SystemExit("prepare_super_td: could not route super.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("super.cpp", "super.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "ftimer.h", "FTIMER.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_super_td: %s still includes %s" % (name, bad))

    # The extraction must compile, not merely preprocess, under exactly the
    # flags the regen script hands cpp2rust. `-fsyntax-only` keeps the objects
    # out of the tree; the flag list is otherwise identical.
    for name in ("super.cpp", "superstub.cpp"):
        proc = subprocess.run(compile_flags(root, name), cwd=root,
                              capture_output=True, text=True, timeout=120)
        if proc.returncode != 0:
            first = next((line for line in proc.stderr.splitlines()
                          if "error:" in line), proc.stderr.strip()[:200])
            raise SystemExit(
                "prepare_super_td: %s does not compile (0 errors required): %s"
                % (name, first))

    # The closure names are still reached. `VOX_NONE` is an enumerator, so it
    # is checked in the source and in the preprocessed output.
    live = preprocess(root / "super.cpp")
    if not live:
        raise SystemExit("prepare_super_td: the extraction does not preprocess")
    for name in SUPPLIED:
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_super_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own members must still be there.
    for marker in MEMBERS:
        if marker not in live:
            raise SystemExit(
                "prepare_super_td: %r is missing from the source" % marker)

    # Exactly the closure, in both directions.
    stub = strip_comments((root / "superstub.h").read_text()
                          + (root / "superstub.cpp").read_text())
    for name in STUB_SYMBOLS:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_super_td: the stub no longer carries `%s`" % name)
    for name in RA_ONLY:
        if re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_super_td: the stub carries `%s`, which belongs to the "
                "Red Alert timer machinery, not the Tiberian Dawn one" % name)

    print("prepare_super_td: function.h and ftimer.h routed at the closure stub "
          "(VoxType, the shipped TCountDownTimerClass over the pinned four-byte "
          "Frame, Speak, and both JSHELL.H fixed-point scalers); super.cpp and "
          "superstub.cpp compile to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
