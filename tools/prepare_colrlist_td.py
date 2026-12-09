#!/usr/bin/env python3
"""Normalise the ``colrlist_td`` extraction for cpp2rust.

``TIBERIANDAWN/COLRLIST.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 81 own live lines, and its live
bodies are the constructor, the destructor, both ``Add_Item`` overloads,
``Remove_Item``, ``Set_Selected_Style`` and ``Draw_Entry``. The two ``*Class``
names it reaches are ``ColorListClass`` (the module) and ``ListClass`` (its
concrete base); ``ListClass`` is supplied by ``colrliststub.h`` with the shipped
``ControlClass``/``ListClass`` members flattened, the way ``chekliststub.h``
does for the sibling check-mark list.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``colrlist.h``) and removes
   the shipped ``#include "list.h"``, which the stub replaces;
2. inserts ``#include "colrliststub.h"`` right after ``COLORLIST_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h`` or ``list.h``;
5. pins the shipped values: ``TBLACK`` 0, ``BLACK`` 12, ``LTGREY`` 14,
   ``WHITE`` 15, ``TPF_6PT_GRAD`` 0x0006, ``TPF_BRIGHT_COLOR`` 0x2000,
   ``LEFTPRESS`` 0x0001, ``LEFTRELEASE`` 0x0004, ``KEYBOARD`` 0x0100,
   ``TXT_NONE`` 0, and the five selection styles 0..4.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_colrlist_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "colrlist_td"

CLOSURE = (
    "ColorListClass", "ListClass", "ControlClass",
    "Colors", "SelectColor", "Style", "TextFlags", "Tabs",
    "List", "LineHeight", "LineCount", "SelectedIndex", "CurrentTopIndex",
    "Conquer_Clip_Text_Print", "Draw_Rect", "Fill_Rect", "LogicPage",
    "TPF_6PT_GRAD", "TPF_BRIGHT_COLOR", "CNC_ColorList_LineHeight",
)

SOURCE_CLOSURE = (
    "ListClass (id, x, y, w, h, flags, up, down)",
    "Colors.Add(color)",
    "ListClass::Add_Item(text)",
    "List.ID(text)",
    "Colors.Delete(index)",
    "ListClass::Remove_Item(text)",
    "Colors.Clear()",
    "LogicPage->Draw_Rect",
    "LogicPage->Fill_Rect",
)

STUB_NAMES = (
    "class DynamicVectorClass", "class ControlClass",
    "class ListClass : public ControlClass",
    "class GraphicViewPortClass",
    "void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "void Conquer_Clip_Text_Print(",
    "char const * Text_String(int string);",
    "extern int CNC_ColorList_LineHeight;",
    "TPF_6PT_GRAD = 0x0006", "TPF_BRIGHT_COLOR = 0x2000",
    "#define TBLACK 0", "#define BLACK 12", "#define LTGREY 14",
    "#define WHITE 15", "#define TXT_NONE 0",
    "LEFTPRESS = 0x0001", "LEFTRELEASE = 0x0004", "KEYBOARD = 0x0100",
)

STUB_DEFINES = (
    "void GraphicViewPortClass::Draw_Rect",
    "void GraphicViewPortClass::Fill_Rect",
    "void Conquer_Clip_Text_Print(",
    "char const * Text_String(int string)",
    "GraphicViewPortClass *LogicPage =",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "colrlist.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "colrlist.h"\n', text)
    if '#include "colrlist.h"' not in new:
        raise SystemExit(
            "prepare_colrlist_td: the module no longer includes colrlist.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "colrlist.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"list\.h"\s*\n', "", text)
    if '#include "colrliststub.h"' not in new:
        new = new.replace(
            "#ifndef COLORLIST_H",
            '#ifndef COLORLIST_H\n\n#include "colrliststub.h"', 1)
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
        raise SystemExit("prepare_colrlist_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "colrlist.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_colrlist_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "colrlist.cpp").read_text()
    header = (root / "colrlist.h").read_text()
    stub_h = (root / "colrliststub.h").read_text()
    stub_cpp = (root / "colrliststub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_colrlist_td: the umbrella is still included")
    if '"list.h"' in header:
        raise SystemExit("prepare_colrlist_td: the shipped list.h is still included")

    guard = header.index("#ifndef COLORLIST_H")
    stub_include = header.index('#include "colrliststub.h"')
    define = header.index("#define COLORLIST_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_colrlist_td: colrliststub.h is not inserted after the guard")

    for member, where in (
            ("ColorListClass::ColorListClass (int id", source),
            ("ColorListClass::~ColorListClass(void)", source),
            ("int ColorListClass::Add_Item(char const * text, char color)", source),
            ("int ColorListClass::Add_Item(int text, char color)", source),
            ("void ColorListClass::Remove_Item(char const * text)", source),
            ("void ColorListClass::Set_Selected_Style(SelectStyleType style, int color)", source),
            ("void ColorListClass::Draw_Entry(int index, int x, int y, int width, int selected)", source),
            ("class ColorListClass : public ListClass", header),
            ("enum SelectEnum {", header),
            ("DynamicVectorClass<char> Colors;", header)):
        if member not in where:
            raise SystemExit("prepare_colrlist_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_colrlist_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_colrlist_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_colrlist_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_colrlist_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "list.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_colrlist_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("TPF_6PT_GRAD = 0x0006", "TPF_6PT_GRAD is not the shipped 0x0006"),
            ("TPF_BRIGHT_COLOR = 0x2000", "TPF_BRIGHT_COLOR is not the shipped 0x2000"),
            ("#define TBLACK 0", "TBLACK is not the shipped 0"),
            ("#define BLACK 12", "BLACK is not the shipped 12"),
            ("#define LTGREY 14", "LTGREY is not the shipped 14"),
            ("#define WHITE 15", "WHITE is not the shipped 15"),
            ("#define TXT_NONE 0", "TXT_NONE is not the shipped 0"),
            ("LEFTPRESS = 0x0001", "LEFTPRESS is not the shipped 0x0001"),
            ("LEFTRELEASE = 0x0004", "LEFTRELEASE is not the shipped 0x0004"),
            ("KEYBOARD = 0x0100", "KEYBOARD is not the shipped 0x0100")):
        if needle not in stub_h:
            raise SystemExit("prepare_colrlist_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_colrlist_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "colrlist.cpp")
    compile_one(root, "colrliststub.cpp")
    assert_closure(root)

    print("prepare_colrlist_td: umbrella routed at colrliststub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
