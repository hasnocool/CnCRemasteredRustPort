#!/usr/bin/env python3
"""Normalise the ``textbtn_td`` extraction for cpp2rust.

``TIBERIANDAWN/TEXTBTN.CPP`` is ``TextButtonClass``: a toggle button with a
``char const *`` to print, a ``TextPrintType`` style and an optional black
border. Measured: 137 own live lines -- the three constructors, ``Draw_Me``,
both ``Set_Text`` overloads, ``Draw_Background`` and ``Draw_Text``. The
``*Class`` set is ``TextButtonClass`` (the module), ``ToggleClass`` (its direct
base), ``ControlClass`` (whose ``Draw_Me`` the module calls by name) and
``GadgetClass`` (the redraw gate). It includes ``function.h``, the umbrella
that pulls in the whole object model.

The closure those live lines actually reach:

* ``GadgetClass`` / ``ControlClass`` / ``ToggleClass`` -- the bases, whose
  constructors and redraw gates are transcribed into ``textbtnstub.h`` from
  ``TIBERIANDAWN/GADGET.CPP`` / ``CONTROL.CPP`` / ``TOGGLE.CPP``.
* ``TextPrintType`` -- ``DEFINES.H:1893``'s ``unsigned short`` bitmap,
  narrowed to the bits this unit stores or tests: ``TPF_8POINT`` 0x0002,
  ``TPF_6PT_GRAD`` 0x0006, ``TPF_NOSHADOW`` 0x0010, ``TPF_CENTER`` 0x0100,
  ``TPF_MEDIUM_COLOR`` 0x1000, ``TPF_BRIGHT_COLOR`` 0x2000 and
  ``TPF_USE_GRAD_PAL`` 0x4000.
* ``BoxStyleEnum`` -- ``DEFINES.H:1758``. This game's enum has twelve
  entries: ``BOXSTYLE_DIS_RAISED`` is 4 (not Red Alert's 3),
  ``BOXSTYLE_GREEN_DOWN`` 6, ``BOXSTYLE_GREEN_RAISED`` 7 and
  ``BOXSTYLE_GREEN_DIS_RAISED`` 9; ``BOXSTYLE_DOWN`` is 0 and
  ``BOXSTYLE_RAISED`` is 1.
* ``ColorType`` -- ``WWSTD.H:203-219``: ``TBLACK`` 0, ``GREEN`` 3 (the
  gradient caption via ``DEFINES.H:2810``'s ``CC_GREEN``), ``RED`` 8,
  ``BLACK`` 12, ``GREY`` 13 (``COMPAT.H:141``'s ``DKGREY``), ``LTGREY`` 14
  and ``WHITE`` 15.
* ``Text_String`` -- ``INLINE.H``, the shipped string-table lookup. The stub
  supplies a deterministic per-id string and records the id.
* ``GraphicViewPortClass`` / ``LogicPage`` / ``SeenBuff`` -- the display
  surface whose identity comparison gates the mouse hiding and whose
  ``Draw_Rect`` draws the black border.
* ``String_Pixel_Width``, ``FontHeight`` (a ``char``), ``FontYSpacing``,
  ``Fancy_Text_Print`` (whose ``fore`` is the shipped colour index, an
  ``unsigned`` -- not Red Alert's scheme pointer), ``Draw_Box``,
  ``Conditional_Hide_Mouse`` / ``Conditional_Show_Mouse`` -- the font,
  dialog and drawing layer, declared in the stub and defined as recorders in
  ``textbtnstub.cpp``.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``textbtn.h``.
2. Removes the shipped ``#include "toggle.h"`` and inserts
   ``#include "textbtnstub.h"`` right after the header's ``#ifndef`` guard.
3. Asserts every member of the module survived, that the stub carries exactly
   the closure, and that no umbrella name leaked in.
4. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU.
5. Pins the shipped values: ``TPF_8POINT`` 0x0002, ``TPF_6PT_GRAD`` 0x0006,
   ``TPF_NOSHADOW`` 0x0010, ``TPF_CENTER`` 0x0100, ``TPF_MEDIUM_COLOR``
   0x1000, ``TPF_BRIGHT_COLOR`` 0x2000, ``TPF_USE_GRAD_PAL`` 0x4000,
   ``BOXSTYLE_DIS_RAISED`` 4, ``BOXSTYLE_GREEN_DOWN`` 6,
   ``BOXSTYLE_GREEN_RAISED`` 7, ``BOXSTYLE_GREEN_DIS_RAISED`` 9, ``BLACK`` 12,
   ``DKGREY`` 13, ``LTGREY`` 14, ``WHITE`` 15, ``RED`` 8, ``CC_GREEN`` 3.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_textbtn_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "textbtn_td"

# The definitions the shipped unit owns; the constructors appear three times
# and `Set_Text` twice.
MEMBERS = (
    ("TextButtonClass::TextButtonClass", 3),
    ("TextButtonClass::Draw_Me", 1),
    ("TextButtonClass::Set_Text", 2),
    ("TextButtonClass::Draw_Background", 1),
    ("TextButtonClass::Draw_Text", 1),
)

# The stub's exact closure.
STUB_REQUIRED = (
    "typedef unsigned short TextPrintType;",
    "TPF_8POINT        = 0x0002",
    "TPF_6PT_GRAD      = 0x0006",
    "TPF_NOSHADOW      = 0x0010",
    "TPF_CENTER        = 0x0100",
    "TPF_MEDIUM_COLOR  = 0x1000",
    "TPF_BRIGHT_COLOR  = 0x2000",
    "TPF_USE_GRAD_PAL  = 0x4000",
    "BOXSTYLE_DIS_RAISED = 4",
    "BOXSTYLE_GREEN_DOWN = 6",
    "BOXSTYLE_GREEN_RAISED = 7",
    "BOXSTYLE_GREEN_DIS_RAISED = 9",
    "BOXSTYLE_COUNT = 12",
    "TBLACK = 0",
    "GREEN = 3",
    "RED = 8",
    "BLACK = 12",
    "GREY = 13",
    "LTGREY = 14",
    "WHITE = 15",
    "#define DKGREY GREY",
    "#define CC_GREEN GREEN",
    "#define TXT_NONE 0",
    "class GraphicViewPortClass {",
    "void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "extern GraphicViewPortClass SeenBuff;",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);",
    "void Conditional_Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
    "unsigned int String_Pixel_Width(char const *string);",
    "extern int FontYSpacing;",
    "extern char FontHeight;",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y,",
    "char const * Text_String(int string);",
    "class GadgetClass {",
    "GadgetClass(int x, int y, int w, int h, unsigned flags,",
    "virtual int Draw_Me(int forced=false);",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "unsigned IsPressed;",
    "unsigned IsOn;",
    "unsigned IsToggleType;",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ListClass", "KeyNumType", "Draw_All",
                  "Set_Focus", "Clicked_On", "Peer")

# The module's live closure, as reached in the source.
SOURCE_CLOSURE = (
    "ToggleClass(id, x, y, w, h)",
    "ToggleClass(0, 0, 0, 0, 0)",
    "ControlClass::Draw_Me(forced)",
    "Conditional_Hide_Mouse",
    "Conditional_Show_Mouse",
    "SeenBuff",
    "LogicPage->Draw_Rect",
    "Draw_Box",
    "BOXSTYLE_GREEN_DIS_RAISED",
    "BOXSTYLE_GREEN_DOWN",
    "BOXSTYLE_GREEN_RAISED",
    "BOXSTYLE_DIS_RAISED",
    "BOXSTYLE_DOWN",
    "BOXSTYLE_RAISED",
    "BLACK",
    "String_Pixel_Width",
    "FontHeight",
    "FontYSpacing",
    "Set_Text(text)",
    "Set_Text(Text_String(text), resize)",
    "TXT_NONE",
    "Text_String",
    "Fancy_Text_Print",
    "TPF_6PT_GRAD",
    "TPF_USE_GRAD_PAL",
    "TPF_BRIGHT_COLOR",
    "TPF_MEDIUM_COLOR",
    "TPF_8POINT",
    "TPF_CENTER",
    "TPF_NOSHADOW",
    "CC_GREEN",
    "LTGREY",
    "DKGREY",
    "WHITE",
    "RED",
    "TBLACK",
    "Flag_To_Redraw",
    "IsBlackBorder",
    "IsPressed",
    "IsOn",
    "IsDisabled",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path, source: str) -> int:
    """How many errors the compiler reports for one prepared TU."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / source)],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "textbtn.cpp"
    text = cpp.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "textbtn.h"' not in new:
        raise SystemExit(
            "prepare_textbtn_td: the module no longer includes textbtn.h")
    if new != text:
        cpp.write_text(new)


def insert_stub(root: Path) -> None:
    header = root / "textbtn.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"toggle\.h"\s*\n', "", text)
    if '#include "textbtnstub.h"' not in new:
        new = new.replace(
            "#ifndef TEXTBTN_H",
            '#ifndef TEXTBTN_H\n\n#include "textbtnstub.h"', 1)
    if new != text:
        header.write_text(new)


def assert_post_state(root: Path) -> None:
    cpp = (root / "textbtn.cpp").read_text()
    header = (root / "textbtn.h").read_text()
    stub = (root / "textbtnstub.h").read_text()

    if '#include "textbtn.h"' not in cpp:
        raise SystemExit(
            "prepare_textbtn_td: textbtn.cpp does not include its header")
    if "function.h" in cpp:
        raise SystemExit("prepare_textbtn_td: the umbrella is still included")
    if "toggle.h" in header:
        raise SystemExit(
            "prepare_textbtn_td: the shipped toggle.h is still included")
    guard = header.index("#ifndef TEXTBTN_H")
    stub_include = header.index('#include "textbtnstub.h"')
    define = header.index("#define TEXTBTN_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_textbtn_td: textbtnstub.h is not inserted after the guard")
    if "class TextButtonClass : public ToggleClass" not in header:
        raise SystemExit("prepare_textbtn_td: the shipped base changed")
    for field in ("unsigned IsBlackBorder:1;", "char const * String;",
                  "TextPrintType PrintFlags;"):
        if field not in header:
            raise SystemExit("prepare_textbtn_td: %r did not survive" % field)

    live = strip_comments(cpp)
    for member, count in MEMBERS:
        seen = live.count(member)
        if seen != count:
            raise SystemExit(
                "prepare_textbtn_td: %s appears %d times, expected %d"
                % (member, seen, count))
    for name in SOURCE_CLOSURE:
        if name not in live:
            raise SystemExit(
                "prepare_textbtn_td: the source no longer reaches %r" % name)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit(
                "prepare_textbtn_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_textbtn_td: the umbrella name %s leaked into the stub"
                % name)

    for source in ("textbtn.cpp", "textbtnstub.cpp"):
        errors = compile_errors(root, source)
        if errors:
            raise SystemExit(
                "prepare_textbtn_td: %s still has %d compile errors"
                % (source, errors))


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_textbtn_td: %s is not a directory" % root,
              file=sys.stderr)
        return 1
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_textbtn_td: %s is prepared (0 compile errors, 2 TUs)"
          % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
