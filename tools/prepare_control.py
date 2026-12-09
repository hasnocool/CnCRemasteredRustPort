#!/usr/bin/env python3
"""Normalise the ``control`` extraction for cpp2rust.

``REDALERT/CONTROL.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 41 own live lines -- the normal and
copy constructors, ``Action``, ``Make_Peer``, ``Get_ID`` and ``Draw_Me`` -- and
the two ``*Class`` names it reaches are ``ControlClass`` (the module) and its
base ``GadgetClass``; ``GadgetClass`` is supplied by ``controlstub.h`` with the
shipped constructors, ``Action``, ``Draw_Me`` and ``Sticky_Process``,
de-virtualised the way ``checkboxstub.h`` does the sibling checkbox.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``control.h``) and removes
   the shipped ``#include "gadget.h"``, which the stub replaces;
2. inserts ``#include "controlstub.h"`` right after ``CONTROL_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``gadget.h`` or
   ``LinkClass``;
5. pins the shipped values: ``KN_NONE`` 0, ``KN_BUTTON`` 0x8000, the three
   ``FlagEnum`` bits, and the default ``LEFTPRESS|RIGHTPRESS`` flag pair.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_control.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "control"

CLOSURE = (
    "ControlClass", "GadgetClass", "Make_Peer", "Get_ID", "Draw_Me",
    "Peer_To_Peer", "Peer", "ID", "StuckOn", "NoInitClass",
    "KN_BUTTON", "KN_NONE",
)

# The flag bits expand at the use site, so they survive only in the header's
# default argument spelling, not in the preprocessed identifiers.
HEADER_CLOSURE = ("LEFTPRESS|RIGHTPRESS",)

SOURCE_CLOSURE = (
    "ControlClass::ControlClass(unsigned id, int x, int y",
    "ControlClass::ControlClass(ControlClass const & control)",
    "int ControlClass::Action(unsigned flags, KeyNumType & key)",
    "void ControlClass::Make_Peer(GadgetClass & gadget)",
    "unsigned ControlClass::Get_ID(void) const",
    "int ControlClass::Draw_Me(int forced)",
)

STUB_NAMES = (
    "typedef enum KeyNumType {",
    "KN_NONE   = 0", "KN_BUTTON = 0x8000",
    "#define LEFTPRESS   0x0001", "#define LEFTRELEASE 0x0004",
    "#define RIGHTPRESS  0x0010",
    "struct NoInitClass {",
    "class GadgetClass {",
    "GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);",
    "GadgetClass(GadgetClass const & gadget);",
    "virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);",
    "virtual unsigned Get_ID(void) const {return 0;};",
    "virtual int Draw_Me(int forced=false);",
    "static GadgetClass *StuckOn;",
    "void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id);",
)

STUB_INLINE = (
    "inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)",
    "inline GadgetClass::GadgetClass(GadgetClass const & gadget)",
    "inline int GadgetClass::Action(unsigned flags, KeyNumType &)",
    "inline int GadgetClass::Draw_Me(int forced)",
    "inline void GadgetClass::Sticky_Process(unsigned flags)",
)

STUB_DEFINES = (
    "void GadgetClass::Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from)",
    "GadgetClass *GadgetClass::StuckOn = 0;",
    "void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "control.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "control.h"\n', text)
    if new == text and '#include "control.h"' not in text:
        raise SystemExit(
            "prepare_control: the module no longer includes function.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "control.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"gadget\.h"\s*\n', "", text)
    if new == text and '"gadget.h"' in re.sub(r'#include\s+"controlstub\.h"\s*\n', "", text):
        raise SystemExit(
            "prepare_control: the header no longer includes gadget.h")
    if '#include "controlstub.h"' not in new:
        new = new.replace(
            "#ifndef CONTROL_H",
            '#ifndef CONTROL_H\n\n#include "controlstub.h"', 1)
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
        raise SystemExit("prepare_control: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "control.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_control: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "control.cpp").read_text()
    header = (root / "control.h").read_text()
    stub_h = (root / "controlstub.h").read_text()
    stub_cpp = (root / "controlstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_control: the umbrella is still included")
    if "gadget.h" in header:
        raise SystemExit("prepare_control: the shipped gadget.h is still included")
    if '#include "control.h"' not in source:
        raise SystemExit("prepare_control: the module no longer includes control.h")

    guard = header.index("#ifndef CONTROL_H")
    stub_include = header.index('#include "controlstub.h"')
    define = header.index("#define CONTROL_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_control: controlstub.h is not inserted after the guard")

    for member in SOURCE_CLOSURE:
        if member not in source:
            raise SystemExit("prepare_control: `%s` is missing" % member)
    for member in (
            "class ControlClass : public GadgetClass",
            "virtual void Make_Peer(GadgetClass & gadget);",
            "virtual int Draw_Me(int forced=false);",
            "unsigned ID;",
            "GadgetClass * Peer;"):
        if member not in header:
            raise SystemExit("prepare_control: the header lost `%s`" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_control: the closure name `%s` is no longer reached"
                % name)
    for name in HEADER_CLOSURE:
        if name not in header:
            raise SystemExit(
                "prepare_control: the header no longer spells `%s`" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_control: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_control: the stub TU is missing `%s`" % name)
    for name in STUB_INLINE:
        if name not in stub_h:
            raise SystemExit(
                "prepare_control: the stub header is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "LinkClass", "LastList",
                      "Focused", "ColorScheme", "Clicked_On", "RemapControlType"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_control: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("KN_NONE   = 0", "KN_NONE is not the shipped 0"),
            ("KN_BUTTON = 0x8000", "KN_BUTTON is not the shipped 0x8000"),
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 1"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("#define RIGHTPRESS  0x0010", "RIGHTPRESS is not the shipped 0x10")):
        if needle not in stub_h:
            raise SystemExit("prepare_control: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_control: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "control.cpp")
    compile_one(root, "controlstub.cpp")
    assert_closure(root)

    print("prepare_control: umbrella routed at controlstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
