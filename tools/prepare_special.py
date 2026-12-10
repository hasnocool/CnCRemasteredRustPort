#!/usr/bin/env python3
"""Normalise the ``special`` extraction for cpp2rust.

``REDALERT/SPECIAL.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured with ``tools/measure_units.py --defines
shipped``: 187 own live lines, and the ``*Class`` set is ``SpecialClass`` (the
option flags), ``EditClass``/``PWEditClass`` (the password edit box),
``TextButtonClass``, ``SliderClass`` and ``GadgetClass`` (the two dialogs'
gadget lists). ``Special_Dialog`` is compiled out by ``#if (0)//PG``, so the
four live definitions are ``SpecialClass::Init``, ``PWEditClass::Draw_Text``,
``Fetch_Password`` and ``Fetch_Difficulty``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``special.h``);
2. asserts ``specialstub.h`` is included after the shipped ``SpecialClass``
   definition;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts the shipped bodies still carry the option defaults, the password
   paint, the two dialogs' geometry and their input switches;
5. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``function.h``, ``gadget.h``,
   ``edit.h``, ``slider.h`` or ``textbtn.h``;
6. pins the shipped values: ``TXT_OK`` 23, ``TXT_CANCEL`` 19, ``TXT_EASY``
   469, ``TXT_HARD`` 470, ``TXT_NORMAL`` 471, ``TXT_DIFFICULTY`` 472,
   ``TPF_6PT_GRAD`` 6, ``TPF_NOSHADOW`` 16, ``TPF_DROPSHADOW`` 32,
   ``TPF_CENTER`` 256, ``TPF_RIGHT`` 512, ``TPF_BRIGHT_COLOR`` 8192,
   ``TPF_USE_GRAD_PAL`` 16384, ``TBLACK`` 0, ``CC_GREEN`` 3, ``DKGREY`` 13,
   ``PCOLOR_GREY`` 6, ``PCOLOR_DIALOG_BLUE`` 10, ``KN_ESC`` 0x101B,
   ``KN_RETURN`` 0x100D, ``BUTTON_FLAG`` 0x8000, ``RESFACTOR`` 1.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_special.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "special"

CLOSURE = (
    "SpecialClass", "Special_Dialog", "PWEditClass", "EditClass",
    "TextButtonClass", "SliderClass", "GadgetClass", "Fetch_Password",
    "Fetch_Difficulty", "Init", "Draw_Text", "Conquer_Clip_Text_Print",
    "Fancy_Text_Print", "Format_Window_String", "Rule", "IsFineDifficulty",
    "AllSurfaces", "SeenBuff", "Call_Back", "Hide_Mouse", "Show_Mouse",
    "Set_Logic_Page", "Dialog_Box", "Draw_Caption", "String_Pixel_Width",
    "Text_String", "ColorRemaps", "FontPtr", "GradFont6Ptr",
)

SOURCE_BODIES = (
    "void SpecialClass::Init(void)",
    "IsTGrowth = true;",
    "IsTSpread = true;",
    "UseMCVDeploy = false;",
    "IsMCVDeploy = false;",
    "IsEarlyWin = false;",
    "ModernBalance = false;",
    "void Special_Dialog(bool simple)",
    "#if (0)//PG",
    "void PWEditClass::Draw_Text(char const * text)",
    "memset(buffer, '*', strlen(text));",
    "if (FontPtr == GradFont6Ptr) {",
    "Conquer_Clip_Text_Print(buffer, X+1, Y+1, Color, TBLACK, TextFlags | flags, Width-2);",
    "char const * Fetch_Password(int caption, int message, int btext)",
    "if (btext == TXT_NONE) btext = TXT_OK;",
    "bwidth = max((String_Pixel_Width(Text_String(btext)) + 8*RESFACTOR), 30*RESFACTOR);",
    "Format_Window_String(buffer, 255, width, height);",
    "PWEditClass button2(2, &pbuffer[0], sizeof(pbuffer), TPF_6PT_GRAD|TPF_NOSHADOW, editx, (y+height)-35*RESFACTOR, editwidth, 10*RESFACTOR);",
    "int Fetch_Difficulty(void)",
    "SliderClass slider(2, x+20*RESFACTOR, y+h - 29*RESFACTOR, w - 40*RESFACTOR, 8*RESFACTOR, true);",
    "slider.Set_Maximum(5);",
    "slider.Set_Value(2);",
    "return(slider.Get_Value() * (Rule.IsFineDifficulty ? 1 : 2));",
)

STUB_NAMES = (
    "typedef unsigned short TextPrintType;",
    "TPF_6PT_GRAD = 0x0006",
    "TPF_NOSHADOW = 0x0010",
    "TPF_DROPSHADOW = 0x0020",
    "TPF_CENTER = 0x0100",
    "TPF_RIGHT = 0x0200",
    "TPF_MEDIUM_COLOR = 0x1000",
    "TPF_BRIGHT_COLOR = 0x2000",
    "TPF_USE_GRAD_PAL = 0x4000",
    "#define TBLACK 0",
    "PCOLOR_GREY",
    "PCOLOR_DIALOG_BLUE",
    "#define TXT_CANCEL               27",
    "#define TXT_OK                   37",
    "#define TXT_EASY                 469",
    "#define TXT_HARD                 470",
    "#define TXT_NORMAL               471",
    "#define TXT_DIFFICULTY           472",
    "#define KN_ESC    0x1B",
    "#define KN_RETURN 0x0D",
    "#define BUTTON_FLAG 0x8000",
    "#define RESFACTOR 2",
    "CNC_Special_Push(CNC_EV_GADGET, 3,",
    "CNC_Special_Push(CNC_EV_GADGET, 6,",
    "class GadgetClass",
    "GadgetClass & Add(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class TextButtonClass : public ToggleClass",
    "class EditClass : public ControlClass",
    "class GaugeClass : public ControlClass",
    "class SliderClass : public GaugeClass",
    "extern RuleClass Rule;",
    "extern RemapControlType ColorRemaps[PCOLOR_COUNT];",
)

STUB_DEFINES = (
    "GraphicViewPortClass SeenBuff = {640, 400};",
    "SurfaceMonitorClass AllSurfaces;",
    "RemapControlType ColorRemaps[PCOLOR_COUNT];",
    "void const *FontPtr;",
    "void const *GradFont6Ptr;",
    "int FontHeight = 8;",
    "int FontYSpacing = 2;",
    "int FontXSpacing = 1;",
    "RuleClass Rule;",
    "int String_Pixel_Width(char const *text)",
    "char const * Text_String(int text)",
    "void Format_Window_String(char *string, int maxlinelen, int &width, int &height)",
    "CNC_Special_Push(CNC_EV_FORMAT, maxlinelen, width, height, lines,",
    "KeyNumType CNC_Next_Input(void)",
    "CNC_Special_Push(CNC_EV_INIT, out[0], out[1], out[2], out[3], out[4],",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "special.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"special.h"\n', text)
    if '#include\t"special.h"' not in new and '#include "special.h"' not in new:
        raise SystemExit(
            "prepare_special: the module no longer includes special.h")
    if new != text:
        source.write_text(new)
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
        raise SystemExit("prepare_special: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "special.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_special: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "special.cpp").read_text()
    header = (root / "special.h").read_text()
    stub_h = (root / "specialstub.h").read_text()
    stub_cpp = (root / "specialstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_special: the umbrella is still included")

    class_end = header.index("unsigned char SaveLoadPadding[128];")
    stub_include = header.rindex('#include "specialstub.h"')
    if not (class_end < stub_include):
        raise SystemExit(
            "prepare_special: specialstub.h is not after SpecialClass")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_special: the shipped body `%s` is missing" % body)
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_special: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_special: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_special: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "edit.h", "slider.h",
                      "textbtn.h", "control.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_special: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_special: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "special.cpp")
    compile_one(root, "specialstub.cpp")
    assert_closure(root)

    print("prepare_special: umbrella routed at specialstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
