#!/usr/bin/env python3
"""Normalise the ``tab`` (Red Alert) extraction for cpp2rust.

``REDALERT/TAB.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 90 own live lines, and the ``*Class``
names it reaches are ``TabClass`` (the module), ``SidebarClass`` (its base) and
``RawFileClass`` (the unused ``tabs.shp`` local). ``SidebarClass`` is supplied
by ``tabstub.h`` flattened to the five members the unit reaches -- ``Draw_It``,
``AI``, ``One_Time``, ``Activate`` and ``Flag_To_Redraw`` -- the way
``checkboxstub.h`` flattens ``ToggleClass``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``tab.h``);
2. removes the shipped ``sidebar.h``/``credits.h`` includes from ``tab.h`` and
   inserts ``#include "tabstub.h"`` right after the guard;
3. flattens the two ``CDTimerClass<FrameTimerClass>`` members to the stored
   ``unsigned long`` tick count: this unit only initialises them, assigns 7
   and compares against 1, so the template and its tick source stay outside
   the closure;
4. drops the shipped ``TabClass(NoInitClass const &)`` inline constructor:
   it exists for the save-game loader and no reached path builds the class
   that way; keeping it would drag the timer template back in;
5. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses (including the shipped ``WIN32`` define, so
   the new-sidebar branches are the ones measured), for both the module and
   the stub TU;
6. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure -- no ``PowerClass``, ``RadarClass``,
   ``GadgetClass``, ``CDTimerClass``, ``FrameTimerClass``, ``function.h``,
   ``sidebar.h`` or ``credits.h``;
7. pins the shipped values read off the vendor source: ``KN_LMOUSE`` =
   ``VK_LBUTTON | WWKEY_VK_BIT`` = 0x1001, ``RESFACTOR`` 2,
   ``TICKS_PER_MINUTE`` 900, ``TXT_TAB_BUTTON_CONTROLS`` 142,
   ``TXT_TAB_SIDEBAR`` 141, ``TBLACK`` 0, the 0x0008/0x0100/0x4000 print
   flags, ``WINDOW_MAIN``/``SHAPE_NORMAL`` 0 and the shipped 80/8 geometry.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_tab.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "tab"

CLOSURE = (
    "TabShape", "Debug_Map", "SeenBuff", "Credits", "Map", "Scen", "Rule",
    "MetalScheme", "CC_Draw_Shape", "Fancy_Text_Print", "Override_Mouse_Shape",
    "Queue_Options", "MFCD", "RawFileClass", "MissionTimerClass",
)

SOURCE_CLOSURE = (
    "SidebarClass::Draw_It(complete)",
    "if (Debug_Map) {",
    "(320-EVA_WIDTH) * RESFACTOR",
    "Map.MoneyFlashTimer > 1 ? 8 : 6",
    "Scen.MissionTimer.Is_Active()",
    "TICKS_PER_MINUTE * Rule.TimerWarning",
    "Map.FlasherTimer > 0",
    "CC_Draw_Shape(TabShape, 1, xpos, 0, WINDOW_MAIN, SHAPE_NORMAL)",
    "MetalScheme.Color = 128+6;",
    "Fancy_Text_Print(TXT_TAB_BUTTON_CONTROLS, (EVA_WIDTH/2) * RESFACTOR, 0, &MetalScheme, TBLACK, TPF_METAL12 | TPF_CENTER | TPF_USE_GRAD_PAL)",
    "MetalScheme.Color = 128;",
    "y < (TAB_HEIGHT * RESFACTOR)",
    "x < EVA_WIDTH * RESFACTOR",
    "input = KN_NONE",
    "Override_Mouse_Shape(MOUSE_NORMAL, false)",
    "if (MoneyFlashTimer == 1)",
    "Credits.AI()",
    "SidebarClass::AI(input, x, y)",
    "Map.SidebarClass::Activate(-1)",
    "Queue_Options()",
    'RawFileClass file("tabs.shp")',
    'MFCD::Retrieve("TABS.SHP")',
    "IsToRedraw = false;",
    "MoneyFlashTimer = 7;",
)

STUB_NAMES = (
    "class GraphicViewPortClass", "class RawFileClass", "class CreditClass",
    "class SidebarClass", "class MouseClass", "class MissionTimerClass",
    "class ScenarioClass", "class RulesClass", "class MFCD",
    "typedef struct RemapControlType",
    "int Get_Width(void);",
    "extern GraphicViewPortClass SeenBuff;",
    "extern bool Debug_Map;",
    "extern MouseClass Map;",
    "extern ScenarioClass Scen;",
    "extern RulesClass Rule;",
    "extern RemapControlType MetalScheme;",
    "RawFileClass(char const * filename);",
    "bool Override_Mouse_Shape(MouseType mouse, bool wsmall);",
    "bool Queue_Options(void);",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,",
    "static void const * Retrieve(char const * filename);",
    "void AI(KeyNumType & input, int x, int y);",
    "SidebarClass(void);",
    "void One_Time(void);",
    "void Draw_It(bool complete);",
    "bool Activate(int control);",
    "void Flag_To_Redraw(bool complete=false);",
    "bool Is_Active(void) const;",
    "operator cnc_ulong(void) const;",  # cnc_long pin: unsigned long -> cnc_ulong
    "KN_NONE = 0",
    "KN_LMOUSE = 0x1001",
    "MOUSE_NORMAL = 0",
    "WINDOW_MAIN = 0",
    "SHAPE_NORMAL = 0x0000",
    "#define TBLACK 0",
    "#define TXT_TAB_SIDEBAR 141",
    "#define TXT_TAB_BUTTON_CONTROLS 142",
    "#define RESFACTOR 2",
    "#define TICKS_PER_SECOND 15",
    "#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
    "TPF_METAL12\t\t\t= 0x0008",
    "TPF_CENTER\t\t\t= 0x0100",
    "TPF_USE_GRAD_PAL\t= 0x4000",
)

STUB_DEFINES = (
    "RawFileClass::RawFileClass(char const * filename)",
    "SidebarClass::SidebarClass(void)",
    "SidebarClass::One_Time(void)",
    "SidebarClass::AI(KeyNumType & input, int x, int y)",
    "SidebarClass::Draw_It(bool complete)",
    "bool SidebarClass::Activate(int control)",
    "void SidebarClass::Flag_To_Redraw(bool complete)",
    "void CreditClass::AI(void)",
    "bool MissionTimerClass::Is_Active(void) const",
    "MissionTimerClass::operator cnc_ulong(void) const",
    "bool Override_Mouse_Shape(MouseType mouse, bool wsmall)",
    "bool Queue_Options(void)",
    "void const * MFCD::Retrieve(char const * filename)",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,",
    "int GraphicViewPortClass::Get_Width(void)",
    "GraphicViewPortClass SeenBuff;",
    "bool Debug_Map = false;",
    "MouseClass Map;",
    "ScenarioClass Scen;",
    "RulesClass Rule;",
)

TIMER_COMMENT = """\
		/*
		**	`CDTimerClass<FrameTimerClass>` is flattened to the stored tick
		**	count: this unit never starts or advances either timer, it only
		**	initialises them, assigns 7 and compares against 1. The template
		**	and its `FrameTimerClass` tick source are outside the closure.
		*/
"""

NOINIT_COMMENT = """\
		/*
		**	The shipped `TabClass(NoInitClass const &)` is dropped from the
		**	extraction: it exists so the save-game loader can build the class
		**	without initialising its data, and this unit never constructs a
		**	`TabClass` that way. Keeping it would force `CDTimerClass`'s
		**	template and `FrameTimerClass` tick source into the closure for a
		**	constructor nothing here reaches.
		*/
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, flatten the two unreached forms."""
    changed = False

    source = root / "tab.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                 '#include\t"tab.h"\n', text, count=1)
    if '#include\t"tab.h"' not in new and '#include "tab.h"' not in new:
        raise SystemExit("prepare_tab: the module no longer includes tab.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "tab.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"sidebar\.h"[^\n]*\n', "", text)
    new = re.sub(r'#include\s+"credits\.h"[^\n]*\n', "", new)
    if '#include\t"tabstub.h"' not in new and '#include "tabstub.h"' not in new:
        new = re.sub(
            r"#ifndef TAB_H\n#define TAB_H\n",
            '#ifndef TAB_H\n\n#include\t"tabstub.h"\n\n#define TAB_H\n',
            new, count=1)
    if "CDTimerClass<FrameTimerClass> FlasherTimer;" in new:
        new = new.replace(
            "\t\tCDTimerClass<FrameTimerClass> FlasherTimer;",
            TIMER_COMMENT + "\t\tcnc_ulong FlasherTimer;", 1)
    if "CDTimerClass<FrameTimerClass> MoneyFlashTimer;" in new:
        new = new.replace(
            "\t\tCDTimerClass<FrameTimerClass> MoneyFlashTimer;",
            "\t\tcnc_ulong MoneyFlashTimer;", 1)
    new = re.sub(
        r"\t\tTabClass\(NoInitClass const & x\)[^\n]*\n",
        NOINIT_COMMENT, new, count=1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_tab: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DWIN32", "-P", "-I", str(root), str(root / "tab.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_tab: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "tab.cpp").read_text()
    header = (root / "tab.h").read_text()
    stub_h = (root / "tabstub.h").read_text()
    stub_cpp = (root / "tabstub.cpp").read_text()

    if re.search(r'#include\s+"function\.h"', source):
        raise SystemExit("prepare_tab: the umbrella is still included")
    if re.search(r'#include\s+"(?:sidebar|credits)\.h"', header):
        raise SystemExit(
            "prepare_tab: the shipped sidebar/credits headers are still included")

    guard = header.index("#ifndef TAB_H")
    stub_include = header.index('#include\t"tabstub.h"') \
        if '#include\t"tabstub.h"' in header else header.index('#include "tabstub.h"')
    define = header.index("#define TAB_H")
    if not (guard < stub_include < define):
        raise SystemExit("prepare_tab: tabstub.h is not inserted after the guard")

    for member, where in (
            ("class TabClass: public SidebarClass", header),
            ("unsigned IsToRedraw:1;", header),
            ("cnc_ulong FlasherTimer;", header),
            ("cnc_ulong MoneyFlashTimer;", header),
            ("CreditClass Credits;", header)):
        if member not in where:
            raise SystemExit("prepare_tab: `%s` is missing" % member)

    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_tab: the shipped spelling `%s` is no longer reached"
                % name)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_tab: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_tab: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_tab: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("PowerClass", "RadarClass", "GadgetClass",
                      "CDTimerClass", "FrameTimerClass", "NoInitClass",
                      "function.h", "sidebar.h", "credits.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_tab: the stub carries the foreign `%s`" % forbidden)
    header_code = strip_comments(header)
    for forbidden in ("CDTimerClass", "FrameTimerClass", "NoInitClass"):
        if forbidden in header_code:
            raise SystemExit(
                "prepare_tab: the header still carries `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_tab: %s is not a directory" % root, file=sys.stderr)
        return 1
    # cnc_long pin: rewrite bare long to 32-bit typedefs before asserts
    # (regen re-pins idempotently after prepare).
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    changed = route(root)
    compile_one(root, "tab.cpp")
    compile_one(root, "tabstub.cpp")
    assert_closure(root)

    print("prepare_tab: umbrella routed at tabstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
