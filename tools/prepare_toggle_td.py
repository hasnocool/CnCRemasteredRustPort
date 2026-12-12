#!/usr/bin/env python3
"""Normalise the ``toggle_td`` extraction for cpp2rust.

``TIBERIANDAWN/TOGGLE.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 53 own live lines -- the
constructor, ``Turn_On``, ``Turn_Off`` and the overridden ``Action`` -- and the
only classes it reaches are ``ToggleClass`` (the module) and ``ControlClass``
(its base). ``ControlClass`` is supplied by ``togglestub.h`` de-virtualised the
way ``checkboxstub.h`` does the sibling toggle: the shipped constructor,
``Flag_To_Redraw``, ``Sticky_Process``, and ``Action`` with the unreachable
``Peer`` branch reduced away and ``GadgetClass::Action`` inlined.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``toggle.h``) and replaces
   the shipped ``#include "control.h"``, which the stub replaces;
2. inserts ``#include "togglestub.h"`` where ``control.h`` was;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``GadgetClass``, ``LinkClass``,
   ``Peer``, ``function.h``, ``control.h`` or ``toggle.h``;
5. pins the shipped values: ``LEFTPRESS`` 1, ``LEFTRELEASE`` 4, ``KN_NONE`` 0,
   ``KN_BUTTON`` 0x8000, and the constructor's sticky mask 1|4.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_toggle_td.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "toggle_td"

CLOSURE = (
    "ToggleClass", "ControlClass", "Sticky_Process", "Flag_To_Redraw",
    "Get_Mouse_X", "Get_Mouse_Y", "IsPressed", "IsOn", "IsToggleType", "Action",
)

SOURCE_CLOSURE = (
    "LEFTPRESS", "LEFTRELEASE", "KN_NONE", "Get_Mouse_X()", "Get_Mouse_Y()",
)

STUB_NAMES = (
    "typedef int KeyNumType;",
    "#define LEFTPRESS   0x0001",
    "#define LEFTRELEASE 0x0004",
    "#define KN_NONE   0",
    "#define KN_BUTTON 0x8000",
    "class ControlClass",
    "ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky);",
    "virtual void Flag_To_Redraw(void);",
    "virtual void Sticky_Process(unsigned flags);",
    "virtual int Action(unsigned flags, KeyNumType &key);",
    "static ControlClass *StuckOn;",
    "int Get_Mouse_X(void);",
    "int Get_Mouse_Y(void);",
)

STUB_DEFINES = (
    "ControlClass *ControlClass::StuckOn = 0;",
    "int Get_Mouse_X(void)",
    "int Get_Mouse_Y(void)",
    "int CNC_Toggle_MouseX = 0;",
    "int CNC_Toggle_MouseY = 0;",
)

MODULE_MEMBERS = (
    "ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h)",
    "void ToggleClass::Turn_On(void)",
    "void ToggleClass::Turn_Off(void)",
    "int ToggleClass::Action(unsigned flags, KeyNumType &key)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and the base include; return whether anything changed."""
    changed = False

    source = root / "toggle.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if new == text:
        if '#include\t"toggle.h"' not in text and '#include "toggle.h"' not in text:
            raise SystemExit(
                "prepare_toggle_td: the module no longer includes toggle.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "toggle.h"
    text = header.read_text()
    if '#include "togglestub.h"' not in text:
        if '#include "control.h"' not in text:
            raise SystemExit(
                "prepare_toggle_td: toggle.h no longer includes control.h")
        text = text.replace('#include "control.h"', '#include "togglestub.h"', 1)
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
        raise SystemExit("prepare_toggle_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "toggle.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_toggle_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "toggle.cpp").read_text()
    header = (root / "toggle.h").read_text()
    stub_h = (root / "togglestub.h").read_text()
    stub_cpp = (root / "togglestub.cpp").read_text()

    for name in ("function.h", "control.h"):
        for text in (source, header):
            if ('#include "%s"' % name) in text or ('#include\t"%s"' % name) in text:
                raise SystemExit(
                    "prepare_toggle_td: the foreign `%s` is still included" % name)

    if '#include "togglestub.h"' not in header:
        raise SystemExit("prepare_toggle_td: toggle.h is not routed at the stub")
    guard = header.index("#ifndef TOGGLE_H")
    stub_include = header.index('#include "togglestub.h"')
    define = header.index("#define TOGGLE_H")
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_toggle_td: togglestub.h is inserted before the guard")
    if define < guard:
        raise SystemExit("prepare_toggle_td: the TOGGLE_H guard was disturbed")

    for member in MODULE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_toggle_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_toggle_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_toggle_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_toggle_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_toggle_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("GadgetClass", "LinkClass", "Peer",
                      "function.h", "control.h", "toggle.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_toggle_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("#define LEFTPRESS   0x0001", "LEFTPRESS is not the shipped 1"),
            ("#define LEFTRELEASE 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("#define KN_NONE   0", "KN_NONE is not the shipped 0"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000"),
            ("Flags |= LEFTPRESS|LEFTRELEASE;",
             "the constructor's sticky mask is not LEFTPRESS|LEFTRELEASE"),
            ("key = (KeyNumType)(ID | KN_BUTTON);",
             "the pseudo-key is not ID | KN_BUTTON")):
        if needle not in stub_h:
            raise SystemExit("prepare_toggle_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_toggle_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "toggle.cpp")
    compile_one(root, "togglestub.cpp")
    assert_closure(root)
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the headers
    # this extraction compiles against. ToggleClass's three 1-bit fields are
    # lowered from this manifest by the normalize pass.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    manifest = []
    for name in ("toggle.h", "togglestub.h"):
        header = root / name
        if header.exists():
            manifest += scan_bitfields.scan(header)
    ok = [e for e in manifest
          if e["struct_name"] == "ToggleClass" and e["status"] == "ok"]
    if len(ok) != 1:
        raise SystemExit(
            "prepare_toggle_td: expected one ok ToggleClass bitfield entry, "
            "got %d" % len(ok))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")

    print("prepare_toggle_td: umbrella routed at togglestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
