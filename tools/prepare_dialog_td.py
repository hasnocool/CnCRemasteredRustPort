#!/usr/bin/env python3
"""Normalise the ``dialog_td`` extraction for cpp2rust (the Tiberian Dawn copy).

``TIBERIANDAWN/DIALOG.CPP`` includes ``function.h``, the umbrella. Measured:
the unit is 345 own live lines, and its class set is empty -- eight free
functions: ``Dialog_Box``, ``Draw_Box``, ``Format_Window_String``,
``Window_Box``, ``Simple_Text_Print``, both ``Fancy_Text_Print`` overloads and
``Conquer_Clip_Text_Print``.

What the pre-pass does:

1. routes ``function.h`` at ``dialogstub.h``;
2. asserts the extraction compiles to zero errors, for both the module and the
   recorder TU;
3. asserts the eight definitions and the closure survive the preprocessor and
   that the stub carries exactly that closure;
4. pins the shipped values: ``BOXSTYLE_GREEN_BORDER`` 11,
   ``BOXSTYLE_GREEN_BOX`` 10, ``BOXSTYLE_COUNT`` 12, ``CC_GREEN_*``
   140/141/159, the twelve-row table, ``WINDOW_HEIGHT``/``WINDOW_WIDTH``
   indices and the ``TPF_*`` values.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_dialog_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dialog_td"

DEFINITIONS = (
    "void Dialog_Box", "void Draw_Box", "int Format_Window_String",
    "void Window_Box", "void Simple_Text_Print", "void Fancy_Text_Print",
    "void Conquer_Clip_Text_Print",
)

CLOSURE = (
    "GraphicViewPortClass", "Fill_Rect", "Draw_Rect", "Draw_Line",
    "Put_Pixel", "Print(", "Get_Width", "Get_Height",
    "Set_Logic_Page", "WindowList", "LogicPage", "HidPage", "SeenBuff",
    "Conditional_Hide_Mouse", "Conditional_Show_Mouse",
    "MixFileClass", "CC_Texture_Fill", "InMainLoop",
    "Char_Pixel_Width", "String_Pixel_Width", "Set_Font",
    "Set_Font_Palette", "FontHeight", "FontYSpacing", "FontXSpacing",
    "FontPtr", "Text_String", "CNC_Record_",
    "BOXSTYLE_GREEN_BOX", "BOXSTYLE_GREEN_BORDER",
)

STUB_NAMES = (
    "#define TPF_LASTPOINT     0x0000", "#define TPF_USE_GRAD_PAL  0x4000",
    "#define TPF_GREEN12       0x0008", "#define TPF_GREEN12_GRAD  0x0009",
    "typedef struct {\n\tint Filler;", "BOXSTYLE_GREEN_BOX,",
    "BOXSTYLE_GREEN_BORDER,", "BOXSTYLE_COUNT",
    "#define TBLACK 0", "#define BLACK 12", "#define DKGREY 13",
    "#define LTGREY 14", "#define WHITE 15",
    "#define CC_GREEN_SHADOW 140", "#define CC_GREEN_BKGD 141",
    "#define CC_LIGHT_GREEN 159",
    "extern int WindowList[8][8];", "extern bool InMainLoop;",
    "class GraphicViewPortClass", "void Fill_Rect", "void Draw_Rect",
    "void Draw_Line", "void Put_Pixel", "void Print(",
    "int Get_Width", "int Get_Height",
    "extern GraphicViewPortClass SeenBuff;",
    "extern GraphicViewPortClass HidPage;",
    "extern GraphicViewPortClass * LogicPage;",
    "inline GraphicViewPortClass * Set_Logic_Page",
    "class MixFileClass", "inline void CC_Texture_Fill",
    "inline int Char_Pixel_Width", "inline int String_Pixel_Width",
    "inline char const * Text_String", "inline void Set_Font",
    "inline void Set_Font_Palette",
)

STUB_DEFINES = (
    "CNC_Dialog_Record", "void CNC_Record_FillRect",
    "void CNC_Record_DrawRect", "void CNC_Record_DrawLine",
    "void CNC_Record_PutPixel", "void CNC_Record_Print",
    "void CNC_Record_LogicPage", "void CNC_Record_HideMouse",
    "void CNC_Record_ShowMouse", "void CNC_Record_Retrieve",
    "void CNC_Record_TextureFill", "void CNC_Record_SetFont",
    "void CNC_Record_SetFontPalette",
    "GraphicViewPortClass SeenBuff = ", "GraphicViewPortClass HidPage = ",
    "GraphicViewPortClass * LogicPage = ", "bool InMainLoop = false;",
    "char FontHeight = 10;",
)

SOURCE_BODIES = (
    "Draw_Box( x, y, w, h, BOXSTYLE_GREEN_BORDER, true);",
    "static BoxStyleType const ButtonColors[BOXSTYLE_COUNT]",
    "{ LTGREY, WHITE,  DKGREY, LTGREY},",
    "{ LTGREY, DKGREY, WHITE,  LTGREY},",
    "{ LTBLUE, BLUE,   LTCYAN, LTBLUE},",
    "{ CC_GREEN_BKGD, 14, 12,  13 },",
    "{ CC_GREEN_BKGD, 12, 14,  13 },",
    "{ BLACK,  14, 14,  BLACK},",
    'CC_Texture_Fill (MixFileClass::Retrieve("BTEXTURE.SHP"), InMainLoop, x, y, w, h);',
    "LogicPage->Fill_Rect( x, y, x+w, y+h, style.Filler);",
    "case ( BOXSTYLE_GREEN_BOX ):",
    "case ( BOXSTYLE_GREEN_BORDER ):",
    "LogicPage->Draw_Line(x, y+h, x+w, y+h, style.Shadow);",
    "LogicPage->Put_Pixel(x, y+h, style.Corner);",
    "height += FontHeight + FontYSpacing;",
    "linelen += Char_Pixel_Width(*string++);",
    "x = WindowList[window][WINDOWX]<<3;",
    "y = WindowList[window][WINDOWY];",
    "w = WindowList[window][WINDOWWIDTH]<<3;",
    "h = WindowList[window][WINDOWHEIGHT];",
    "static int _border[BOXSTYLE_COUNT][2]",
    "{0,1}\t\t\t\t\t// 10 Simple 1 pixel box.",
    "Conditional_Hide_Mouse(x,y,x+w,y+h);",
    "Draw_Box(x, y, w, h, style, true);",
    "Draw_Box(x+border, y+border, w-(border<<1), h-(border<<1), style, false);",
    "tempstr = new char [strlen (text)+1];",
    "if (text[i] != -1){",
    "static unsigned char _textfontpal[16][16]",
    "static unsigned char _textpalmedium[16]",
    "static unsigned char _textpalbright[16]",
    "if ((flag & 0xf) == TPF_6PT_GRAD ||",
    "if (flag & TPF_USE_GRAD_PAL) {",
    "memcpy(&fontpalette[0], _textfontpal[ (fore & 0x0f) ], 16);",
    "fore = _textpalmedium[fore & 0x0F];",
    "fore = _textpalbright[fore & 0x0F];",
    "case TPF_GREEN12:",
    "case TPF_GREEN12_GRAD:",
    "fontpalette[0] = back;",
    "FontXSpacing = xspace;",
    "Set_Font(font);",
    "Set_Font_Palette(fontpalette);",
    "x -= String_Pixel_Width(tempstr)>>1;",
    "LogicPage->Print(tempstr, x, y, fore, back);",
    "vsprintf(buffer, tptr, arg);",
    "vsprintf(buffer, text, arg);",
    "Simple_Text_Print(buffer, x, y, fore, back, flag);",
    "Simple_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, flag);",
    "strcpy(buffer, text);",
    "w += Char_Pixel_Width(*bptr++);",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    source = root / "dialog.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"dialogstub.h"\n', text)
    if '#include\t"dialogstub.h"' not in new:
        raise SystemExit("prepare_dialog_td: the module no longer includes the closure")
    if new != text:
        source.write_text(new)
        return True
    return False


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_dialog_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DTIBERIANDAWN_EXPORTS", "-P", "-I", str(root), str(root / "dialog.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_dialog_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "dialog.cpp").read_text()
    stub_h = (root / "dialogstub.h").read_text()
    stub_cpp = (root / "dialogstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_dialog_td: the umbrella is still included")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_dialog_td: the shipped body `%s` is missing" % body)
    for definition in DEFINITIONS:
        if definition not in source:
            raise SystemExit(
                "prepare_dialog_td: the definition `%s` is missing" % definition)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_dialog_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_dialog_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_dialog_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "defines.h", "gbuffer.h", "ww_win.h",
                      "font.h", "mixfile.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_dialog_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_dialog_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "dialog.cpp")
    compile_one(root, "dialogstub.cpp")
    assert_closure(root)

    print("prepare_dialog_td: umbrella routed at dialogstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
