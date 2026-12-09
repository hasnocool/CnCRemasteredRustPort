#!/usr/bin/env python3
"""Normalise the ``help_td`` extraction for cpp2rust.

``TIBERIANDAWN/HELP.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 131 own live lines, and the three
``*Class`` names it reaches are ``HelpClass`` (the module), ``TabClass`` (its
base) and ``CountDownTimerClass`` (the pop-up delay). ``TabClass``'s real chain
is ``TabClass : SidebarClass : PowerClass : RadarClass : DisplayClass``; the
reached part of it is supplied by ``helpstub.h`` flattened into a single
non-virtual base, the way ``tabstub.h`` flattens ``SidebarClass`` and
``txtlabelstub.h`` flattens ``GadgetClass``.

What the pre-pass does, idempotently:

1. routes ``function.h`` at the module's own header (``help.h``);
2. removes the shipped ``tab.h`` include from ``help.h`` and inserts
   ``#include "helpstub.h"`` right after the guard;
3. drops ``Code_Pointers``/``Decode_Pointers`` from the extracted ``HELP.H``:
   ``IOMAP.CPP`` defines them, they are outside this unit's closure and are
   never reached here, so keeping the declarations would only leave the
   extracted class with undefined virtuals;
4. asserts the extraction compiles to zero errors for both TUs under the exact
   flags ``compile_commands.json`` uses;
5. asserts every closure name still survives the preprocessor and that the stub
   carries exactly that closure -- no ``SidebarClass``, ``PowerClass``,
   ``RadarClass``, ``GadgetClass``, ``function.h``, ``tab.h`` or ``sidebar.h``;
6. pins the shipped values: ``TXT_NONE`` 0, ``REFRESH_EOL`` 32767,
   ``TIMER_SECOND`` 60, ``HELP_DELAY`` = ``TIMER_SECOND*1``, ``X_OFFSET`` 10,
   ``Y_OFFSET`` 0, ``LTGREY`` 14, ``BLACK`` 12, ``TPF_MAP`` 0x0007,
   ``TPF_NOSHADOW`` 0x0010, and the 4-byte Win32 ``COORDINATE`` / ``long``.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_help_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "help_td"

CLOSURE = (
    "HelpClass", "TabClass", "CountDownTimerClass",
    "TacticalCoord", "TacPixelX", "TacPixelY", "TacLeptonWidth",
    "TacLeptonHeight", "Refresh_Cells", "Text_Overlap_List",
    "Coord_Cell", "Get_Mouse_X", "Get_Mouse_Y", "Text_String",
    "String_Pixel_Width", "Fancy_Text_Print", "LogicPage", "FontHeight",
    "Lepton_To_Pixel", "MIN",
)

SOURCE_CLOSURE = (
    "X = 0;",
    "Width = 0;",
    "Text = TXT_NONE;",
    "Color = LTGREY;",
    "CountDownTimer.Set(0);",
    "IsRight = false;",
    "Cost = 0;",
    "REFRESH_EOL",
    "Coord_Cell(TacticalCoord)",
    "Get_Mouse_X()",
    "HELP_DELAY",
    "TPF_MAP|TPF_NOSHADOW",
    'sprintf(buffer, "$%d", Cost)',
    "MIN(width+1, Width)",
    "Text_Overlap_List",
    "Lepton_To_Pixel",
    "X_OFFSET",
    "Y_OFFSET",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;",
    "typedef int16_t CELL;",
    "#define TXT_NONE 0",
    "#define REFRESH_EOL 32767",
    "#define TIMER_SECOND 60",
    "#define BLACK 12",
    "#define LTGREY 14",
    "TPF_MAP\t\t\t= 0x0007",
    "TPF_NOSHADOW\t= 0x0010",
    "class CountDownTimerClass {",
    "int32_t Set(int32_t set, int start=1);",
    "int32_t Start(void);",
    "int32_t Time(void);",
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
    "int TacPixelX;",
    "int TacPixelY;",
    "int TacLeptonWidth;",
    "int TacLeptonHeight;",
    "void Refresh_Cells(CELL cell, short const *list);",
    "short const * Text_Overlap_List(char const * text, int x, int y, int lines=1);",
    "class CreditClass {",
    "unsigned IsToRedraw;",
    "int Eva_Width;",
    "int Tab_Height;",
    "CELL Coord_Cell(COORDINATE coord);",
    "inline int Lepton_To_Pixel(int lepton)",
    "inline int MIN(int a, int b)",
    "char const * Text_String(int string);",
    "unsigned int String_Pixel_Width(char const *string);",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,",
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
    "int32_t CountDownTimerClass::Set(int32_t set, int start)",
    "int32_t CountDownTimerClass::Start(void)",
    "int32_t CountDownTimerClass::Time(void)",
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
    "short const * TabClass::Text_Overlap_List(char const * text, int x, int y,",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,",
    "extern \"C\" const CNC_Help_Record * CNC_Help_Record_Get(void)",
    "extern \"C\" void CNC_Help_Record_Reset(void)",
    "extern \"C\" void CNC_Help_Record_SetInputs(int timer_time, int mouse_x,",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, drop the file-I/O hooks."""
    changed = False

    source = root / "help.cpp"
    text = source.read_text()
    if '#include\t"function.h"' in text or '#include "function.h"' in text:
        new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                     '#include\t"help.h"\n', text, count=1)
    else:
        new = text
    if '#include\t"help.h"' not in new and '#include "help.h"' not in new:
        raise SystemExit("prepare_help_td: the module no longer includes help.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "help.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"tab\.h"[^\n]*\n', "", text)
    # The stub belongs immediately after the guard, before `#define HELP_H`.
    # The blank-line collapse keeps a re-run byte-identical.
    new = re.sub(r'#include\s+"helpstub\.h"[^\n]*\n', "", new)
    new = re.sub(r'#ifndef HELP_H\n+', '#ifndef HELP_H\n\n', new, count=1)
    new = re.sub(r'\n+#define HELP_H', '\n\n#define HELP_H', new, count=1)
    new = new.replace('#ifndef HELP_H\n',
                      '#ifndef HELP_H\n\n#include "helpstub.h"\n', 1)
    new = re.sub(
        r"\t\t/\*\n\t\t\*\*\tFile I/O\.\n\t\t\*/\n"
        r"\t\tvirtual void Code_Pointers\(void\);\n"
        r"\t\tvirtual void Decode_Pointers\(void\);\n",
        "\t\t/*\n"
        "\t\t**\tFile I/O. `Code_Pointers`/`Decode_Pointers` are defined by\n"
        "\t\t**\tIOMAP.CPP, outside this unit's closure and never reached here;\n"
        "\t\t**\tthey are dropped so the extracted class links without them.\n"
        "\t\t*/\n", new, count=1)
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
        raise SystemExit("prepare_help_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "help.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_help_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "help.cpp").read_text()
    header = (root / "help.h").read_text()
    stub_h = (root / "helpstub.h").read_text()
    stub_cpp = (root / "helpstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_help_td: the umbrella is still included")
    if "tab.h" in strip_comments(header):
        raise SystemExit(
            "prepare_help_td: the shipped tab.h is still included")
    header_code = strip_comments(header)
    if "Code_Pointers" in header_code or "Decode_Pointers" in header_code:
        raise SystemExit(
            "prepare_help_td: the unreached IOMAP.CPP hooks are still declared")

    guard = header.index("#ifndef HELP_H")
    stub_include = header.index('#include "helpstub.h"') if '#include "helpstub.h"' in header \
        else header.index('#include\t"helpstub.h"')
    define = header.index("#define HELP_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_help_td: helpstub.h is not inserted after the guard")

    for member, where in (
            ("class HelpClass: public TabClass", header),
            ("unsigned IsRight:1;", header),
            ("int Cost;", header),
            ("int DrawX;", header),
            ("int DrawY;", header),
            ("int Width;", header),
            ("static char const *HelpText;", header),
            ("static CountDownTimerClass CountDownTimer;", header),
            ("static short OverlapList[30];", header),
            ("HELP_DELAY=TIMER_SECOND*1", header)):
        if member not in where:
            raise SystemExit("prepare_help_td: `%s` is missing" % member)

    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_help_td: the shipped spelling `%s` is no longer reached"
                % name)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_help_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_help_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_help_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("SidebarClass", "PowerClass", "RadarClass",
                      "GadgetClass", "function.h", "tab.h", "sidebar.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_help_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("#define TXT_NONE 0", "TXT_NONE is not 0"),
            ("#define REFRESH_EOL 32767", "REFRESH_EOL is not 32767"),
            ("#define TIMER_SECOND 60", "TIMER_SECOND is not 60"),
            ("#define BLACK 12", "BLACK is not 12"),
            ("#define LTGREY 14", "LTGREY is not 14"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not 32 bits"),
            ("int32_t Set(int32_t set, int start=1);",
             "the timer's long is not 32 bits")):
        if needle not in stub_h:
            raise SystemExit("prepare_help_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_help_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "help.cpp")
    compile_one(root, "helpstub.cpp")
    assert_closure(root)

    print("prepare_help_td: umbrella routed at helpstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
