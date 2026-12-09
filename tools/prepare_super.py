#!/usr/bin/env python3
"""Normalise the ``super`` extraction for cpp2rust.

``REDALERT/SUPER.CPP`` defines ``SuperClass``, one super weapon's charge
state: the countdown timer, the animation stage that follows it, the
suspend/one-time flags and the four EVA voices. It includes ``function.h``, the
umbrella that pulls in the whole object model, and measured the umbrella
contributes nothing the unit's live code reaches beyond the five spellings
``superstub.h`` carries.

This pre-pass is small because the closure was narrowed rather than the
umbrella dropped:

* ``super.cpp``'s ``#include "function.h"`` is routed at ``super.h``;
* ``super.h``'s ``#include "ftimer.h"`` is routed at ``superstub.h``, which
  supplies ``FrameTimerClass``, the flattened ``CDTimerClass<T>``,
  ``VoxType``, ``fixed``, ``min`` and ``Speak``, with the Win32 widths of the
  timer's ``long``/``unsigned long`` pinned to 32 bits;
* ``superstub.cpp`` holds the two definitions (``Frame`` and ``Speak``).

The shipped ``FTIMER.H`` carries a genuine C++ defect -- a derived template
reaching its dependent base's ``Started``/``Timer`` unqualified -- and the
narrowed class in the stub avoids it by flattening the two reached base members
into the countdown timer. That is why this extraction compiles to 0 errors
without repairing the vendor header.

Idempotent: every rewrite is guarded and the post-state is what is asserted.

Usage: prepare_super.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "super"

# The ten members the shipped `.cpp` defines, plus the three the header spells
# inline. All of them are the unit's own code and must survive the preprocessor.
CPP_MEMBERS = (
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
HEADER_MEMBERS = ("SuperClass(NoInitClass const & x)", "SuperClass(void)")

# The closure `superstub.h` must carry, spelled the way the shipped source
# needs it.
CLOSURE = ("extern int Frame;", "class FrameTimerClass", "NoInitClass",
           "class CDTimerClass", "unsigned int Started;", "unsigned int DelayTime;",
           "typedef enum VoxType : char", "VOX_NONE=-1", "class fixed",
           "inline int min(int value1, int value2)", "void Speak(VoxType voice);")

FORBIDDEN = ("function.h", "FUNCTION.H", "ftimer.h", "FTIMER.H", "jshell.h",
             "JSHELL.H", "conio.h")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """Errors from the exact flags `compile_commands.json` uses."""
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c",
         str(root / "super.cpp"), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    return out.stderr.count("error:")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_super: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("super.cpp", "super.h", "superstub.h", "superstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_super: %s is missing" % (root / name))

    # The umbrella goes; the stub and the module's own header take its place.
    cpp = root / "super.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "super.h"\n', text, flags=re.I)
    text = re.sub(r'#include "super\.h"\n(#include "super\.h"\n)+',
                  '#include "super.h"\n', text)
    cpp.write_text(text)
    if '#include "super.h"' not in cpp.read_text():
        raise SystemExit("prepare_super: super.cpp is not routed at super.h")

    # `super.h` reaches the closure stub, the way `door.h` and `facing.h` do.
    header = root / "super.h"
    htext = header.read_text()
    htext = re.sub(r'#include[ \t]*"ftimer\.h"[ \t]*\n', "", htext)
    if '#include "superstub.h"' not in htext:
        htext = htext.replace(
            "#ifndef SUPER_H\n",
            "#ifndef SUPER_H\n\n// The closure `super.cpp` needs from the object "
            "model: the frame clock, the\n// countdown timer it drives, the EVA "
            "voice type, the fixed-point number the\n// animation stage is built "
            "from, and the voice sink. `superstub.h` carries\n// exactly that.\n"
            '#include "superstub.h"\n', 1)
        header.write_text(htext)
        if '#include "superstub.h"' not in header.read_text():
            raise SystemExit("prepare_super: could not route super.h at the stub")
    else:
        header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("super.cpp", "super.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_super: %s still includes %s" % (name, bad))

    # The unit's own code is still there.
    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_super: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_super: %r is missing from the header" % marker)

    # The stub carries exactly the closure the live code reaches -- and the
    # pinned widths, so a 64-bit `long` cannot silently widen the countdown.
    stub = strip_comments((root / "superstub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_super: the stub does not carry %r" % marker)
    for widened in ("unsigned long Started", "unsigned long DelayTime",
                    "extern long Frame"):
        if widened in stub:
            raise SystemExit(
                "prepare_super: the stub carries an unpinned width (%r)"
                % widened)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_super: %d errors remain in the extraction" % errors)

    print("prepare_super: function.h routed at super.h, ftimer.h at the closure "
          "stub; extraction compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
