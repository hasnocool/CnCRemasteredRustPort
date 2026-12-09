#!/usr/bin/env python3
"""Normalise the ``slider_td`` extraction for cpp2rust.

``TIBERIANDAWN/SLIDER.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 150 own live lines, and the
``*Class`` names it reaches are ``SliderClass`` (the module), ``GaugeClass``
(its base), ``ControlClass`` and ``ShapeButtonClass`` (base and peer gadgets),
and ``MixFileClass`` (the shape lookup). The bases are supplied by
``sliderstub.h`` with the shipped constructors and method bodies, and
``sliderstub.cpp`` supplies the gadget statics, the two shape-button peers, the
shape lookup and the display recorders; it is translated with the module.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``slider.h``) and removes
   the shipped ``#include "gauge.h"``/``#include "shapebtn.h"``, which the stub
   replaces;
2. inserts ``#include "sliderstub.h"`` right after ``SLIDER_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``gauge.h`` or
   ``shapebtn.h``;
5. pins the shipped values: ``BOXSTYLE_GREEN_DOWN`` 6,
   ``BOXSTYLE_GREEN_RAISED`` 7, ``CC_BRIGHT_GREEN`` 167,
   ``LEFTPRESS``/``LEFTHELD``/``LEFTRELEASE`` 1/2/4, ``KN_NONE`` 0,
   ``KN_BUTTON`` 0x8000.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_slider_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "slider_td"

CLOSURE = (
    "SliderClass", "GaugeClass", "ControlClass", "ShapeButtonClass",
    "MixFileClass", "GadgetClass",
    "Fixed_To_Cardinal", "Cardinal_To_Fixed", "Bound",
    "IsHorizontal", "MaxValue", "CurValue", "ThumbSize", "ThumbStart",
    "BelongToList", "IsColorized", "HasThumb",
    "BOXSTYLE_GREEN_DOWN", "BOXSTYLE_GREEN_RAISED",
    "Get_Mouse_X", "Get_Mouse_Y",
    "Conditional_Hide_Mouse", "Conditional_Show_Mouse", "Draw_Box",
    "Fill_Rect", "LogicPage", "SeenBuff",
    "Retrieve", "Make_Peer", "Add", "Flag_To_Redraw",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass", "class GaugeClass",
    "class ShapeButtonClass", "class MixFileClass",
    "BOXSTYLE_GREEN_DOWN = 6", "BOXSTYLE_GREEN_RAISED = 7",
    "#define CC_BRIGHT_GREEN 167",
    "#define LEFTPRESS   0x0001", "#define LEFTHELD    0x0002",
    "#define LEFTRELEASE 0x0004",
    "#define KN_NONE   0", "#define KN_BUTTON 0x8000",
    "static void const * Retrieve(char const * name);",
    "extern GraphicViewPortClass *LogicPage;",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);",
    "void Conditional_Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
)

STUB_DEFINES = (
    "void CNC_Slider_Gadget_Built(",
    "void CNC_Slider_Make_Peer(",
    "void GadgetClass::Add(",
    "void const * MixFileClass::Retrieve(",
    "void Conditional_Hide_Mouse(",
    "void Conditional_Show_Mouse(",
    "void Draw_Box(",
    "void GraphicViewPortClass::Fill_Rect(",
    "GadgetClass *GadgetClass::StuckOn = 0;",
    "struct CNC_Slider_Record",
)

SOURCE_MEMBERS = (
    "SliderClass::SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list)",
    "SliderClass::~SliderClass(void)",
    "int SliderClass::Set_Maximum(int value)",
    "void SliderClass::Set_Thumb_Size(int value)",
    "int SliderClass::Set_Value(int value)",
    "void SliderClass::Recalc_Thumb(void)",
    "int SliderClass::Action(unsigned flags, KeyNumType &key)",
    "int SliderClass::Bump(int up)",
    "int SliderClass::Step(int up)",
    "void SliderClass::Draw_Thumb(void)",
    "int SliderClass::Draw_Me(int forced)",
    "void SliderClass::Peer_To_Peer(unsigned flags, KeyNumType & , ControlClass & whom)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "slider.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "slider.h"' not in new:
        raise SystemExit(
            "prepare_slider_td: the module no longer includes slider.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "slider.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"gauge\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"shapebtn\.h"\s*\n', "", new)
    if '#include "sliderstub.h"' not in new:
        new = new.replace(
            "#ifndef SLIDER_H",
            '#ifndef SLIDER_H\n\n#include "sliderstub.h"', 1)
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
        raise SystemExit("prepare_slider_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "slider.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_slider_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "slider.cpp").read_text()
    header = (root / "slider.h").read_text()
    stub_h = (root / "sliderstub.h").read_text()
    stub_cpp = (root / "sliderstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_slider_td: the umbrella is still included")
    if "gauge.h" in header or "shapebtn.h" in header:
        raise SystemExit(
            "prepare_slider_td: the shipped gauge/shapebtn headers are still included")

    guard = header.index("#ifndef SLIDER_H")
    stub_include = header.index('#include "sliderstub.h"')
    define = header.index("#define SLIDER_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_slider_td: sliderstub.h is not inserted after the guard")

    for member in SOURCE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_slider_td: `%s` is missing" % member)

    for member, where in (
            ("class SliderClass : public GaugeClass", header),
            ("SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list=false);", header),
            ("virtual int  Draw_Me(int forced);", header),
            ("virtual void Peer_To_Peer(unsigned flags, KeyNumType & key, ControlClass & whom);", header),
            ("ShapeButtonClass * PlusGadget;", header),
            ("ShapeButtonClass * MinusGadget;", header)):
        if member not in where:
            raise SystemExit("prepare_slider_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_slider_td: the closure name `%s` is no longer reached"
                % name)
    for spelling in ("BTN-PLUS.SHP", "BTN-MINS.SHP"):
        if spelling not in source:
            raise SystemExit(
                "prepare_slider_td: the shape name `%s` is no longer reached"
                % spelling)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_slider_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_slider_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gauge.h", "shapebtn.h", "class SliderClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_slider_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("BOXSTYLE_GREEN_DOWN = 6", "BOXSTYLE_GREEN_DOWN is not the shipped 6"),
            ("BOXSTYLE_GREEN_RAISED = 7", "BOXSTYLE_GREEN_RAISED is not the shipped 7"),
            ("#define CC_BRIGHT_GREEN 167", "CC_BRIGHT_GREEN is not the shipped 167"),
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 1"),
            ("#define LEFTHELD    0x0002", "LEFTHELD is not the shipped 2"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("#define KN_NONE   0", "KN_NONE is not the shipped 0"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_slider_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_slider_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "slider.cpp")
    compile_one(root, "sliderstub.cpp")
    assert_closure(root)

    print("prepare_slider_td: umbrella routed at sliderstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
