#!/usr/bin/env python3
"""Normalise the ``checkbox_td`` extraction for cpp2rust.

``TIBERIANDAWN/CHECKBOX.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 15 own live lines, and the only
live body is ``CheckBoxClass::Draw_Me``. The two ``*Class`` names it reaches are
``CheckBoxClass`` (the module) and ``ToggleClass`` (its base); ``ToggleClass`` is
supplied by ``checkboxstub.h`` with the shipped constructor and the
``GadgetClass::Draw_Me`` flag gate, de-virtualised the way ``txtlabelstub.h``
does the sibling label.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``checkbox.h``) and removes
   the shipped ``#include "toggle.h"``, which the stub replaces;
2. inserts ``#include "checkboxstub.h"`` right after ``CHECKBOX_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``GadgetClass``, ``ControlClass``,
   ``Peer``, ``function.h`` or ``toggle.h``;
5. pins the shipped values: ``BOXSTYLE_GREEN_DOWN`` 6, ``DKGREY`` 13, ``BLACK``
   12, and the constructor's fixed 7 by 7.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_checkbox_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "checkbox_td"

CLOSURE = (
    "Hide_Mouse", "Show_Mouse", "Draw_Box", "LogicPage",
    "Fill_Rect", "Draw_Line", "ToggleClass::Draw_Me",
    "BOXSTYLE_GREEN_DOWN", "IsOn",
)

SOURCE_CLOSURE = ("DKGREY", "BLACK")

STUB_NAMES = (
    "class ToggleClass", "class GraphicViewPortClass",
    "ToggleClass(unsigned id, int x, int y, int w, int h);",
    "virtual int Draw_Me(int forced=false);",
    "void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "void Hide_Mouse(void);", "void Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
    "BOXSTYLE_GREEN_DOWN = 6", "#define BLACK  12", "#define DKGREY 13",
)

STUB_DEFINES = (
    "void Hide_Mouse(void)", "void Show_Mouse(void)",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)",
    "void GraphicViewPortClass::Fill_Rect",
    "void GraphicViewPortClass::Draw_Line",
    "GraphicViewPortClass *LogicPage =",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "checkbox.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"checkbox.h"' not in new and '#include "checkbox.h"' not in new:
        raise SystemExit(
            "prepare_checkbox_td: the module no longer includes checkbox.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "checkbox.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"toggle\.h"\s*\n', "", text)
    if '#include "checkboxstub.h"' not in new:
        new = new.replace(
            "#ifndef CHECKBOX_H",
            '#ifndef CHECKBOX_H\n\n#include "checkboxstub.h"', 1)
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
        raise SystemExit("prepare_checkbox_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "checkbox.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_checkbox_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "checkbox.cpp").read_text()
    header = (root / "checkbox.h").read_text()
    stub_h = (root / "checkboxstub.h").read_text()
    stub_cpp = (root / "checkboxstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_checkbox_td: the umbrella is still included")
    if "toggle.h" in header:
        raise SystemExit("prepare_checkbox_td: the shipped toggle.h is still included")

    guard = header.index("#ifndef CHECKBOX_H")
    stub_include = header.index('#include "checkboxstub.h"')
    define = header.index("#define CHECKBOX_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_checkbox_td: checkboxstub.h is not inserted after the guard")

    for member, where in (
            ("int CheckBoxClass::Draw_Me(int forced)", source),
            ("class CheckBoxClass : public ToggleClass", header),
            ("ToggleClass(id, x, y, 7, 7)", header),
            ("virtual int Draw_Me(int forced=false);", header)):
        if member not in where:
            raise SystemExit("prepare_checkbox_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_checkbox_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_checkbox_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_checkbox_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_checkbox_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("GadgetClass", "ControlClass", "Peer", "function.h", "toggle.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_checkbox_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("BOXSTYLE_GREEN_DOWN = 6", "BOXSTYLE_GREEN_DOWN is not the shipped 6"),
            ("#define BLACK  12", "BLACK is not the shipped 12"),
            ("#define DKGREY 13", "DKGREY is not the shipped 13")):
        if needle not in stub_h:
            raise SystemExit("prepare_checkbox_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_checkbox_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "checkbox.cpp")
    compile_one(root, "checkboxstub.cpp")
    assert_closure(root)

    print("prepare_checkbox_td: umbrella routed at checkboxstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
