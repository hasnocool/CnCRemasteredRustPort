#!/usr/bin/env python3
"""Normalise the ``gauge`` extraction for cpp2rust.

``REDALERT/GAUGE.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 204 own live lines, and the
``*Class`` names it reaches are ``GaugeClass`` and ``TriColorGaugeClass`` (the
module), ``ControlClass`` (its base) and ``GadgetClass`` (the control base).
The bases are supplied by ``gaugestub.h`` with the shipped constructors and
method bodies, and ``gaugestub.cpp`` supplies the gadget statics, the color
scheme, the mouse and the display recorders; it is translated with the module.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``gauge.h``);
2. inserts ``#include "gaugestub.h"`` right after ``GAUGE_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``;
5. pins the shipped Red Alert values: ``BOXSTYLE_DOWN`` 0,
   ``BOXSTYLE_RAISED`` 1, ``GREEN``/``YELLOW``/``PINK`` 3/5/6, the four-pixel
   thumb and the shipped ``fixed`` class, and asserts the two fixed-point
   expressions and the no-thumb ``return(false)`` path are the shipped ones.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_gauge.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "gauge"

CLOSURE = (
    "GaugeClass", "TriColorGaugeClass", "ControlClass", "GadgetClass",
    "fixed", "RemapControlType", "Bound",
    "IsHorizontal", "MaxValue", "CurValue", "Thumb_Pixels", "ClickDiff",
    "RedLimit", "YellowLimit", "HasThumb", "IsColorized",
    "BOXSTYLE_DOWN", "BOXSTYLE_RAISED", "Get_Color_Scheme",
    "Get_Mouse_X", "Get_Mouse_Y",
    "Conditional_Hide_Mouse", "Conditional_Show_Mouse", "Draw_Box",
    "Fill_Rect", "LogicPage", "SeenBuff",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass",
    "BOXSTYLE_DOWN = 0", "BOXSTYLE_RAISED = 1",
    "class fixed",
    "static constexpr unsigned int PRECISION = 1 << 16;",
    "static RemapControlType * Get_Color_Scheme(void) { return (ColorScheme); }",
    "#define LEFTPRESS   0x0001", "#define LEFTHELD    0x0002",
    "#define LEFTRELEASE 0x0004",
    "#define KN_NONE   0", "#define KN_BUTTON 0x8000",
    "extern GraphicViewPortClass *LogicPage;",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);",
    "void Conditional_Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
)

STUB_DEFINES = (
    "void Conditional_Hide_Mouse(",
    "void Conditional_Show_Mouse(",
    "void Draw_Box(",
    "void GraphicViewPortClass::Fill_Rect(",
    "GadgetClass *GadgetClass::StuckOn = 0;",
    "RemapControlType *GadgetClass::ColorScheme = &Scheme;",
    "void CNC_Gauge_Color_Set(int bright)",
    "struct CNC_Gauge_Record",
)

SOURCE_MEMBERS = (
    "GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)",
    "int GaugeClass::Set_Maximum(int value)",
    "int GaugeClass::Set_Value(int value)",
    "int GaugeClass::Pixel_To_Value(int pixel)",
    "int GaugeClass::Value_To_Pixel(int value)",
    "int GaugeClass::Draw_Me(int forced)",
    "int GaugeClass::Action(unsigned flags, KeyNumType &key)",
    "void GaugeClass::Draw_Thumb(void)",
    "TriColorGaugeClass::TriColorGaugeClass(unsigned id, int x, int y, int w, int h)",
    "int TriColorGaugeClass::Set_Red_Limit(int value)",
    "int TriColorGaugeClass::Set_Yellow_Limit(int value)",
    "int TriColorGaugeClass::Draw_Me(int forced)",
)

HEADER_MEMBERS = (
    "class GaugeClass : public ControlClass",
    "class TriColorGaugeClass : public GaugeClass",
    "virtual int Thumb_Pixels(void) { return (4);}",
    "unsigned IsColorized:1;",
    "int RedLimit;",
    "int YellowLimit;",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "gauge.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                 '#include "gauge.h"\n', text, count=1)
    if '#include "gauge.h"' not in new:
        raise SystemExit("prepare_gauge: the module does not include gauge.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "gauge.h"
    text = header.read_text()
    new = text
    if '#include "gaugestub.h"' not in new:
        new = new.replace(
            "#ifndef GAUGE_H",
            '#ifndef GAUGE_H\n\n#include "gaugestub.h"', 1)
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
        raise SystemExit("prepare_gauge: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "gauge.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_gauge: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "gauge.cpp").read_text()
    header = (root / "gauge.h").read_text()
    stub_h = (root / "gaugestub.h").read_text()
    stub_cpp = (root / "gaugestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_gauge: the umbrella is still included")

    guard = header.index("#ifndef GAUGE_H")
    stub_include = header.index('#include "gaugestub.h"')
    define = header.index("#define GAUGE_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_gauge: gaugestub.h is not inserted after the guard")

    for member in SOURCE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_gauge: `%s` is missing" % member)

    for member in HEADER_MEMBERS:
        if member not in header:
            raise SystemExit("prepare_gauge: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_gauge: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_gauge: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_gauge: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "class GaugeClass", "class TriColorGaugeClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_gauge: the stub carries the foreign `%s`" % forbidden)

    # The Red Alert arithmetic is `fixed`, not the Tiberian Dawn
    # Cardinal_To_Fixed helpers, and the color scheme is the gadget static.
    if "return(MaxValue * fixed(pixel, maximum));" not in source:
        raise SystemExit(
            "prepare_gauge: Pixel_To_Value is not the shipped fixed expression")
    if "return(start + maximum * fixed(value, MaxValue));" not in source:
        raise SystemExit(
            "prepare_gauge: Value_To_Pixel is not the shipped fixed expression")
    if "int color = GadgetClass::Get_Color_Scheme()->Bright;" not in source:
        raise SystemExit(
            "prepare_gauge: the colorized fill is not the shipped scheme lookup")
    if "BOXSTYLE_GREEN" in source or "BOXSTYLE_GREEN" in header:
        raise SystemExit(
            "prepare_gauge: a Tiberian Dawn green box style leaked in")

    action = strip_comments(source)
    action = action[action.index("int GaugeClass::Action("):]
    action = action[:action.index("void GaugeClass::Draw_Thumb(void)")]
    if "if (!HasThumb) {\n\t\treturn(false);" not in action:
        raise SystemExit(
            "prepare_gauge: the no-thumb path is not the shipped return(false)")

    for needle, why in (
            ("BOXSTYLE_DOWN = 0", "BOXSTYLE_DOWN is not the shipped 0"),
            ("BOXSTYLE_RAISED = 1", "BOXSTYLE_RAISED is not the shipped 1"),
            ("GREEN = 3", "GREEN is not the shipped 3"),
            ("YELLOW = 5", "YELLOW is not the shipped 5"),
            ("PINK = 6", "PINK is not the shipped 6"),
            ("static constexpr unsigned int PRECISION = 1 << 16;",
             "PRECISION is not the shipped 1 << 16"),
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 1"),
            ("#define LEFTHELD    0x0002", "LEFTHELD is not the shipped 2"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("#define KN_NONE   0", "KN_NONE is not the shipped 0"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_gauge: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_gauge: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "gauge.cpp")
    compile_one(root, "gaugestub.cpp")
    assert_closure(root)

    print("prepare_gauge: umbrella routed at gaugestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
