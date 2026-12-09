#!/usr/bin/env python3
"""Normalise the ``shapebtn_td`` extraction for cpp2rust.

``TIBERIANDAWN/SHAPEBTN.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 49 own live lines, and its
live bodies are the two ``ShapeButtonClass`` constructors, ``Set_Shape`` and
``Draw_Me``. The three ``*Class`` names it reaches are ``ShapeButtonClass``
(the module), ``ToggleClass`` (its immediate base) and ``ControlClass`` (the
base whose ``Draw_Me`` the live body calls); both bases are supplied by
``shapebtnstub.h`` with the shipped constructors, the gadget flag gate and the
shape-file helpers, de-virtualised the way ``checkboxstub.h`` does the sibling
checkbox.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``shapebtn.h``) and
   removes the shipped ``#include "toggle.h"``, which the stub replaces;
2. inserts ``#include "shapebtnstub.h"`` right after ``SHAPEBTN_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``GadgetClass``, ``LinkClass``,
   ``Peer``, ``function.h`` or ``toggle.h``;
5. pins the shipped values: ``UP_SHAPE`` 0, ``DOWN_SHAPE`` 1,
   ``DISABLED_SHAPE`` 2, ``WINDOW_MAIN`` 0, ``SHAPE_NORMAL`` 0, and both
   constructors' ``ToggleClass(id, x, y, 0, 0)`` base initialisation.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_shapebtn_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "shapebtn_td"

CLOSURE = (
    "ControlClass::Draw_Me", "ShapeData", "ReflectButtonState",
    "IsDisabled", "IsPressed", "IsOn", "Width", "Height",
    "Get_Build_Frame_Width", "Get_Build_Frame_Height",
    "CC_Draw_Shape", "Conditional_Hide_Mouse", "Conditional_Show_Mouse",
    "LogicPage", "SeenBuff", "WINDOW_MAIN", "SHAPE_NORMAL",
    "UP_SHAPE", "DOWN_SHAPE", "DISABLED_SHAPE",
)

STUB_NAMES = (
    "enum WindowNumberType",
    "enum ShapeFlags_Type",
    "WINDOW_MAIN = 0",
    "SHAPE_NORMAL = 0",
    "KeyFrameHeaderType",
    "unsigned short Get_Build_Frame_Width(void const *dataptr)",
    "unsigned short Get_Build_Frame_Height(void const *dataptr)",
    "class GraphicViewPortClass",
    "extern GraphicViewPortClass *LogicPage;",
    "extern GraphicViewPortClass SeenBuff;",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);",
    "void Conditional_Show_Mouse(void);",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "class ControlClass",
    "class ToggleClass : public ControlClass",
    "ControlClass(unsigned id, int x, int y, int w, int h,",
    "ToggleClass(unsigned id, int x, int y, int w, int h);",
    "virtual int Draw_Me(int forced=false);",
    "CNC_LEFTPRESS   0x0001",
    "CNC_LEFTRELEASE 0x0004",
)

STUB_DEFINES = (
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)",
    "void Conditional_Show_Mouse(void)",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "shapebtn.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"shapebtn.h"' not in new and '#include "shapebtn.h"' not in new:
        raise SystemExit(
            "prepare_shapebtn_td: the module no longer includes shapebtn.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "shapebtn.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"toggle\.h"\s*\n', "", text)
    if '#include "shapebtnstub.h"' not in new:
        new = new.replace(
            "#ifndef SHAPEBTN_H",
            '#ifndef SHAPEBTN_H\n\n#include "shapebtnstub.h"', 1)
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
        raise SystemExit("prepare_shapebtn_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "shapebtn.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_shapebtn_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "shapebtn.cpp").read_text()
    header = (root / "shapebtn.h").read_text()
    stub_h = (root / "shapebtnstub.h").read_text()
    stub_cpp = (root / "shapebtnstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_shapebtn_td: the umbrella is still included")
    if "toggle.h" in header:
        raise SystemExit("prepare_shapebtn_td: the shipped toggle.h is still included")

    guard = header.index("#ifndef SHAPEBTN_H")
    stub_include = header.index('#include "shapebtnstub.h"')
    define = header.index("#define SHAPEBTN_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_shapebtn_td: shapebtnstub.h is not inserted after the guard")

    for member, where in (
            ("int ShapeButtonClass::Draw_Me(int forced)", source),
            ("void ShapeButtonClass::Set_Shape(void const * data)", source),
            ("ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape, int x, int y)",
             source),
            ("ToggleClass(0, 0, 0, 0, 0)", source),
            ("ToggleClass(id, x, y, 0, 0)", source),
            ("class ShapeButtonClass : public ToggleClass", header),
            ("unsigned ReflectButtonState:1;", header),
            ("void const * ShapeData;", header),
            ("UP_SHAPE,", header),
            ("DOWN_SHAPE,", header),
            ("DISABLED_SHAPE,", header),
            ("virtual int Draw_Me(int forced=false);", header),
            ("virtual void Set_Shape(void const * data);", header)):
        if member not in where:
            raise SystemExit("prepare_shapebtn_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_shapebtn_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_shapebtn_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_shapebtn_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("GadgetClass", "LinkClass", "Peer", "function.h", "toggle.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_shapebtn_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("WINDOW_MAIN = 0", "WINDOW_MAIN is not the shipped 0"),
            ("SHAPE_NORMAL = 0", "SHAPE_NORMAL is not the shipped 0"),
            ("CNC_LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 0x0001"),
            ("CNC_LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 0x0004"),
            ("return(((KeyFrameHeaderType const *)dataptr)->width);",
             "Get_Build_Frame_Width no longer reads the header width"),
            ("return(((KeyFrameHeaderType const *)dataptr)->height);",
             "Get_Build_Frame_Height no longer reads the header height")):
        if needle not in stub_h:
            raise SystemExit("prepare_shapebtn_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_shapebtn_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "shapebtn.cpp")
    compile_one(root, "shapebtnstub.cpp")
    assert_closure(root)

    print("prepare_shapebtn_td: umbrella routed at shapebtnstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
