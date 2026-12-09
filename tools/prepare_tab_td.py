#!/usr/bin/env python3
"""Normalise the ``tab_td`` extraction for cpp2rust.

``TIBERIANDAWN/TAB.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 70 own live lines, and the two
``*Class`` names it reaches are ``TabClass`` (the module) and ``SidebarClass``
(its base). ``SidebarClass`` is supplied by ``tabstub.h`` flattened to the five
members the unit reaches -- ``Draw_It``, ``AI``, ``One_Time``, ``Activate`` and
``Flag_To_Redraw`` -- the way ``checkboxstub.h`` flattens ``ToggleClass``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``tab.h``);
2. removes the shipped ``sidebar.h``/``credits.h`` includes from ``tab.h`` and
   inserts ``#include "tabstub.h"`` right after the guard;
3. drops ``Code_Pointers``/``Decode_Pointers`` from the extracted ``TAB.H``:
   ``IOMAP.CPP`` defines them, they are outside this unit's closure and are
   never reached here, so keeping the declarations would only leave the
   extracted class with an undefined virtual;
4. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
5. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``PowerClass``, ``RadarClass``,
   ``GadgetClass``, ``function.h``, ``sidebar.h`` or ``credits.h``;
6. pins the shipped values: ``Eva_Width = 80 * (width == 320 ? 1 : 2)``,
   ``Tab_Height = 0``, ``TXT_TAB_BUTTON_CONTROLS`` 179, ``TBLACK`` 0,
   ``KN_NONE`` 0, ``KN_LMOUSE`` 0x01, ``WINDOW_MAIN`` 0, ``SHAPE_NORMAL`` 0,
   the three print flags 0x0008/0x0100/0x4000 and the ``TABS.SHP`` retrieval.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_tab_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "tab_td"

CLOSURE = (
    "TabClass::TabClass", "TabClass::AI", "TabClass::Draw_It",
    "TabClass::Draw_Credits_Tab", "TabClass::Hilite_Tab", "TabClass::Set_Active",
    "TabClass::One_Time",
    "SidebarClass::Draw_It", "SidebarClass::AI", "SidebarClass::One_Time",
    "SidebarClass::Activate",
    "Debug_Map", "SeenBuff", "Special", "Credits", "TabShape",
    "Hires_Retrieve", "CC_Draw_Shape", "Fancy_Text_Print", "Queue_Options",
    "Override_Mouse_Shape", "Map",
)

SOURCE_CLOSURE = (
    "IsToRedraw = false;",
    "80 * factor",
    "Tab_Height\t= 0;",
    "TXT_TAB_BUTTON_CONTROLS",
    "TPF_GREEN12|TPF_CENTER | TPF_USE_GRAD_PAL",
    "Hires_Retrieve(\"TABS.SHP\")",
    "Map.SidebarClass::Activate(-1)",
    "Queue_Options()",
    "if (y >= 0 && y < Tab_Height && x < (SeenBuff.Get_Width() - 1) && x > 0)",
)

STUB_NAMES = (
    "class GraphicViewPortClass", "class SpecialClass",
    "class CreditClass", "class SidebarClass",
    "int Get_Width(void);",
    "extern GraphicViewPortClass SeenBuff;",
    "extern bool Debug_Map;",
    "extern SpecialClass Special;",
    "extern SidebarClass Map;",
    "bool Override_Mouse_Shape(MouseType mouse, bool wwsmall);",
    "bool Queue_Options(void);",
    "void const * Hires_Retrieve(char * name);",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "void AI(void);",
    "SidebarClass(void);",
    "void One_Time(void);",
    "void Draw_It(bool complete);",
    "bool Activate(int control);",
    "void Flag_To_Redraw(bool complete=false);",
    "KN_NONE = 0",
    "KN_LMOUSE = 0x01",
    "MOUSE_NORMAL = 0",
    "WINDOW_MAIN = 0",
    "SHAPE_NORMAL = 0x0000",
    "#define TBLACK 0",
    "#define TXT_TAB_BUTTON_CONTROLS 179",
    "TPF_GREEN12\t\t\t= 0x0008",
    "TPF_CENTER\t\t\t= 0x0100",
    "TPF_USE_GRAD_PAL\t= 0x4000",
)

STUB_DEFINES = (
    "SidebarClass::SidebarClass(void)",
    "SidebarClass::One_Time(void)",
    "SidebarClass::AI(KeyNumType & input, int x, int y)",
    "SidebarClass::Draw_It(bool complete)",
    "bool SidebarClass::Activate(int control)",
    "void SidebarClass::Flag_To_Redraw(bool complete)",
    "void CreditClass::AI(void)",
    "bool Override_Mouse_Shape(MouseType mouse, bool wwsmall)",
    "bool Queue_Options(void)",
    "void const * Hires_Retrieve(char * name)",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,",
    "int GraphicViewPortClass::Get_Width(void)",
    "GraphicViewPortClass SeenBuff;",
    "bool Debug_Map = false;",
    "SidebarClass Map;",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, drop the file-I/O hooks."""
    changed = False

    source = root / "tab.cpp"
    text = source.read_text()
    if '#include\t"function.h"' in text or '#include "function.h"' in text:
        new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                     '#include\t"tab.h"\n', text, count=1)
    else:
        new = text
    if '#include\t"tab.h"' not in new and '#include "tab.h"' not in new:
        raise SystemExit(
            "prepare_tab_td: the module no longer includes tab.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "tab.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"sidebar\.h"[^\n]*\n', "", text)
    new = re.sub(r'#include\s+"credits\.h"[^\n]*\n', "", new)
    if '#include\t"tabstub.h"' not in new and '#include "tabstub.h"' not in new:
        new = new.replace("#ifndef TAB_H",
                          '#ifndef TAB_H\n\n#include "tabstub.h"', 1)
    new = re.sub(
        r"\t\t\*/\n\t\tvirtual void Code_Pointers\(void\);\n"
        r"\t\tvirtual void Decode_Pointers\(void\);\n",
        "\t\t*/\n", new, count=1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_tab_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "tab.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_tab_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "tab.cpp").read_text()
    header = (root / "tab.h").read_text()
    stub_h = (root / "tabstub.h").read_text()
    stub_cpp = (root / "tabstub.cpp").read_text()

    if "function.h" in source:
        raise SystemExit("prepare_tab_td: the umbrella is still included")
    if "sidebar.h" in header or "credits.h" in header:
        raise SystemExit(
            "prepare_tab_td: the shipped sidebar/credits headers are still included")
    header_code = strip_comments(header)
    if "Code_Pointers" in header_code or "Decode_Pointers" in header_code:
        raise SystemExit(
            "prepare_tab_td: the unreached IOMAP.CPP hooks are still declared")

    guard = header.index("#ifndef TAB_H")
    stub_include = header.index('#include "tabstub.h"') if '#include "tabstub.h"' in header \
        else header.index('#include\t"tabstub.h"')
    define = header.index("#define TAB_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_tab_td: tabstub.h is not inserted after the guard")

    for member, where in (
            ("class TabClass: public SidebarClass", header),
            ("unsigned IsToRedraw:1;", header),
            ("int Eva_Width;", header),
            ("int Tab_Height;", header),
            ("CreditClass Credits;", header)):
        if member not in where:
            raise SystemExit("prepare_tab_td: `%s` is missing" % member)

    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_tab_td: the shipped spelling `%s` is no longer reached"
                % name)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_tab_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_tab_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_tab_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("PowerClass", "RadarClass", "GadgetClass",
                      "function.h", "sidebar.h", "credits.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_tab_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("Eva_Width\t= 80 * factor;", "Eva_Width is not 80 * factor"),
            ("Tab_Height\t= 0;", "Tab_Height is not the shipped 0"),
            ("TXT_TAB_BUTTON_CONTROLS", "the controls label constant is gone"),
            ("TPF_USE_GRAD_PAL", "the gradient-palette flag is gone")):
        if needle not in source:
            raise SystemExit("prepare_tab_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_tab_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "tab.cpp")
    compile_one(root, "tabstub.cpp")
    assert_closure(root)

    print("prepare_tab_td: umbrella routed at tabstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
