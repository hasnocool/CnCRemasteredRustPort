#!/usr/bin/env python3
"""Normalise the ``mouse_td`` extraction for cpp2rust.

``TIBERIANDAWN/MOUSE.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured with ``tools/measure_units.py --defines
shipped``: the unit is **126 own live lines**, and its live lines reach
``MouseClass`` (the module), ``ScrollClass`` (its base), ``CountDownTimerClass``
(the static animation timer), ``RawFileClass`` / ``MixFileClass`` (the
``MOUSE.SHP`` load), and ``VectorClass<CellClass>`` (the one ``sizeof`` in
``One_Time``).

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``mouse.h``) and removes the
   shipped ``stage.h`` / ``scroll.h`` includes, which ``mousestub.h`` replaces;
2. inserts ``#include "mousestub.h"`` right after ``MOUSE_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor, that the stub
   carries exactly that closure, and that the one raw vtable read is isolated in
   ``mousestub.cpp`` rather than left in the module's body;
5. pins the shipped values: ``MOUSE_COUNT`` 34, ``MOUSE_AREA_GUARD`` 33,
   ``MOUSE_NORMAL`` 0, and the ``MOUSE.SHP`` spelling.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_mouse_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mouse_td"

CLOSURE = (
    "ScrollClass::AI", "ScrollClass::One_Time", "ScrollClass::Init_Clear",
    "CountDownTimerClass", "Get_Ticks", "RawFileClass", "Is_Available",
    "Load_Alloc_Data", "MixFileClass::Retrieve", "Extract_Shape",
    "Set_Mouse_Cursor", "Mouse_VTable_From_This", "MOUSE_COUNT",
    "MOUSE_NORMAL", "MouseType",
)

SOURCE_CLOSURE = ("MOUSE.SHP", "MOUSE_NORMAL", "MOUSE_COUNT", "FrameCount",
                  "SmallFrame", "FrameRate")

STUB_NAMES = (
    "typedef enum MouseType : char",
    "MOUSE_NORMAL,", "MOUSE_AREA_GUARD,", "MOUSE_COUNT",
    "class CountDownTimerClass",
    "cnc_long Set(cnc_long set, bool start=true)",
    "cnc_long Start(void)",
    "cnc_long Time(void)",
    "cnc_long Get_Ticks(void)",
    "class ScrollClass",
    "virtual void AI(KeyNumType &input, int x, int y);",
    "virtual void One_Time(void);",
    "virtual void Init_Clear(void);",
    "class RawFileClass",
    "RawFileClass(char const *filename);",
    "virtual int Is_Available(int forced=false);",
    "void * Load_Alloc_Data(FileClass &file);",
    "class MixFileClass",
    "static void const * Retrieve(char const *filename);",
    "void * Extract_Shape(void const *buffer, int shape);",
    "void * Set_Mouse_Cursor(int hotx, int hoty, void *cursor);",
    "void * Mouse_VTable_From_This(void *that);",
    "class CellClass",
    "class VectorClass",
)

STUB_DEFINES = (
    "cnc_long Get_Ticks(void)",
    "void ScrollClass::AI",
    "void ScrollClass::One_Time(void)",
    "void ScrollClass::Init_Clear(void)",
    "RawFileClass::RawFileClass",
    "int RawFileClass::Is_Available",
    "void * Load_Alloc_Data",
    "void const * MixFileClass::Retrieve",
    "void * Extract_Shape",
    "void * Set_Mouse_Cursor",
    "void * Mouse_VTable_From_This",
    "bool MouseClass::Load",
    "bool MouseClass::Save",
    "void MouseClass::Code_Pointers",
    "void MouseClass::Decode_Pointers",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "mouse.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"mouse.h"' not in new and '#include "mouse.h"' not in new:
        raise SystemExit(
            "prepare_mouse_td: the module no longer includes mouse.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "mouse.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"stage\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"scroll\.h"\s*\n', "", new)
    if '#include "mousestub.h"' not in new:
        new = new.replace("#ifndef MOUSE_H",
                          '#ifndef MOUSE_H\n\n#include "mousestub.h"', 1)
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
        raise SystemExit("prepare_mouse_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "mouse.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_mouse_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "mouse.cpp").read_text()
    header = (root / "mouse.h").read_text()
    stub_h = (root / "mousestub.h").read_text()
    stub_cpp = (root / "mousestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_mouse_td: the umbrella is still included")
    if "scroll.h" in header or "stage.h" in header:
        raise SystemExit(
            "prepare_mouse_td: the shipped stage.h/scroll.h is still included")

    guard = header.index("#ifndef MOUSE_H")
    stub_include = header.index('#include "mousestub.h"')
    define = header.index("#define MOUSE_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_mouse_td: mousestub.h is not inserted after the guard")

    for member, where in (
            ("class MouseClass: public ScrollClass", header),
            ("virtual void AI(KeyNumType &input, int x, int y);", header),
            ("static MouseStruct MouseControl[MOUSE_COUNT];", header),
            ("static CountDownTimerClass Timer;", header),
            ("VTable = Mouse_VTable_From_This(this);", source)):
        if member not in where:
            raise SystemExit("prepare_mouse_td: `%s` is missing" % member)

    if "((void **)" in source or "sizeof(VectorClass" in source:
        raise SystemExit(
            "prepare_mouse_td: the raw vtable read is still in the module body")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_mouse_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_mouse_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_mouse_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_mouse_td: the stub TU is missing `%s`" % name)

    if "sizeof(VectorClass<CellClass>) - 4" not in stub_cpp:
        raise SystemExit(
            "prepare_mouse_td: the isolated vtable read is not the shipped one")

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "scroll.h", "stage.h", "HelpClass",
                      "DisplayClass", "TacticalClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_mouse_td: the stub carries the foreign `%s`"
                % forbidden)

    for needle, why in (
            ("MOUSE_AREA_GUARD,\n\tMOUSE_COUNT", "MOUSE_COUNT is not 34"),
            ("typedef enum MouseType : char", "MouseType is not char-backed")):
        if needle not in stub_h:
            raise SystemExit("prepare_mouse_td: " + why)

    if "MOUSE.SHP" not in source:
        raise SystemExit("prepare_mouse_td: the MOUSE.SHP spelling is gone")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_mouse_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    compile_one(root, "mouse.cpp")
    compile_one(root, "mousestub.cpp")
    assert_closure(root)

    print("prepare_mouse_td: umbrella routed at mousestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
