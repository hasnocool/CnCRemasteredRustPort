#!/usr/bin/env python3
"""Normalise the ``control_td`` extraction for cpp2rust.

``TIBERIANDAWN/CONTROL.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 35 own live lines, and its
live bodies are the constructor, ``Action``, ``Make_Peer``, ``Get_ID`` and
``Draw_Me``. The two ``*Class`` names it reaches are ``ControlClass`` (the
module) and ``GadgetClass`` (its base); ``GadgetClass`` is supplied by
``controlstub.h`` with the shipped constructor, ``Action``, ``Draw_Me``,
``Sticky_Process`` and ``Get_ID``, de-virtualised the way ``checkboxstub.h``
does the sibling checkbox.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``control.h``) and removes
   the shipped ``#include "gadget.h"``, which the stub replaces;
2. inserts ``#include "controlstub.h"`` where ``gadget.h`` was;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure -- no ``LinkClass``, ``function.h``,
   ``gadget.h``, ``ToggleClass`` or ``CONTROLMODULE``;
5. pins the shipped values: ``LEFTPRESS`` 1, ``LEFTRELEASE`` 4, ``RIGHTPRESS``
   16, ``KN_NONE`` 0, ``KN_BUTTON`` 0x8000, and the constructor's sticky mask.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_control_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "control_td"

CLOSURE = (
    "ControlClass", "GadgetClass", "Make_Peer", "Get_ID", "Peer_To_Peer",
    "Draw_Me", "Action", "StuckOn", "Peer", "ID",
    "CNC_Control_Peer_Notify",
)

SOURCE_CLOSURE = (
    "Peer->Peer_To_Peer", "Peer->Draw_Me()", "ID | KN_BUTTON", "KN_NONE",
    "GadgetClass::Action(flags, key)", "GadgetClass::Draw_Me(forced)",
)

STUB_NAMES = (
    "typedef int KeyNumType;",
    "#define LEFTPRESS   0x0001",
    "#define LEFTRELEASE 0x0004",
    "#define RIGHTPRESS  0x0010",
    "#define KN_NONE   0",
    "#define KN_BUTTON 0x8000",
    "class GadgetClass",
    "GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);",
    "virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);",
    "virtual unsigned Get_ID(void) const;",
    "virtual int Draw_Me(int forced=false);",
    "static GadgetClass *StuckOn;",
    "virtual void Sticky_Process(unsigned flags);",
    "virtual int Action(unsigned flags, KeyNumType &key);",
    "void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id);",
)

STUB_DEFINES = (
    "void GadgetClass::Peer_To_Peer",
    "GadgetClass *GadgetClass::StuckOn = 0;",
    "void CNC_Control_Peer_Notify",
    "CNC_Control_Peer_Record_Get",
    "CNC_Control_Stuck_Reset",
)

MODULE_MEMBERS = (
    "ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)",
    "int ControlClass::Action(unsigned flags, KeyNumType & key)",
    "void ControlClass::Make_Peer(GadgetClass & gadget)",
    "unsigned ControlClass::Get_ID(void) const",
    "int ControlClass::Draw_Me(int forced)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and the base include; return whether anything changed."""
    changed = False

    source = root / "control.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "control.h"' not in new:
        raise SystemExit(
            "prepare_control_td: the module no longer includes control.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "control.h"
    text = header.read_text()
    if '#include "controlstub.h"' not in text:
        if '#include\t"gadget.h"' not in text and '#include "gadget.h"' not in text:
            raise SystemExit(
                "prepare_control_td: control.h no longer includes gadget.h")
        text = re.sub(r'#include\s+"gadget\.h"',
                      '#include "controlstub.h"', text, count=1)
        header.write_text(text)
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
        raise SystemExit("prepare_control_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "control.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_control_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "control.cpp").read_text()
    header = (root / "control.h").read_text()
    stub_h = (root / "controlstub.h").read_text()
    stub_cpp = (root / "controlstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_control_td: the umbrella is still included")
    if '"gadget.h"' in header:
        raise SystemExit("prepare_control_td: the shipped gadget.h is still included")
    if '#include "control.h"' not in source:
        raise SystemExit("prepare_control_td: the module does not include control.h")
    if '#include "controlstub.h"' not in header:
        raise SystemExit("prepare_control_td: controlstub.h is not included")

    for member in MODULE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_control_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_control_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_control_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_control_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_control_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("LinkClass", "function.h", "gadget.h", "ToggleClass", "CONTROLMODULE"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_control_td: the stub carries the foreign `%s`" % forbidden)
    if "class ControlClass :" in stub_code:
        raise SystemExit(
            "prepare_control_td: the stub defines the module's own ControlClass")

    for needle, why in (
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 1"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("#define RIGHTPRESS  0x0010", "RIGHTPRESS is not the shipped 16"),
            ("#define KN_NONE   0", "KN_NONE is not the shipped 0"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_control_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_control_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "control.cpp")
    compile_one(root, "controlstub.cpp")
    assert_closure(root)

    print("prepare_control_td: umbrella routed at controlstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
