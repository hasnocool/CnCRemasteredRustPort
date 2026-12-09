#!/usr/bin/env python3
"""Normalise the ``slider`` extraction for cpp2rust.

``REDALERT/SLIDER.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 150 own live lines. The three
``*Class`` names it reaches are ``SliderClass`` (the module), ``GaugeClass``
(its base) and ``ShapeButtonClass`` (the two peer buttons the constructor
allocates). ``GaugeClass`` is supplied by ``sliderstub.h`` de-virtualised: the
shipped gadget/control/gauge state and bodies, with ``Set_Value``,
``Draw_Thumb`` and ``Thumb_Pixels`` dispatching to the slider's overrides.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``slider.h``);
2. replaces the shipped ``gauge.h``/``shapebtn.h`` with ``sliderstub.h``;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``gauge.h``,
   ``shapebtn.h`` or ``toggle.h``;
5. pins the shipped values and body spellings: the gauge maximum 255 and value
   0, ``Set_Thumb_Size(1)``, the 4-pixel thumb floor, ``MaxValue-Thumb``,
   the Bump/Step directions, the two box styles, the mouse/fill closures and
   the two shape names.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_slider.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "slider"

CLOSURE = (
    "SliderClass", "GaugeClass", "ShapeButtonClass", "MFCD",
    "fixed", "min", "max", "Bound", "Draw_Box",
    "Conditional_Hide_Mouse", "Conditional_Show_Mouse",
    "Get_Mouse_X", "Get_Mouse_Y", "LogicPage", "SeenBuff",
    "BoxStyleEnum", "KeyNumType", "StuckOn", "ColorScheme",
    "Make_Peer", "Add", "Flag_To_Redraw",
)

STUB_NAMES = (
    "typedef enum KeyNumType",
    "KN_NONE = 0", "KN_BUTTON = 0x8000",
    "LEFTPRESS   = 0x0001", "LEFTHELD    = 0x0002",
    "LEFTRELEASE = 0x0004",
    "BOXSTYLE_DOWN = 0", "BOXSTYLE_RAISED = 1",
    "class fixed", "class MFCD", "class GaugeClass",
    "class ShapeButtonClass", "class ControlClass",
    "static void const * Retrieve(char const * filename)",
    "int Gadget_Draw_Me(int forced);",
    "int Gadget_Action(unsigned flags, KeyNumType & key);",
    "void Flag_To_Redraw(void);",
    "void Sticky_Process(unsigned flags);",
    "int Control_Action(unsigned flags, KeyNumType & key);",
    "virtual int Draw_Me(int forced=false);",
    "virtual int Set_Maximum(int value);",
    "virtual int Set_Value(int value);",
    "virtual int Thumb_Pixels(void) {return 4;}",
    "virtual void Draw_Thumb(void);",
    "virtual int Action(unsigned flags, KeyNumType & key);",
    "int Pixel_To_Value(int pixel);",
    "int Value_To_Pixel(int value);",
    "static GaugeClass * StuckOn;",
    "static RemapControlType * ColorScheme;",
    "ShapeButtonClass(unsigned id, void const * shape, int x, int y);",
    "void Make_Peer(ControlClass & gadget);",
    "ShapeButtonClass & Add(ControlClass & list);",
    "void Flag_To_Redraw(void);",
)

STUB_DEFINES = (
    "GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)",
    "GaugeClass::Gadget_Draw_Me(int forced)",
    "GaugeClass::Gadget_Action(unsigned flags, KeyNumType &)",
    "GaugeClass::Control_Action(unsigned flags, KeyNumType & key)",
    "GaugeClass::Set_Maximum(int value)",
    "GaugeClass::Set_Value(int value)",
    "GaugeClass::Pixel_To_Value(int pixel)",
    "GaugeClass::Value_To_Pixel(int value)",
    "GaugeClass::Draw_Me(int forced)",
    "GaugeClass::Action(unsigned flags, KeyNumType & key)",
    "GaugeClass::Draw_Thumb(void)",
    "ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape, int x, int y)",
)

SOURCE_PINS = (
    ("SliderClass::SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list)",
     "the shipped constructor is missing"),
    ("GaugeClass(id, x, y, w, h)", "the gauge base initialiser changed"),
    ("PlusGadget  = new ShapeButtonClass(id, MFCD::Retrieve(\"BTN-PLUS.SHP\"), X+Width+2, Y);",
     "the plus button creation changed"),
    ("MinusGadget = new ShapeButtonClass(id, MFCD::Retrieve(\"BTN-MINS.SHP\"), X-6, Y);",
     "the minus button creation changed"),
    ("Set_Thumb_Size(1);", "the constructor does not start the thumb at 1"),
    ("Recalc_Thumb();", "the constructor does not recalculate the thumb"),
    ("IsColorized = 0;", "the slider does not clear the gauge colorization"),
    ("value = min(value, MaxValue-Thumb);",
     "Set_Value does not clamp to MaxValue-Thumb"),
    ("int length = IsHorizontal ? Width : Height;",
     "Recalc_Thumb does not choose its length from the orientation"),
    ("int size   = length * fixed(Thumb, MaxValue);",
     "Recalc_Thumb's thumb size formula changed"),
    ("ThumbSize  = max(size, 4);", "Recalc_Thumb's 4-pixel floor changed"),
    ("int start  = length * fixed(CurValue, MaxValue);",
     "Recalc_Thumb's start formula changed"),
    ("ThumbStart = min(start, length-ThumbSize);",
     "Recalc_Thumb's start clamp changed"),
    ("return(Set_Value(CurValue - Thumb));", "Bump-up direction changed"),
    ("return(Set_Value(CurValue + Thumb));", "Bump-down direction changed"),
    ("return(Set_Value(CurValue - 1));", "Step-up direction changed"),
    ("return(Set_Value(CurValue + 1));", "Step-down direction changed"),
    ("Draw_Box(X+ThumbStart, Y, ThumbSize, Height, BOXSTYLE_RAISED, true);",
     "the horizontal thumb box changed"),
    ("Draw_Box(X, Y+ThumbStart, Width, ThumbSize, BOXSTYLE_RAISED, true);",
     "the vertical thumb box changed"),
    ("Draw_Box (X, Y, Width, Height, BOXSTYLE_DOWN, true);",
     "the slider body box changed"),
    ("Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);",
     "the hide-mouse extent changed"),
    ("Conditional_Show_Mouse();", "the show-mouse call is missing"),
    ("Bump(true);", "the left-side press does not bump up"),
    ("Bump(false);", "the right-side press does not bump down"),
    ("key = KN_NONE;", "the swallowed key is not KN_NONE"),
    ("if (&whom == PlusGadget) {", "Peer_To_Peer lost the plus identity test"),
    ("Step(false);", "the plus peer does not step up"),
    ("if (&whom == MinusGadget) {", "Peer_To_Peer lost the minus identity test"),
    ("Step(true);", "the minus peer does not step down"),
    ("delete PlusGadget;", "the plus button is not deleted"),
    ("delete MinusGadget;", "the minus button is not deleted"),
)

GAUGE_PINS = (
    ("Set_Maximum(255);", "the gauge maximum is not 255"),
    ("Set_Value(0);", "the gauge value is not 0"),
    ("HasThumb = true;", "the gauge does not start with a thumb"),
    ("IsHorizontal = (w > h);", "the gauge orientation rule changed"),
    ("IsColorized = true;", "the gauge does not start colorized"),
    ("ClickDiff = 0;", "ClickDiff does not start at 0"),
    ("value = Bound(value, 0, MaxValue);",
     "Gauge Set_Value does not clamp to 0..MaxValue"),
    ("int middle = Value_To_Pixel(CurValue);",
     "the gauge colorize middle changed"),
    ("Sticky_Process(flags);", "the gauge does not process sticky flags"),
    ("if ((flags & LEFTPRESS) || ((flags & LEFTHELD) && StuckOn == this)) {",
     "the gauge drag condition changed"),
    ("int curpix = Value_To_Pixel(CurValue);",
     "the gauge click-origin calculation changed"),
    ("if ( (clickpix > curpix) && (clickpix - curpix) < Thumb_Pixels()) {",
     "the gauge ClickDiff condition changed"),
    ("flags &= ~(LEFTHELD|LEFTRELEASE|LEFTPRESS);",
     "the gauge does not clear the press flags on an unchanged value"),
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
    if '#include "slider.h"' not in new and '#include\t"slider.h"' not in new:
        new = new.replace('#include\t"function.h"',
                          '#include "slider.h"', 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "slider.h"
    text = header.read_text()
    new = text
    if '#include "sliderstub.h"' not in new:
        new = re.sub(r'#include\s+"gauge\.h"\s*\n', '#include "sliderstub.h"\n', new)
        new = re.sub(r'#include\s+"shapebtn\.h"\s*\n', "", new)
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
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_slider: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "slider.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_slider: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "slider.cpp").read_text()
    header = (root / "slider.h").read_text()
    stub_h = (root / "sliderstub.h").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_slider: the umbrella is still included")
    if '#include "slider.h"' not in source:
        raise SystemExit("prepare_slider: the module does not include slider.h")
    if '#include "sliderstub.h"' not in header:
        raise SystemExit("prepare_slider: sliderstub.h is not included")
    if "gauge.h" in strip_comments(header) or "shapebtn.h" in strip_comments(header):
        raise SystemExit("prepare_slider: the shipped gauge/shape headers remain")

    for name in ("class SliderClass : public GaugeClass",):
        if name not in header:
            raise SystemExit("prepare_slider: `%s` is missing" % name)
    for name, why in SOURCE_PINS:
        if name not in source:
            raise SystemExit("prepare_slider: " + why)
    for name, why in GAUGE_PINS:
        if name not in stub_h:
            raise SystemExit("prepare_slider: " + why)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_slider: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_slider: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_h:
            raise SystemExit("prepare_slider: the stub body `%s` is missing" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gauge.h", "shapebtn.h", "toggle.h",
                      "GadgetClass", "Peer->", "MFCD::Retrieve(void"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_slider: the stub carries the foreign `%s`" % forbidden)

    for name, value in (
            ("KN_NONE = 0", "KN_NONE"), ("KN_BUTTON = 0x8000", "KN_BUTTON"),
            ("BOXSTYLE_DOWN = 0", "BOXSTYLE_DOWN"),
            ("BOXSTYLE_RAISED = 1", "BOXSTYLE_RAISED")):
        if name not in stub_h:
            raise SystemExit("prepare_slider: %s is not the shipped value" % value)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_slider: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "slider.cpp")
    compile_one(root, "sliderstub.cpp")
    assert_closure(root)

    print("prepare_slider: umbrella routed at sliderstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
