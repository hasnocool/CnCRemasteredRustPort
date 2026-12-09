#!/usr/bin/env python3
"""Normalise the ``cheklist_td`` extraction for cpp2rust.

``TIBERIANDAWN/CHEKLIST.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 35 own live lines; the two
``*Class`` names it reaches are ``CheckListClass`` (the module) and
``ListClass`` (its concrete base). ``ListClass`` derives ``ControlClass``; both
are supplied by ``chekliststub.h`` as the reached members flattened, the way
``checkboxstub.h`` does for ``ToggleClass`` and ``togglestub.h`` does for
``ControlClass``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``cheklist.h``), which
   includes ``chekliststub.h`` right after its guard, and removes the shipped
   ``#include "list.h"``;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``ShapeButtonClass``,
   ``SliderClass``, ``GadgetClass``, ``Peer``, ``function.h`` or ``list.h``;
4. pins the shipped values: ``CHECK_CHAR`` ``'\\3'``, ``UNCHECK_CHAR`` ``' '``,
   ``LEFTPRESS`` 0x0001, ``LEFTRELEASE`` 0x0004, ``KEYBOARD`` 0x0100,
   ``KN_UP`` 0x1026, ``KN_DOWN`` 0x1028, ``KN_BUTTON`` 0x8000.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_cheklist_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "cheklist_td"

CLOSURE = (
    "CheckListClass", "ListClass", "ControlClass", "SelectedIndex", "IsReadOnly",
    "CHECK_CHAR", "UNCHECK_CHAR", "LEFTPRESS", "KN_UP", "KN_DOWN",
    "Get_Mouse_Y", "CNC_ChekList_LineHeight", "Bound", "LineHeight",
)

SOURCE_CLOSURE = (
    "ListClass (id, x, y, w, h, flags, up, down)",
    "IsReadOnly = false",
    "List[index]", "ListClass::Action(flags, key)",
    "if (IsReadOnly)", "flags & LEFTPRESS", "Is_Checked(SelectedIndex)",
    "Check_Item(SelectedIndex,0)", "Check_Item(SelectedIndex,1)",
)

STUB_NAMES = (
    "class DynamicVectorClass", "class ControlClass",
    "class ListClass : public ControlClass",
    "LEFTPRESS = 0x0001", "LEFTRELEASE = 0x0004", "KEYBOARD = 0x0100",
    "KN_NONE = 0", "KN_UP = 0x1026", "KN_DOWN = 0x1028",
    "KN_BUTTON = 0x8000",
    "extern int CNC_ChekList_LineHeight;",
    "int Get_Mouse_Y(void);",
    "int Bound(int original, int min, int max);",
    "LineHeight = CNC_ChekList_LineHeight;",
    "LineCount = (h-1) / LineHeight;",
)

STUB_DEFINES = (
    "int Get_Mouse_Y(void)", "int Bound(int original, int min, int max)",
    "int CNC_ChekList_LineHeight = 10;",
    "ControlClass *ControlClass::StuckOn",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "cheklist.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "cheklist.h"' not in new:
        raise SystemExit(
            "prepare_cheklist_td: the module no longer includes cheklist.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "cheklist.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"list\.h"\s*\n', "", text)
    if '#include "chekliststub.h"' not in new:
        new = new.replace(
            "#ifndef CHEKLIST_H",
            '#ifndef CHEKLIST_H\n\n#include "chekliststub.h"', 1)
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
        raise SystemExit("prepare_cheklist_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "cheklist.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_cheklist_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "cheklist.cpp").read_text()
    header = (root / "cheklist.h").read_text()
    stub_h = (root / "chekliststub.h").read_text()
    stub_cpp = (root / "chekliststub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_cheklist_td: the umbrella is still included")
    if re.search(r'#include\s+"list\.h"', header):
        raise SystemExit("prepare_cheklist_td: the shipped list.h is still included")

    guard = header.index("#ifndef CHEKLIST_H")
    stub_include = header.index('#include "chekliststub.h"')
    define = header.index("#define CHEKLIST_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_cheklist_td: chekliststub.h is not inserted after the guard")

    for member, where in (
            ("class CheckListClass : public ListClass", header),
            ("virtual int Action(unsigned flags, KeyNumType &key);", header),
            ("CHECK_CHAR = '\\3',", header),
            ("UNCHECK_CHAR = ' '", header),
            ("void Check_Item(int index, int checked);", header),
            ("int Is_Checked(int index) const;", header)):
        if member not in where:
            raise SystemExit("prepare_cheklist_td: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_cheklist_td: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_cheklist_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_cheklist_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_cheklist_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in (
            "ShapeButtonClass", "SliderClass", "GadgetClass", "Peer",
            "function.h", '#include "list.h"'):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_cheklist_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cheklist_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "cheklist.cpp")
    compile_one(root, "chekliststub.cpp")
    assert_closure(root)

    print("prepare_cheklist_td: umbrella routed at chekliststub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
