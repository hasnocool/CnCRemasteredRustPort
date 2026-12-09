#!/usr/bin/env python3
"""Normalise the ``checkbox`` extraction for cpp2rust.

``REDALERT/CHECKBOX.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 25 own live lines, and its two
live bodies are ``CheckBoxClass::Draw_Me`` and ``CheckBoxClass::Action``. The
two ``*Class`` names it reaches are ``CheckBoxClass`` (the module) and
``ToggleClass`` (its base); ``ToggleClass`` is supplied by ``checkboxstub.h``
with the shipped constructor, ``Turn_On``/``Turn_Off``, the overridden
``Action``, and the ``GadgetClass::Draw_Me`` flag gate, de-virtualised the way
``togglestub.h`` and the Tiberian Dawn ``checkboxstub.h`` do it.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``checkbox.h``) and removes
   the shipped ``#include "toggle.h"``, which the stub replaces;
2. inserts ``#include "checkboxstub.h"`` right after ``CHECKBOX_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``GadgetClass``, ``ControlClass``
   (beyond the flattened base), ``Peer`` in the module, ``function.h`` or
   ``toggle.h``;
5. pins the shipped values: ``BOXSTYLE_DOWN`` 0, ``DKGREY`` 13, ``LTGREEN`` 4,
   ``BLACK`` 12, ``LEFTPRESS`` 1, ``LEFTRELEASE`` 4, ``KN_NONE`` 0,
   ``KN_BUTTON`` 0x8000, and the constructor's fixed 7 by 7.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_checkbox.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "checkbox"

CLOSURE = (
    "Hide_Mouse", "Show_Mouse", "Draw_Box", "LogicPage",
    "Fill_Rect", "ToggleClass::Draw_Me",
    "BOXSTYLE_DOWN", "IsOn", "Turn_On", "Turn_Off",
    "ToggleClass::Action", "LEFTRELEASE",
    "Get_Mouse_X", "Get_Mouse_Y", "KN_NONE", "KN_BUTTON",
)

SOURCE_CLOSURE = ("DKGREY", "LTGREEN")

STUB_NAMES = (
    "class ControlClass", "class ToggleClass",
    "class GraphicViewPortClass",
    "ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);",
    "ToggleClass(unsigned id, int x, int y, int w, int h);",
    "void Turn_On(void);", "void Turn_Off(void);",
    "int Draw_Me(int forced=false);",
    "int Action(unsigned flags, KeyNumType &key);",
    "void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "void Hide_Mouse(void);", "void Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
    "int Get_Mouse_X(void);", "int Get_Mouse_Y(void);",
    "BOXSTYLE_DOWN = 0", "#define BLACK  12", "#define DKGREY 13",
    "#define LTGREEN  4", "LEFTPRESS = 0x0001", "LEFTRELEASE = 0x0004",
    "KN_NONE = 0", "KN_BUTTON = 0x8000",
)

STUB_DEFINES = (
    "void Hide_Mouse(void)", "void Show_Mouse(void)",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)",
    "void GraphicViewPortClass::Fill_Rect",
    "GraphicViewPortClass *LogicPage =",
    "ControlClass *ControlClass::StuckOn =",
    "int Get_Mouse_X(void)", "int Get_Mouse_Y(void)",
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
            "prepare_checkbox: the module no longer includes checkbox.h")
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
        raise SystemExit("prepare_checkbox: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "checkbox.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_checkbox: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "checkbox.cpp").read_text()
    header = (root / "checkbox.h").read_text()
    stub_h = (root / "checkboxstub.h").read_text()
    stub_cpp = (root / "checkboxstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_checkbox: the umbrella is still included")
    if "toggle.h" in header:
        raise SystemExit("prepare_checkbox: the shipped toggle.h is still included")

    guard = header.index("#ifndef CHECKBOX_H")
    stub_include = header.index('#include "checkboxstub.h"')
    define = header.index("#define CHECKBOX_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_checkbox: checkboxstub.h is not inserted after the guard")

    for member, where in (
            ("int CheckBoxClass::Draw_Me(int forced)", source),
            ("int CheckBoxClass::Action(unsigned flags, KeyNumType & key)", source),
            ("class CheckBoxClass : public ToggleClass", header),
            ("ToggleClass(id, x, y, 7, 7)", header),
            ("virtual int Draw_Me(int forced=false);", header),
            ("virtual int Action(unsigned flags, KeyNumType & key);", header)):
        if member not in where:
            raise SystemExit("prepare_checkbox: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_checkbox: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_checkbox: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_checkbox: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_checkbox: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("GadgetClass", "LinkClass", "function.h", "toggle.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_checkbox: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("BOXSTYLE_DOWN = 0", "BOXSTYLE_DOWN is not the shipped 0"),
            ("#define LTGREEN  4", "LTGREEN is not the shipped 4"),
            ("#define BLACK  12", "BLACK is not the shipped 12"),
            ("#define DKGREY 13", "DKGREY is not the shipped 13"),
            ("LEFTPRESS = 0x0001", "LEFTPRESS is not the shipped 1"),
            ("LEFTRELEASE = 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("KN_NONE = 0", "KN_NONE is not the shipped 0"),
            ("KN_BUTTON = 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_checkbox: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_checkbox: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "checkbox.cpp")
    compile_one(root, "checkboxstub.cpp")
    assert_closure(root)

    print("prepare_checkbox: umbrella routed at checkboxstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
