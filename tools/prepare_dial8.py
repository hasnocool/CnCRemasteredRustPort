#!/usr/bin/env python3
"""Normalise the ``dial8`` extraction for cpp2rust.

``REDALERT/DIAL8.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. The unit's live bodies are the constructor, ``Action``,
``Draw_Me``, ``Get_Direction`` and ``Set_Direction``. The two ``*Class`` names
it reaches are ``Dial8Class`` (the module) and ``ControlClass`` (its base);
``ControlClass`` is supplied by ``dial8stub.h`` with the shipped constructor,
``Action``, ``Draw_Me`` and the gadget members flattened in, de-virtualised the
way ``checkboxstub.h`` does the sibling checkbox. The paint goes through
``GadgetClass::Get_Color_Scheme`` and the display recorders.

What the pre-pass does:

1. routes the umbrella at the module's own header (``dial8.h``);
2. inserts ``#include "dial8stub.h"`` right after ``DIAL8_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``;
5. pins the shipped values: ``BOXSTYLE_DOWN`` 0, ``BOXSTYLE_RAISED`` 1,
   ``LEFTPRESS``/``LEFTHELD``/``LEFTRELEASE`` 1/2/4 and the button bit 0x8000.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_dial8.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dial8"

CLOSURE = (
    "Hide_Mouse", "Show_Mouse", "Draw_Box", "LogicPage",
    "Draw_Line", "ControlClass::Action", "ControlClass::Draw_Me",
    "Sticky_Process", "Flag_To_Redraw", "Get_Color_Scheme",
    "Dir_Facing", "Desired_Facing8", "Get_Mouse_X", "Get_Mouse_Y",
    "BOXSTYLE_DOWN", "BOXSTYLE_RAISED",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass",
    "class GraphicViewPortClass",
    "ControlClass(unsigned id, int x, int y, int w, int h,",
    "virtual int Draw_Me(int forced=false);",
    "virtual int Action(unsigned flags, KeyNumType &key);",
    "static RemapControlType * Get_Color_Scheme(void)",
    "void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "void Hide_Mouse(void);", "void Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
    "int Desired_Facing8(int x1, int y1, int x2, int y2);",
    "BOXSTYLE_DOWN = 0", "BOXSTYLE_RAISED = 1",
    "#define LEFTPRESS   0x0001", "#define LEFTHELD    0x0002",
    "#define LEFTRELEASE 0x0004", "#define KN_BUTTON 0x8000",
)

STUB_DEFINES = (
    "void Hide_Mouse(void)", "void Show_Mouse(void)",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)",
    "void GraphicViewPortClass::Draw_Line",
    "GraphicViewPortClass *LogicPage =",
    "RemapControlType *GadgetClass::ColorScheme =",
    "int Desired_Facing8(int x1, int y1, int x2, int y2)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "dial8.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "dial8.h"', text)
    if new == text and '#include "dial8.h"' not in text:
        raise SystemExit(
            "prepare_dial8: the module no longer includes function.h or dial8.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "dial8.h"
    text = header.read_text()
    if '#include "dial8stub.h"' not in text:
        new = text.replace(
            "#ifndef DIAL8_H",
            '#ifndef DIAL8_H\n\n#include "dial8stub.h"', 1)
        if new == text:
            raise SystemExit("prepare_dial8: DIAL8_H guard is missing")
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
        raise SystemExit("prepare_dial8: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "dial8.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_dial8: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "dial8.cpp").read_text()
    header = (root / "dial8.h").read_text()
    stub_h = (root / "dial8stub.h").read_text()
    stub_cpp = (root / "dial8stub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_dial8: the umbrella is still included")
    if '#include "dial8.h"' not in source:
        raise SystemExit("prepare_dial8: the module does not include dial8.h")

    guard = header.index("#ifndef DIAL8_H")
    stub_include = header.index('#include "dial8stub.h"')
    define = header.index("#define DIAL8_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_dial8: dial8stub.h is not inserted after the guard")

    for member, where in (
            ("int Dial8Class::Action(unsigned flags, KeyNumType &key)", source),
            ("int Dial8Class::Draw_Me(int forced)", source),
            ("DirType Dial8Class::Get_Direction(void) const", source),
            ("void Dial8Class::Set_Direction(DirType dir)", source),
            ("class Dial8Class : public ControlClass", header),
            ("virtual int Draw_Me(int forced = false);", header)):
        if member not in where:
            raise SystemExit("prepare_dial8: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_dial8: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_dial8: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_dial8: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h) + strip_comments(stub_cpp)
    for forbidden in ("function.h", "class Dial8Class", "ToggleClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_dial8: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("BOXSTYLE_DOWN = 0", "BOXSTYLE_DOWN is not the shipped 0"),
            ("BOXSTYLE_RAISED = 1", "BOXSTYLE_RAISED is not the shipped 1")):
        if needle not in stub_h:
            raise SystemExit("prepare_dial8: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_dial8: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "dial8.cpp")
    compile_one(root, "dial8stub.cpp")
    assert_closure(root)

    print("prepare_dial8: umbrella routed at dial8stub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
