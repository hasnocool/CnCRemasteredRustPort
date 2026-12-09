#!/usr/bin/env python3
"""Normalise the ``power_td`` extraction for cpp2rust.

``TIBERIANDAWN/POWER.CPP`` is the sidebar power bar: the constructor's null
state, the ``One_Time`` geometry, the ``Draw_It`` clip windows and shape
draws, the ``AI`` bounce animation, ``Power_Height``'s curve, the
``Refresh_Cells`` intercept and the nested ``PowerButtonClass::Action`` --
187 own live lines. It includes ``function.h``, the umbrella that pulls in
the whole object model.

The closure those live lines reach is the flattened ``RadarClass`` base, the
``DisplayClass::Flag_To_Redraw`` member reached through the chain, the
``GadgetClass``/``PowerButtonClass`` gadget pair, the ``MouseClass Map``
chain surface, the ``HouseClass`` power/drain state and the display/shape
closure; ``cpp/extracted/power_td/powerstub.h`` supplies all of them,
de-virtualised, and ``powerstub.cpp`` is the second TU (the recorders, not
translated).

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``power.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard and
   drops the shipped ``radar.h`` include it replaces.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts all members survived, that the stub carries exactly the closure,
   and that no umbrella name leaked in.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "power_td"

# The definitions the shipped unit owns.
MEMBERS = (
    "PowerClass::PowerClass",
    "PowerClass::Init_Clear",
    "PowerClass::One_Time",
    "PowerClass::Draw_It",
    "PowerClass::AI",
    "PowerClass::Refresh_Cells",
    "PowerClass::Power_Height",
    "PowerClass::PowerButtonClass::Action",
)

# The stub's exact closure (a representative line per class/member).
STUB_REQUIRED = (
    "class GraphicViewPortClass {",
    "class HouseClass {",
    "int Power_Fraction(void) const;",
    "class MixFileClass {",
    "static void const * Retrieve(char const *filename);",
    "void const * Hires_Retrieve(char *name);",
    "void CC_Draw_Shape(",
    "int Get_Resolution_Factor(void);",
    "class GadgetClass {",
    "int Action(unsigned flags, KeyNumType & key);",
    "class RadarClass {",
    "void One_Time(void);",
    "void Init_Clear(void);",
    "void Draw_It(bool complete=false);",
    "void AI(KeyNumType &input, int x, int y);",
    "void Refresh_Cells(CELL cell, short const *list);",
    "void Flag_To_Redraw(bool complete=false);",
    "class MouseClass {",
    "bool Override_Mouse_Shape(MouseType mouse, bool wwsmall=false);",
    "void Help_Text(int text, int x=-1, int y=-1, int color=LTGREY,",
    "extern MouseClass Map;",
    "extern HouseClass *PlayerPtr;",
    "extern int WindowList[][8];",
    "void CNC_Record_Base(",
    "void CNC_Record_Draw(",
    "int Bound(int original, int min, int max);",
    "#define REFRESH_SIDEBAR 32766",
    "#define TXT_POWER_OUTPUT      682",
    "#define TXT_POWER_OUTPUT_LOW  683",
    "#define CC_GREEN 3",
    "#define SHAPE_WIN_REL  0x0010",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("CCFileClass", "GamePalette", "function.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "power.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "power.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text) is not None:
        cpp.write_text(re.sub(r'#include\s+"function\.h"',
                              '#include "power.h"', text))


def insert_stub(root: Path) -> None:
    header = root / "power.h"
    text = header.read_text()
    if '#include "powerstub.h"' not in text:
        guard = "#ifndef POWER_H\n#define POWER_H"
        if guard in text:
            text = text.replace(
                guard,
                '#ifndef POWER_H\n#include "powerstub.h"\n#define POWER_H',
                1)
    # The stub replaces the shipped base the header pulled in.
    text = text.replace('#include "radar.h"\n', "")
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "power.cpp").read_text()
    header = (root / "power.h").read_text()
    stub = (root / "powerstub.h").read_text()

    if re.search(r'#include\s+"power\.h"', cpp) is None:
        raise SystemExit("prepare_power_td: power.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_power_td: the umbrella include survived")
    if re.search(r'#include\s+"radar\.h"', cpp + header + stub):
        raise SystemExit("prepare_power_td: the radar include survived")
    if not re.search(r"#ifndef POWER_H\n#include \"powerstub\.h\"\n"
                     r"#define POWER_H", header):
        raise SystemExit("prepare_power_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_power_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_power_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_power_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_power_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_power_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
