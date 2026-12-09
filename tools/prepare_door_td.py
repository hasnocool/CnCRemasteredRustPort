#!/usr/bin/env python3
"""Normalise the ``door_td`` extraction for cpp2rust.

``TIBERIANDAWN/DOOR.CPP`` is ``DoorClass``: a door's state machine -- closed,
opening, open, closing -- driven by a ``StageClass`` that counts frames. It
includes ``function.h``, the umbrella that pulls in the whole object model.

The Tiberian Dawn twin is **not** the Red Alert one behind the umbrella:

* The TD ``STAGE.H`` carries its clock in plain bytes -- ``unsigned short
  Stage``, ``unsigned char StageTimer``, ``unsigned char Rate`` -- and
  ``Graphic_Logic()`` decrements ``StageTimer`` once per frame. It does not
  instantiate ``CDTimerClass<FrameTimerClass>``, so the Red Alert closure's
  ``FrameTimerClass``, ``Frame`` global and ``<conio.h>`` problem do not exist
  here.
* The TD ``FTIMER.H`` (88 lines) declares only ``TCountDownTimerClass``, with
  direct, non-template member access. The Red Alert ``FTIMER.H``'s
  ``TTimerClass<T>``/``CDTimerClass<T>`` dependent-base defect -- the 16
  ``QUALIFIED_SITES`` this pre-pass re-checks -- has **no site in the TD copy**:
  the sites run to line 713 and the file ends at line 88. The measured
  pre-repair error count for the TD extraction is therefore **0**, not Red
  Alert's 19. Both numbers are recorded in the evidence file; this script
  asserts the TD number rather than assuming the Red Alert record.

What this pre-pass does:

1. Routes ``#include "function.h"`` at ``door.h`` + ``doorstub.h``, and inserts
   the stub include after ``door.h``'s ``#ifndef`` guard (the K1 shape the
   recipe names).
2. Re-measures the TD ``FTIMER.H`` against ``QUALIFIED_SITES``: it asserts none
   of the 16 line numbers exists, so the repair is vacuous by measurement, not
   by inheritance from the RA record.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts every member of the module and of the stage driver survives, and
   that the stub carries exactly the closure -- ``StageClass`` via ``STAGE.H``
   and nothing else.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "door_td"
VENDOR_FTIMER = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "FTIMER.H"

# Red Alert's 16 qualification sites, re-derived against the TD header rather
# than copied: none is in range in the 88-line TD file, and none of the
# dependent-base spellings exists there. Kept as a tuple so the check is
# falsifiable if the vendor header ever changes.
QUALIFIED_SITES = (317, 345, 373, 399, 401, 423, 424, 448,
                   566, 598, 630, 661, 663, 688, 689, 713)

# The five members the shipped source defines.
MEMBERS = ("DoorClass::DoorClass", "DoorClass::AI", "DoorClass::Open_Door",
           "DoorClass::Close_Door", "DoorClass::Door_Stage")

# The inline members of the stage driver the module drives.
STAGE_MEMBERS = ("Graphic_Logic", "Fetch_Stage", "Fetch_Rate", "Set_Stage",
                 "Set_Rate")

# The closure the stub must carry, and nothing more.
STUB_INCLUDES = ("stage.h",)

CLANG = ("clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(root / "door.cpp"),
                       "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def measure_td_ftimer() -> tuple:
    """Re-apply ``QUALIFIED_SITES`` to the shipped TD ``FTIMER.H``, in memory.

    Returns ``(lines, sites_in_range, rewritten)``. Nothing is written: the
    vendor tree is read-only. The regexes are exactly the Red Alert pre-pass's,
    so the TD answer is measured with the same instrument.
    """
    lines = VENDOR_FTIMER.read_text().splitlines()
    in_range = [s for s in QUALIFIED_SITES if s <= len(lines)]
    rewritten = 0
    for line_no in in_range:
        before = lines[line_no - 1]
        lines[line_no - 1] = re.sub(r"(?<![\w.>])Started(?!\s*[:(])",
                                    "this->Started", lines[line_no - 1])
        lines[line_no - 1] = re.sub(r"(?<![\w.>])Timer\b(?!\s*[:(<])",
                                    "this->Timer", lines[line_no - 1])
        if lines[line_no - 1] != before:
            rewritten += 1
    return len(lines), len(in_range), rewritten


def route_umbrella(root: Path) -> None:
    cpp = root / "door.cpp"
    text = cpp.read_text()
    if '#include "doorstub.h"' not in text:
        new = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                     '#include "door.h"\n#include "doorstub.h"\n', text,
                     flags=re.I)
        if new == text:
            raise SystemExit(
                "prepare_door_td: door.cpp does not include function.h and is "
                "not routed at the stub either")
        cpp.write_text(new)


def route_header(root: Path) -> None:
    header = root / "door.h"
    htext = header.read_text()
    if '#include "doorstub.h"' not in htext:
        htext = htext.replace(
            '#ifndef DOOR_H\n',
            '#ifndef DOOR_H\n\n// The one name the umbrella `function.h` used '
            'to supply.\n#include "doorstub.h"\n', 1)
        if '#include "doorstub.h"' not in htext:
            raise SystemExit("prepare_door_td: could not route door.h at the stub")
        header.write_text(htext)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_door_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("door.cpp", "door.h", "stage.h", "doorstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_door_td: %s is missing" % (root / name))

    route_umbrella(root)
    route_header(root)

    # The umbrella is gone from every source the closure carries.
    for name in ("door.cpp", "door.h", "stage.h", "doorstub.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h",
                    "key.h", "ftimer.h", "FTIMER.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_door_td: %s still includes %s" % (name, bad))

    # The RA closure's timer machinery must not have been carried over: the TD
    # stage driver is byte-based and does not reach it.
    stage_body = strip_comments((root / "stage.h").read_text())
    for bad in ("CDTimerClass", "FrameTimerClass", "TTimerClass",
                "BasicTimerClass", "Frame"):
        if re.search(r"\b%s\b" % bad, stage_body):
            raise SystemExit(
                "prepare_door_td: the TD stage driver reaches %s, so the "
                "closure is not the byte-based one measured" % bad)

    # The stub carries exactly one include: STAGE.H, the whole closure.
    stub = strip_comments((root / "doorstub.h").read_text())
    includes = re.findall(r'#include[ \t]*"([^"]+)"', stub)
    if tuple(includes) != STUB_INCLUDES:
        raise SystemExit(
            "prepare_door_td: the stub includes %r, the closure is %r"
            % (includes, list(STUB_INCLUDES)))
    if "class StageClass" not in stage_body:
        raise SystemExit("prepare_door_td: STAGE.H does not define StageClass")

    # The TD FTIMER.H, re-measured with the Red Alert instrument.
    lines, in_range, rewritten = measure_td_ftimer()
    if in_range:
        raise SystemExit(
            "prepare_door_td: %d of the 16 QUALIFIED_SITES are now in range in "
            "the TD FTIMER.H; the twin's premise changed, re-measure" % in_range)
    if rewritten:
        raise SystemExit(
            "prepare_door_td: the qualification rewrote %d TD FTIMER.H lines"
            % rewritten)

    # The module's own members and the stage driver's are still there.
    source = strip_comments((root / "door.cpp").read_text())
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_door_td: %r is missing from the source" % marker)
    for marker in STAGE_MEMBERS:
        if not re.search(r"\b%s\s*\(" % marker, stage_body):
            raise SystemExit(
                "prepare_door_td: the stage driver's %r is missing" % marker)

    before = compile_errors(root)
    if before:
        raise SystemExit(
            "prepare_door_td: the prepared extraction compiles with %d errors "
            "(the TD FTIMER.H has no dependent-base site: %d of 16 in range, "
            "%d rewritten)" % (before, in_range, rewritten))

    print("prepare_door_td: function.h routed at the closure stub; the "
          "FTIMER.H dependent-base defect re-measured against TD: %d line "
          "file, %d of 16 sites in range, %d rewritten, %d compile errors "
          "(Red Alert's record is 19-to-0)" % (lines, in_range, rewritten, before))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
