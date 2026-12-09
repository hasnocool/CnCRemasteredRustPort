#!/usr/bin/env python3
"""Prepare the ``mapsel`` extraction for cpp2rust.

``REDALERT/MAPSEL.CPP`` is the map-selection screen. Measured, it is **110
own live lines** and reaches exactly ``CDTimerClass``, ``PaletteClass`` and
``SystemTimerClass``; the whole map-selection UI is inside the shipped
``#if (0)``, so the live body of ``Map_Selection`` is ``return NULL;``.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` in ``mapsel.cpp`` at the extraction's
   ``mapsel.h`` (the unit has no header in the shipped tree, so the header is
   written from ``FUNCTION.H``'s declarations and includes ``mapselstub.h``
   right after its guard).
2. Asserts every live member survived and that the ``#if (0)`` block is still
   the reason ``Map_Selection`` is a null return.
3. Asserts the stub carries exactly the measured closure -- the two timer
   classes, the palette and colour classes, the two palette globals, the
   cursor, the delay pump and the shipped constants -- and that no umbrella
   name leaked.
4. Compiles both translation units with the exact flags
   ``compile_commands.json`` uses and requires 0 errors.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapsel"

# The unit's live members and the shipped shape that makes Map_Selection null.
MEMBERS = (
    "char const * Map_Selection(void)",
    "int Mouse_Over_Spot(int house, int scenario)",
    "void Cycle_Call_Back_Delay(int time, PaletteClass &pal)",
    "void Set_Mouse(MouseType shape, int &start, int &count, int &delay, "
    "int &xspot, int &yspot)",
    "\treturn NULL;\n#if (0)//PG",
    "static CDTimerClass<SystemTimerClass> _ftimer;",
    "_ftimer = TIMER_SECOND/6;",
    "pal[254] = GamePalette[WHITE];",
    "pal[254].Adjust(val, BlackColor);",
    "pal.Set();",
    "const MapCoords[2][14][3]",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class RGBClass {",
    "void Adjust(int ratio, RGBClass const & rgb);",
    "class PaletteClass {",
    "RGBClass & operator[] (unsigned index)",
    "void Set(void) { SetCalls++; };",
    "extern PaletteClass GamePalette;",
    "extern RGBClass const BlackColor;",
    "class SystemTimerClass {",
    "class BasicTimerClass {",
    "class CDTimerClass : public BasicTimerClass<T> {",
    "int Get_Mouse_X(void);",
    "int Get_Mouse_Y(void);",
    "void Call_Back_Delay(int time);",
    "int32_t Get_System_Tick_Count(void);",
    "#define RESFACTOR 2",
    "#define TIMER_SECOND 60",
    "WHITE = 15",
    "MOUSE_NORMAL = 0",
    "MOUSE_CAN_ATTACK = 22",
)

# Names that belong to the umbrella's object model, never to this closure.
UMBRELLA_NAMES = (
    "function.h",
    "TechnoClass",
    "HouseClass",
    "HouseTypeClass",
    "ScenarioClass",
    "MapClass",
    "GadgetClass",
    "LinkClass",
    "AnimClass",
    "KeyboardClass",
)

# The shipped `RGBClass::Adjust` body, word for word.
ADJUST_BODY = (
    "ratio &= 0x00FF;",
    "int value = (int)rgb.Red - (int)Red;",
    "Red = (int)Red + (value * ratio) / 256;",
    "value = (int)rgb.Green - (int)Green;",
    "Green = (int)Green + (value * ratio) / 256;",
    "value = (int)rgb.Blue - (int)Blue;",
    "Blue = (int)Blue + (value * ratio) / 256;",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_unit(root: Path, name: str) -> None:
    result = subprocess.run(
        list(CLANG) + ["-fsyntax-only", str(root / name)],
        cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        raise SystemExit(
            "prepare_mapsel: %s does not compile with the harness flags" % name)


def route_umbrella(root: Path) -> None:
    cpp = root / "mapsel.cpp"
    text = cpp.read_text()
    routed = re.sub(r'#include\s+"function\.h"', '#include "mapsel.h"', text)
    if routed != text:
        cpp.write_text(routed)


def check_cpp(text: str) -> None:
    source = strip_comments(text)
    if re.search(r'#include\s+"function\.h"', source):
        raise SystemExit("prepare_mapsel: mapsel.cpp still includes function.h")
    if not re.search(r'#include\s+"mapsel\.h"', source):
        raise SystemExit("prepare_mapsel: mapsel.cpp does not include mapsel.h")
    for marker in MEMBERS:
        if marker not in text:
            raise SystemExit("prepare_mapsel: %r is missing" % marker)
    if source.count("#if (0)") != 1 or source.count("#endif") < 1:
        raise SystemExit(
            "prepare_mapsel: the shipped `#if (0)` guard around the map-"
            "selection UI is gone; Map_Selection would no longer be a null "
            "return")
    if "return NULL;\n#if (0)" not in source.replace("\r", "") and \
       "return NULL;\n#if (0)" not in text.replace("\r", ""):
        raise SystemExit(
            "prepare_mapsel: Map_Selection's live body is not `return NULL;`")
    if "#ifndef WIN32" not in source:
        raise SystemExit(
            "prepare_mapsel: the shipped WIN32 conditional is gone")


def check_header(text: str) -> None:
    source = strip_comments(text)
    if '#include "mapselstub.h"' not in source:
        raise SystemExit("prepare_mapsel: mapsel.h does not route at mapselstub.h")
    if source.index('#include "mapselstub.h"') < source.index("#define MAPSEL_H"):
        raise SystemExit(
            "prepare_mapsel: the stub include is not after the include guard")
    for decl in MEMBERS[:4]:
        if decl not in text:
            raise SystemExit("prepare_mapsel: mapsel.h lost %r" % decl)


def check_stub(text: str, cpp_stub: str) -> None:
    source = strip_comments(text)
    for marker in STUB_REQUIRED:
        if marker not in text:
            raise SystemExit("prepare_mapsel: the stub lost %r" % marker)
    for marker in ADJUST_BODY:
        if marker not in cpp_stub:
            raise SystemExit(
                "prepare_mapsel: the shipped RGBClass::Adjust body lost %r"
                % marker)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), source):
            raise SystemExit(
                "prepare_mapsel: the umbrella name %s leaked into the stub"
                % name)
    # The template base is accessed qualified where the shipped FTIMER.H is
    # not: clang does not accept a dependent base's member unqualified.
    if "BasicTimerClass<T>::Started" not in source:
        raise SystemExit(
            "prepare_mapsel: the dependent base's Started is not qualified")
    # The unit's closure is the one instantiation; a second timer declaration
    # would mean the stub is not the measured closure.
    if source.count("template<class T>") != 2:
        raise SystemExit(
            "prepare_mapsel: the stub should carry exactly the two timer "
            "templates")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root = root.resolve()
    cpp = root / "mapsel.cpp"
    header = root / "mapsel.h"
    stub = root / "mapselstub.h"
    cpp_stub = root / "mapselstub.cpp"
    for path in (cpp, header, stub, cpp_stub):
        if not path.is_file():
            raise SystemExit("prepare_mapsel: %s is missing" % path)

    route_umbrella(root)

    texts = {p.name: p.read_text() for p in (cpp, header, stub, cpp_stub)}
    for name, text in texts.items():
        source = strip_comments(text)
        if re.search(r'#include\s+"function\.h"', source):
            raise SystemExit("prepare_mapsel: %s still includes function.h" % name)

    check_cpp(texts["mapsel.cpp"])
    check_header(texts["mapsel.h"])
    check_stub(texts["mapselstub.h"], texts["mapselstub.cpp"])

    compile_unit(root, "mapsel.cpp")
    compile_unit(root, "mapselstub.cpp")

    print("prepare_mapsel: function.h routed at mapsel.h; the stub carries "
          "the two timer templates, PaletteClass/RGBClass, GamePalette/"
          "BlackColor and the cursor/delay recorders; both translation units "
          "compile")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
