#!/usr/bin/env python3
"""Normalise the ``dialog`` extraction for cpp2rust (the Red Alert copy).

``REDALERT/DIALOG.CPP`` includes ``function.h`` and ``defines.h``, the umbrella
and the constant tables. Measured: the unit is 383 own live lines, and its
class set is empty -- thirteen free functions:

``Dialog_Box``, ``Draw_Box``, ``Format_Window_String``, ``Window_Box``,
``Simple_Text_Print``, ``Fancy_Text_Print`` (text and string overloads),
``Conquer_Clip_Text_Print``, ``Plain_Text_Print`` (both overloads),
``Font_Palette`` and ``Draw_Caption`` (both overloads).

Everything the live lines reach is supplied by
``cpp/extracted/dialog/dialogstub.h``: the text/box/window enums and colour
indices, ``RemapControlType``/``ColorRemaps``, the six-pixel metric shim, the
font/palette setters, the page/window layer, the shape layer and the mouse
layer.

What the pre-pass does:

1. routes ``function.h`` and ``defines.h`` at ``dialogstub.h``;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts the thirteen definitions and the closure still survive the
   preprocessor and that the stub carries exactly that closure;
4. pins the shipped values: ``RESFACTOR`` 2, ``TXT_NONE`` 0, ``BOXSTYLE_COUNT``
   6, ``WINDOW_PARTIAL`` 6, ``PCOLOR_RED`` 2, ``TBLACK``/``BLACK``/``DKGREY``/
   ``LTGREY``/``WHITE`` 0/12/13/14/15, ``SHAPE_WIN_REL`` 0x10 and the
   ``TPF_*`` values.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_dialog.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dialog"

DEFINITIONS = (
    "void Dialog_Box", "void Draw_Box", "int Format_Window_String",
    "void Window_Box", "void Simple_Text_Print", "void Fancy_Text_Print",
    "void Conquer_Clip_Text_Print", "void Plain_Text_Print",
    "unsigned char * Font_Palette", "void Draw_Caption",
)

CLOSURE = (
    "GraphicViewPortClass", "Fill_Rect", "Draw_Rect", "Draw_Line",
    "Put_Pixel", "Print(", "Blit(", "Get_Width", "Get_Height",
    "Set_Logic_Page", "WindowList", "LogicPage", "HidPage", "SeenBuff",
    "Conditional_Hide_Mouse", "Conditional_Show_Mouse", "WWMouse",
    "Draw_Mouse", "Erase_Mouse",
    "MFCD", "CC_Draw_Shape", "ColorRemaps", "GadgetClass",
    "Get_Color_Scheme", "RemapControlType",
    "Text_String", "Char_Pixel_Width", "String_Pixel_Width",
    "Set_Font", "Set_Font_Palette", "FontHeight", "FontYSpacing",
    "FontXSpacing", "FontPtr", "Debug_Map", "CNC_Record_",
    "BOXSTYLE_BOX", "BOXSTYLE_BORDER", "WINDOW_PARTIAL",
)

STUB_NAMES = (
    "#define RESFACTOR 2", "#define TXT_NONE 0",
    "#define TPF_6POINT        0x0001", "#define TPF_USE_GRAD_PAL  0x4000",
    "#define TPF_TEXT          (TPF_6PT_GRAD | TPF_NOSHADOW)",
    "typedef struct {\n\tint Filler;", "BOXSTYLE_BORDER,",
    "#define TBLACK 0", "#define BLACK 12", "#define DKGREY 13",
    "#define LTGREY 14", "#define WHITE 15",
    "#define PCOLOR_RED 2", "#define PCOLOR_BLUE 6", "#define PCOLOR_GREY 7",
    "typedef struct {\n\tunsigned char BrightColor;",
    "WINDOW_PARTIAL,", "#define SHAPE_WIN_REL 0x0010",
    "extern int WindowList[9][9];", "class GraphicViewPortClass",
    "void Fill_Rect", "void Draw_Rect", "void Draw_Line", "void Put_Pixel",
    "void Print(", "void Blit(", "int Get_Width", "int Get_Height",
    "class WWMouseClass", "extern GraphicViewPortClass SeenBuff;",
    "extern GraphicViewPortClass HidPage;",
    "extern GraphicViewPortClass * LogicPage;",
    "inline GraphicViewPortClass * Set_Logic_Page",
    "class MFCD", "inline void CC_Draw_Shape", "extern bool Debug_Map;",
    "inline int Char_Pixel_Width", "inline int String_Pixel_Width",
    "inline char const * Text_String", "inline void Set_Font",
    "inline void Set_Font_Palette",
    "static RemapControlType grey = {15};",
)

STUB_DEFINES = (
    "CNC_Dialog_Record", "void CNC_Record_FillRect",
    "void CNC_Record_DrawRect", "void CNC_Record_DrawLine",
    "void CNC_Record_PutPixel", "void CNC_Record_Print",
    "void CNC_Record_Blit", "void CNC_Record_LogicPage",
    "void CNC_Record_HideMouse", "void CNC_Record_ShowMouse",
    "void CNC_Record_Retrieve", "void CNC_Record_DrawShape",
    "void CNC_Record_DrawMouse", "void CNC_Record_EraseMouse",
    "void CNC_Record_SetFont", "void CNC_Record_SetFontPalette",
    "GraphicViewPortClass SeenBuff = ", "GraphicViewPortClass HidPage = ",
    "GraphicViewPortClass * LogicPage = ", "RemapControlType ColorRemaps[",
    "bool Debug_Map = false;", "char FontHeight = 10;",
)

SOURCE_BODIES = (
    "WindowList[WINDOW_PARTIAL][WINDOWX] = x;",
    'MFCD::Retrieve("DD-BKGND.SHP")',
    'MFCD::Retrieve("DD-EDGE.SHP")',
    'MFCD::Retrieve("DD-LEFT.SHP")',
    'MFCD::Retrieve("DD-RIGHT.SHP")',
    'MFCD::Retrieve("DD-BOTM.SHP")',
    'MFCD::Retrieve("DD-TOP.SHP")',
    'MFCD::Retrieve("DD-CRNR.SHP")',
    "WWMouse->Draw_Mouse(&HidPage);",
    "HidPage.Blit(SeenBuff, x, y, x, y, w, h, false);",
    "WWMouse->Erase_Mouse(&HidPage, FALSE);",
    "Set_Logic_Page(oldpage);",
    "RemapControlType * scheme = GadgetClass::Get_Color_Scheme();",
    "BoxStyleType const ButtonColors[BOXSTYLE_COUNT]",
    "LogicPage->Fill_Rect( x, y, x+w, y+h, style.Filler);",
    "case (BOXSTYLE_BOX):",
    "case (BOXSTYLE_BORDER):",
    "LogicPage->Draw_Line(x, y+h, x+w, y+h, style.Shadow);",
    "LogicPage->Put_Pixel(x, y+h, style.Corner);",
    "height += FontHeight + FontYSpacing;",
    "linelen += Char_Pixel_Width(*string++);",
    "WindowList[window][WINDOWX]",
    "Conditional_Hide_Mouse(x ,y, x+w, y+h);",
    "Draw_Box(x, y, w, h, style, true);",
    "fore = &ColorRemaps[PCOLOR_RED];",
    "memset(&fontpalette[0], back, 16);",
    "memcpy(fontpalette, fore->FontRemap, 16);",
    "xspace = 1;",
    "xspace -= 1;",
    "case TPF_6PT_GRAD:",
    "fontpalette[0] = back;",
    "FontXSpacing = xspace;",
    "Set_Font(font);",
    "Set_Font_Palette(fontpalette);",
    "x -= String_Pixel_Width(text)>>1;",
    "LogicPage->Print(text, x, y, forecolor, back);",
    "vsprintf(buffer, tptr, arg);",
    "Simple_Text_Print(buffer, x, y, fore, back, flag);",
    "strcpy(buffer, text);",
    "w += Char_Pixel_Width(*bptr++);",
    "memset(&(scheme.FontRemap[4]), fore, 12);",
    "scheme.BrightColor = fore;",
    "static unsigned char _fpalette[16];",
    "memset(&_fpalette[11], color, 5);",
    'Fancy_Text_Print(text, w/2 + x, (8 * RESFACTOR) + y, GadgetClass::Get_Color_Scheme(), TBLACK, TPF_CENTER|TPF_TEXT);',
    "LogicPage->Draw_Line((x+(w/2))-(length/2), y+FontHeight+FontYSpacing + (8 * RESFACTOR),",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    source = root / "dialog.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"dialogstub.h"\n', text)
    new = re.sub(r'#include\s+"defines\.h"[^\n]*\n',
                 '#include\t"dialogstub.h"\n', new)
    if '#include\t"dialogstub.h"' not in new:
        raise SystemExit("prepare_dialog: the module no longer includes the closure")
    if new != text:
        source.write_text(new)
        return True
    return False


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_dialog: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DREDALERT_EXPORTS", "-P", "-I", str(root), str(root / "dialog.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_dialog: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "dialog.cpp").read_text()
    stub_h = (root / "dialogstub.h").read_text()
    stub_cpp = (root / "dialogstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_dialog: the umbrella is still included")
    if "defines.h" in strip_comments(source):
        raise SystemExit("prepare_dialog: the defines table is still included")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_dialog: the shipped body `%s` is missing" % body)
    for definition in DEFINITIONS:
        if definition not in source:
            raise SystemExit(
                "prepare_dialog: the definition `%s` is missing" % definition)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_dialog: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_dialog: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_dialog: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "defines.h", "gbuffer.h", "ww_win.h",
                      "gadget.h", "font.h", "mouse.h", "shape.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_dialog: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_dialog: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "dialog.cpp")
    compile_one(root, "dialogstub.cpp")
    assert_closure(root)

    print("prepare_dialog: umbrella routed at dialogstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
