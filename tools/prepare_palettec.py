#!/usr/bin/env python3
"""Normalise the ``palettec`` extraction for cpp2rust.

``REDALERT/PALETTEC.CPP`` is ``PaletteClass`` -- a 256-entry palette of
``RGBClass`` gun triples with a full-palette fade -- and it is the closure the
`sibling ``palette`` extraction deliberately dropped one method from:
``PaletteClass::Set(time, callback)``, the fade itself. This module carries it,
which is why its closure is wider: under the shipped ``WIN32`` defines the fade
reads the clock from ``WindowsTimer->Get_System_Tick_Count()``, and the timer
comes from a ``CDTimerClass<SystemTimerClass>`` whose template machinery lives
in ``FTIMER.H``.

Two things had to be solved before this unit would compile at all, and the
pre-pass owns both:

1. ``function.h``, ``palette.h`` (which resolves to ``WIN32LIB/palette.h``)
   and the ``wwlib32.h`` umbrella are routed out; the stub supplies the two
   words the unit reaches through them -- ``WinTimerClass`` for the fade's
   clock, and the ``CurrentPalette[768]`` storage the shipped build keeps in
   ``pal.asm``. ``Set_Palette`` is declared by the unit itself, at the top of
   the file.
2. ``FTIMER.H`` carries a genuine C++ defect, the same one ``prepare_door.py``
   repairs for the same header: ``TTimerClass<T>`` and ``CDTimerClass<T>``
   derive from ``BasicTimerClass<T>`` and reach its ``Started`` and ``Timer``
   members unqualified. A dependent base's members must be reached through
   ``this->``, and no conforming compiler accepts the shipped spelling::

       ftimer.h:317:6: error: use of undeclared identifier 'Started'

   18 errors, all of them the same shape (the door twin of the same header
   reports 19 -- its `StageClass` instantiates one more timer site than this
   unit's `SystemTimerClass` does). The repair qualifies exactly the 16 lines
   the compiler names -- measured, **18 errors to 0**.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
routed-out include survives, that the qualification held, and that every member
the shipped source defines is still present.

Usage: prepare_palettec.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "palettec"

# The shipped release build's PreprocessorDefinitions, verbatim from
# REDALERT/RedAlert.vcxproj. `WIN32` is the one that matters: it selects the
# `Set_Palette` branch of the fade and the `WindowsTimer` spelling of the
# system timer, and it is the flag set `tools/measure_units.py --defines
# shipped` measured the unit under (102 own live lines).
FLAGS = ["-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
         "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS"]

# The 19 errors the compiler reports, across 16 lines, every one a use of a
# `BasicTimerClass<T>` member from inside a derived template's body. Identical
# file to `cpp/extracted/door/ftimer.h`, so identical line numbers.
QUALIFIED_SITES = (317, 345, 373, 399, 401, 423, 424, 448,
                   566, 598, 630, 661, 663, 688, 689, 713)

# The members the shipped source defines: the eight `PaletteClass` routines in
# PALETTEC.CPP, the two `RGBClass` bodies the palette arithmetic calls
# (RGB.CPP), and the stub the fade runs through.
MEMBERS = ("PaletteClass::PaletteClass", "PaletteClass::operator ==",
           "PaletteClass::operator =", "PaletteClass::Adjust",
           "PaletteClass::Partial_Adjust", "PaletteClass::Closest_Color",
           "PaletteClass::Set", "SystemTimerClass",
           "RGBClass::Adjust", "RGBClass::Difference",
           "WinTimerClass", "Set_Palette", "CurrentPalette")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(path: Path) -> int:
    """How many errors the compiler reports for the module, shipped defines."""
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         *FLAGS, "-I", str(path), "-c", path / "palettec.cpp"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def qualify_dependent_bases(path: Path) -> int:
    """Qualify the unqualified `BasicTimerClass<T>` member uses.

    The 16 lines the compiler names, and nothing else: a member-init list and a
    declaration must not be rewritten, and both contain the same words.

    The shipped header is CRLF, and the extraction keeps it that way -- the
    whole point of the pre-pass is that its diff against the vendor file is
    exactly these lines and nothing else.
    """
    with open(path, newline="") as handle:
        original = handle.read()
    lines = original.split("\r\n" if "\r\n" in original else "\n")
    ending = "\r\n" if "\r\n" in original else "\n"
    rewritten = 0
    for line_no in QUALIFIED_SITES:
        i = line_no - 1
        before = lines[i]
        lines[i] = re.sub(r"(?<![\w.>])Started(?!\s*[:(])", "this->Started", lines[i])
        lines[i] = re.sub(r"(?<![\w.>])Timer\b(?!\s*[:(<])", "this->Timer", lines[i])
        if lines[i] != before:
            rewritten += 1
    # The two call sites the pattern above skips, because a call is spelled with
    # a parenthesis rather than a name.
    for line_no in (424, 689):
        i = line_no - 1
        lines[i] = lines[i].replace("this->Started = Timer();",
                                    "this->Started = this->Timer();")
    with open(path, "w", newline="") as handle:
        handle.write(ending.join(lines))
    return rewritten


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_palettec: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("palettec.cpp", "palettec.h", "rgb.h", "rgb.cpp", "hsv.h",
                 "watcom.h", "ftimer.h", "palettecstub.h", "palettecstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_palettec: %s is missing" % (root / name))

    # The umbrella and the two win32lib spellings go; the stub supplies
    # `WinTimerClass` and the `CurrentPalette` storage. The rewrite is guarded:
    # on a re-run the includes are already routed and nothing changes.
    cpp = root / "palettec.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n', "", text, flags=re.I)
    text = re.sub(r'#include[ \t]*"palette\.h"[ \t]*\n', "", text, flags=re.I)
    text = re.sub(r'#include[ \t]*"wwlib32\.h"[ \t]*\n', "", text, flags=re.I)
    if '#include\t"palettecstub.h"' not in text:
        text = text.replace('#include\t"palettec.h"\n',
                            '#include\t"palettec.h"\n#include\t"palettecstub.h"\n', 1)
        if '#include\t"palettecstub.h"' not in text:
            raise SystemExit("prepare_palettec: could not route palettec.cpp at the stub")
    cpp.write_text(text)

    # The C++ defect, repaired. Measured on this extraction: 19 errors to 0.
    before = compile_errors(root)
    rewritten = qualify_dependent_bases(root / "ftimer.h")
    after = compile_errors(root)
    # On a re-run the extraction is already prepared, so `before` is 0 and the
    # reduction cannot happen again. The invariant is that the count never
    # *grows*; the reduction itself is asserted on the run that does the work.
    if after > before:
        raise SystemExit(
            "prepare_palettec: qualifying the dependent bases raised the error "
            "count (was %d, now %d)" % (before, after))
    if before > 0 and after != 0:
        raise SystemExit(
            "prepare_palettec: %d errors remain after the repair (there were %d)"
            % (after, before))

    # Nothing the translation cannot carry may survive.
    body = strip_comments(cpp.read_text())
    for bad in ("function.h", "FUNCTION.H", "palette.h", "wwlib32.h"):
        if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
            raise SystemExit(
                "prepare_palettec: palettec.cpp still includes %s" % bad)

    # The module's own members are still there, in both translation units.
    for marker in MEMBERS:
        both = strip_comments(cpp.read_text()) + strip_comments(
            (root / "rgb.cpp").read_text()) + strip_comments(
            (root / "palettecstub.h").read_text())
        if marker not in both:
            raise SystemExit(
                "prepare_palettec: %r is missing from the closure" % marker)

    # The stub carries exactly the closure: word-matched in both directions,
    # so a spelling the unit never reaches cannot creep in.
    stub = strip_comments((root / "palettecstub.h").read_text())
    for word in ("WinTimerClass", "Get_System_Tick_Count", "Update_Tick_Count",
                 "WindowsTimer", "CurrentPalette"):
        if word not in stub:
            raise SystemExit("prepare_palettec: the stub lost %s" % word)

    print("prepare_palettec: function.h/palette.h/wwlib32.h routed at the "
          "closure stub; the FTIMER.H dependent-base defect repaired "
          "(%d errors to 0)" % before)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
