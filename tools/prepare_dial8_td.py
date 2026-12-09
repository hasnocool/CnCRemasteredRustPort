#!/usr/bin/env python3
"""Normalise the ``dial8_td`` extraction for cpp2rust.

``TIBERIANDAWN/DIAL8.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 98 own live lines, and its live
bodies are the constructor, ``Action``, ``Draw_Me``, ``Get_Direction`` and
``Set_Direction``. The two ``*Class`` names it reaches are ``Dial8Class`` (the
module) and ``ControlClass`` (its base); the base's reached ``GadgetClass``
members are flattened into ``dial8stub.h``.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` at the module's own header (``dial8.h``);
2. inserts ``#include "dial8stub.h"`` right after ``DIAL8_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives and that the stub carries
   exactly the closure -- no ``LinkClass``/``GadgetClass`` umbrella leak;
5. pins the shipped values: ``LEFTPRESS`` 1, ``LEFTHELD`` 2, ``LEFTRELEASE`` 4,
   ``KN_NONE`` 0, ``KN_BUTTON`` 0x8000, ``BOXSTYLE_GREEN_DOWN`` 6,
   ``BOXSTYLE_GREEN_RAISED`` 7, ``CC_GREEN_SHADOW`` 140, ``CC_LIGHT_GREEN`` 159,
   and the constructor's sticky mask.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_dial8_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dial8_td"

CLOSURE = (
    "Dial8Class", "ControlClass", "Dial8Class::Action", "Dial8Class::Draw_Me",
    "Get_Direction", "Set_Direction", "FaceX", "FaceY", "FacePoint", "FaceLine",
    "Direction", "Facing", "OldFacing", "Desired_Facing8", "Get_Mouse_X",
    "Get_Mouse_Y", "Draw_Box", "Draw_Line", "Hide_Mouse", "Show_Mouse",
    "Sticky_Process", "Flag_To_Redraw", "Peer_To_Peer",
)

SOURCE_CLOSURE = (
    "ControlClass(id, x, y, w, h, LEFTPRESS | LEFTHELD | LEFTRELEASE, true)",
    "Dial8Class::Dial8Class(int id, int x, int y, int w, int h, DirType dir)",
    "int Dial8Class::Action(unsigned flags, KeyNumType &key)",
    "int Dial8Class::Draw_Me(int forced)",
    "DirType Dial8Class::Get_Direction(void) const",
    "void Dial8Class::Set_Direction(DirType dir)",
    "FacePoint[0][0] = FaceX;",
    "FaceLine[0][0] = FaceX;",
    "Desired_Facing8(FaceX, FaceY, Get_Mouse_X(), Get_Mouse_Y())",
)

STUB_NAMES = (
    "enum FacingType : char", "enum DirType : unsigned char",
    "typedef int KeyNumType;",
    "#define LEFTPRESS   0x0001", "#define LEFTHELD    0x0002",
    "#define LEFTRELEASE 0x0004", "#define KN_NONE   0",
    "#define KN_BUTTON 0x8000",
    "BOXSTYLE_GREEN_DOWN = 6", "BOXSTYLE_GREEN_RAISED = 7",
    "#define CC_GREEN_SHADOW 140", "#define CC_LIGHT_GREEN  159",
    "class GraphicViewPortClass",
    "void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "extern GraphicViewPortClass SeenBuff;",
    "void Hide_Mouse(void);", "void Show_Mouse(void);",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);",
    "int Desired_Facing8(int x1, int y1, int x2, int y2);",
    "inline FacingType Dir_Facing(DirType facing)",
    "class ControlClass",
    "static ControlClass *StuckOn;",
    "virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);",
    "virtual int Draw_Me(int forced=false);",
    "virtual void Flag_To_Redraw(void);",
    "virtual void Sticky_Process(unsigned flags);",
    "virtual int Action(unsigned flags, KeyNumType &key);",
)

STUB_DEFINES = (
    "void ControlClass::Peer_To_Peer",
    "ControlClass *ControlClass::StuckOn = 0;",
    "void Hide_Mouse(void)", "void Show_Mouse(void)",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)",
    "void GraphicViewPortClass::Draw_Line",
    "int Desired_Facing8(int x1, int y1, int x2, int y2)",
    "int Get_Mouse_X(void)", "int Get_Mouse_Y(void)",
    "GraphicViewPortClass *LogicPage =",
)

# Names from the umbrella that must not leak into the closure.
FOREIGN = ("LinkClass", "DataClass", "function.h", "gadget.h", "control.h")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "dial8.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"', '#include "dial8.h"')
    if '#include "dial8.h"' not in new:
        raise SystemExit("prepare_dial8_td: the module no longer includes dial8.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "dial8.h"
    text = header.read_text()
    if '#include "dial8stub.h"' not in text:
        if "#ifndef DIAL8_H" not in text:
            raise SystemExit("prepare_dial8_td: the DIAL8_H guard is missing")
        new = text.replace(
            "#ifndef DIAL8_H",
            '#ifndef DIAL8_H\n#include "dial8stub.h"', 1)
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
        raise SystemExit("prepare_dial8_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip().splitlines()[-1:]))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "dial8.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_dial8_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "dial8.cpp").read_text()
    header = (root / "dial8.h").read_text()
    stub_h = (root / "dial8stub.h").read_text()
    stub_cpp = (root / "dial8stub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_dial8_td: the umbrella is still included")

    guard = header.index("#ifndef DIAL8_H")
    stub_include = header.index('#include "dial8stub.h"')
    define = header.index("#define DIAL8_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_dial8_td: dial8stub.h is not inserted after the guard")

    for member in SOURCE_CLOSURE:
        if member not in source:
            raise SystemExit(
                "prepare_dial8_td: the shipped spelling `%s` is missing" % member)
    if "class Dial8Class : public ControlClass" not in header:
        raise SystemExit("prepare_dial8_td: Dial8Class no longer derives ControlClass")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_dial8_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_dial8_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_dial8_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in FOREIGN:
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_dial8_td: the umbrella name %s leaked into the stub"
                % forbidden)

    for needle, why in (
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not 1"),
            ("#define LEFTHELD    0x0002", "LEFTHELD is not 2"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not 4"),
            ("#define KN_NONE   0", "KN_NONE is not 0"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not 0x8000"),
            ("BOXSTYLE_GREEN_DOWN = 6", "BOXSTYLE_GREEN_DOWN is not 6"),
            ("BOXSTYLE_GREEN_RAISED = 7", "BOXSTYLE_GREEN_RAISED is not 7"),
            ("#define CC_GREEN_SHADOW 140", "CC_GREEN_SHADOW is not 140"),
            ("#define CC_LIGHT_GREEN  159", "CC_LIGHT_GREEN is not 159")):
        if needle not in stub_h:
            raise SystemExit("prepare_dial8_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_dial8_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "dial8.cpp")
    compile_one(root, "dial8stub.cpp")
    assert_closure(root)

    print("prepare_dial8_td: umbrella routed at dial8stub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
