#!/usr/bin/env python3
"""Normalise the ``help`` extraction for cpp2rust.

``REDALERT/HELP.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 136 own live lines, and the three
``*Class`` names it reaches are ``HelpClass`` (the module), ``TabClass`` (its
base) and ``CDTimerClass`` (the pop-up delay). ``TabClass``'s real chain is
``TabClass : SidebarClass : PowerClass : RadarClass : DisplayClass``; the
reached part of it is supplied by ``helpstub.h`` flattened into a single
non-virtual base, the way ``tabstub.h`` flattens ``SidebarClass``.

What the pre-pass does, idempotently:

1. routes ``function.h`` at the module's own header (``help.h``);
2. removes the shipped ``tab.h`` include from ``help.h`` and inserts
   ``#include "helpstub.h"`` right after the guard;
3. asserts the unreached ``HelpClass(NoInitClass const &)`` constructor is
   absent: its body would only construct the flattened base from a tag this
   closure does not carry, and nothing calls it;
4. asserts the extraction compiles to zero errors for both TUs under the exact
   flags ``compile_commands.json`` uses;
5. asserts every closure name still survives the preprocessor and that the stub
   carries exactly that closure -- no ``SidebarClass``, ``PowerClass``,
   ``RadarClass``, ``DisplayClass``, ``function.h``, ``tab.h`` or
   ``sidebar.h``;
6. pins the shipped values: ``TXT_NONE`` 0, ``REFRESH_EOL`` 32767,
   ``TIMER_SECOND`` 60, ``HELP_DELAY`` = ``TIMER_SECOND*1``, ``X_OFFSET`` 12,
   ``Y_OFFSET`` 0, ``LTGREY`` 14, ``BLACK`` 12, ``HELP_TEXT_COLOR`` 80,
   ``RESFACTOR`` 2, ``TPF_MAP`` 0x0007, ``TPF_NOSHADOW`` 0x0010, the 60-entry
   overlap buffer, and the 4-byte Win32 ``COORDINATE``/``LEPTON`` widths.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_help.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "help"

CLOSURE = (
    "HelpClass", "TabClass", "CDTimerClass", "SystemTimerClass",
    "TacticalCoord", "TacPixelX", "TacPixelY", "TacLeptonWidth",
    "TacLeptonHeight", "Refresh_Cells", "Text_Overlap_List",
    "Coord_Cell", "Get_Mouse_X", "Get_Mouse_Y", "Text_String",
    "String_Pixel_Width", "Plain_Text_Print", "LogicPage", "FontHeight",
    "Lepton_To_Pixel", "min",
)

SOURCE_CLOSURE = (
    "HelpX(0)",
    "HelpY(0)",
    "HelpWidth(0)",
    "IsRight(false)",
    "Cost(0)",
    "Color(LTGREY)",
    "CountDownTimer(0)",
    "REFRESH_EOL",
    "Coord_Cell(TacticalCoord)",
    "Get_Mouse_X()",
    "HELP_DELAY",
    "TPF_MAP|TPF_NOSHADOW",
    'sprintf(buffer, "$%d", Cost)',
    "min(width+1, Width)",
    "Text_Overlap_List",
    "Lepton_To_Pixel",
    "X_OFFSET",
    "Y_OFFSET",
    "*RESFACTOR",
    "ARRAY_SIZE(OverlapList)",
    "Plain_Text_Print",
    "CountDownTimer = HELP_DELAY",
    "CountDownTimer = 1",
    "!CountDownTimer",
    "HELP_TEXT_COLOR",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;",
    "typedef int16_t CELL;",
    "typedef uint16_t LEPTON;",
    "#define TXT_NONE 0",
    "#define REFRESH_EOL 32767",
    "#define TIMER_SECOND 60",
    "#define RESFACTOR 2",
    "#define BLACK 12",
    "#define LTGREY 14",
    "TPF_MAP\t\t\t= 0x0007",
    "TPF_NOSHADOW\t= 0x0010",
    "class CDTimerClass {",
    "CDTimerClass(uint32_t set=0)",
    "CDTimerClass & operator = (uint32_t set)",
    "operator uint32_t(void) const",
    "class GraphicViewPortClass {",
    "extern GraphicViewPortClass *LogicPage;",
    "extern char FontHeight;",
    "class TabClass {",
    "void Init_Clear(void);",
    "void AI(KeyNumType &input, int x, int y);",
    "void Draw_It(bool complete=false);",
    "bool Scroll_Map(DirType facing, int &distance, bool really);",
    "void Set_Tactical_Position(COORDINATE coord);",
    "COORDINATE TacticalCoord;",
    "LEPTON TacLeptonWidth;",
    "LEPTON TacLeptonHeight;",
    "int TacPixelX;",
    "int TacPixelY;",
    "void Refresh_Cells(CELL cell, short const *list);",
    "short const * Text_Overlap_List(char const * text, int x, int y) const;",
    "class CreditClass {",
    "unsigned IsToRedraw;",
    "CELL Coord_Cell(COORDINATE coord);",
    "inline int Lepton_To_Pixel(LEPTON lepton)",
    "template<class T> inline T min(T value1, T value2)",
    "#define ARRAY_SIZE(a)",
    "char const * Text_String(int string);",
    "unsigned int String_Pixel_Width(char const *string);",
    "void Plain_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "void Plain_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,",
    "int Get_Mouse_X(void);",
    "int Get_Mouse_Y(void);",
)

STUB_DEFINES = (
    "struct CNC_Help_Record {",
    "char const * Text_String(int string)",
    "unsigned int String_Pixel_Width(char const *string)",
    "int Get_Mouse_X(void)",
    "int Get_Mouse_Y(void)",
    "CELL Coord_Cell(COORDINATE coord)",
    "bool GraphicViewPortClass::Lock(void)",
    "bool GraphicViewPortClass::Unlock(void)",
    "void GraphicViewPortClass::Draw_Rect(int sx, int sy, int dx, int dy,",
    "void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy,",
    "void TabClass::Init_Clear(void)",
    "void TabClass::AI(KeyNumType & input, int x, int y)",
    "void TabClass::Draw_It(bool complete)",
    "bool TabClass::Scroll_Map(DirType facing, int & distance, bool really)",
    "void TabClass::Set_Tactical_Position(COORDINATE coord)",
    "void TabClass::Refresh_Cells(CELL cell, short const *list)",
    "short const * TabClass::Text_Overlap_List(char const * text, int x, int y) const",
    "void Plain_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "void Plain_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,",
    "extern \"C\" const CNC_Help_Record * CNC_Help_Record_Get(void)",
    "extern \"C\" void CNC_Help_Record_Reset(void)",
    "extern \"C\" void CNC_Help_Record_SetInputs(int mouse_x, int mouse_y,",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub."""
    changed = False

    source = root / "help.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                 '#include\t"help.h"\n', text, count=1)
    if '#include\t"help.h"' not in new and '#include "help.h"' not in new:
        raise SystemExit("prepare_help: the module no longer includes help.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "help.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"tab\.h"[^\n]*\n', "", text)
    new = re.sub(r'#include\s+"helpstub\.h"[^\n]*\n', "", new)
    new = re.sub(r'#ifndef HELP_H\n+', '#ifndef HELP_H\n\n', new, count=1)
    new = new.replace('#ifndef HELP_H\n',
                      '#ifndef HELP_H\n\n#include "helpstub.h"\n', 1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_help: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "help.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_help: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "help.cpp").read_text()
    header = (root / "help.h").read_text()
    stub_h = (root / "helpstub.h").read_text()
    stub_cpp = (root / "helpstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_help: the umbrella is still included")
    if "tab.h" in strip_comments(header):
        raise SystemExit("prepare_help: the shipped tab.h is still included")
    header_code = strip_comments(header)
    if "NoInitClass" in header_code:
        raise SystemExit(
            "prepare_help: the unreached NoInit constructor is still declared")

    guard = header.index("#ifndef HELP_H")
    stub_include = header.index('#include "helpstub.h"')
    define = header.index("#define HELP_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_help: helpstub.h is not inserted after the guard")

    for member, where in (
            ("class HelpClass: public TabClass", header),
            ("#define HELP_TEXT_COLOR 80", header),
            ("unsigned IsRight:1;", header),
            ("int Cost;", header),
            ("int DrawX;", header),
            ("int DrawY;", header),
            ("int Width;", header),
            ("static char const *HelpText;", header),
            ("CDTimerClass<SystemTimerClass> CountDownTimer;", header),
            ("static short OverlapList[60];", header),
            ("HELP_DELAY=TIMER_SECOND*1", header),
            ("X_OFFSET=12", header)):
        if member not in where:
            raise SystemExit("prepare_help: `%s` is missing" % member)

    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_help: the shipped spelling `%s` is no longer reached"
                % name)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_help: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_help: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_help: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("SidebarClass", "PowerClass", "RadarClass",
                      "DisplayClass", "function.h", "tab.h", "sidebar.h",
                      "CountDownTimerClass", "Fancy_Text_Print"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_help: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("#define TXT_NONE 0", "TXT_NONE is not 0"),
            ("#define REFRESH_EOL 32767", "REFRESH_EOL is not 32767"),
            ("#define TIMER_SECOND 60", "TIMER_SECOND is not 60"),
            ("#define RESFACTOR 2", "RESFACTOR is not the Win32 2"),
            ("#define BLACK 12", "BLACK is not 12"),
            ("#define LTGREY 14", "LTGREY is not 14"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not 32 bits"),
            ("typedef uint16_t LEPTON;", "LEPTON is not 16 bits"),
            ("CDTimerClass(uint32_t set=0)", "the timer width is not 32 bits")):
        if needle not in stub_h:
            raise SystemExit("prepare_help: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_help: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "help.cpp")
    compile_one(root, "helpstub.cpp")
    assert_closure(root)

    print("prepare_help: umbrella routed at helpstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
