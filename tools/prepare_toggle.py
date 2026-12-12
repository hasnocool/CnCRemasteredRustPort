#!/usr/bin/env python3
"""Normalise the ``toggle`` extraction for cpp2rust.

``REDALERT/TOGGLE.CPP`` is ``ToggleClass``: the Windows-style toggle button.
Its 55 own live lines are the constructor, ``Turn_On``, ``Turn_Off`` and the
overridden ``Action``. It includes ``function.h``, the umbrella that pulls in
the whole object model.

The closure those live lines actually reach is small:

* ``ControlClass`` -- the base, whose constructor is the initialiser and whose
  ``Action``/``Sticky_Process``/``Flag_To_Redraw`` routines are called from the
  live bodies. ``ControlClass`` derives ``GadgetClass``; the reached
  ``GadgetClass`` members are flattened into the stub by ``togglestub.h``.
* ``KeyNumType`` -- ``KEY.H:534``'s enum, narrowed to ``KN_NONE``/``KN_BUTTON``.
* ``LEFTPRESS``/``LEFTRELEASE`` -- ``GADGET.H:102-107``'s flags.
* ``Get_Mouse_X``/``Get_Mouse_Y`` -- ``WIN32LIB/MOUSE.H:120-121``'s accessors,
  declared so the harness can record the cursor.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` in ``toggle.cpp`` at ``toggle.h``.
2. Replaces ``#include "control.h"`` in ``toggle.h`` with ``togglestub.h``.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts every member of the module survived, that the stub carries exactly
   the closure, and that no umbrella header leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "toggle"

# The four definitions the shipped unit owns.
MEMBERS = ("ToggleClass::ToggleClass", "ToggleClass::Turn_On",
           "ToggleClass::Turn_Off", "ToggleClass::Action")

# The stub's exact closure.
STUB_REQUIRED = (
    "enum KeyNumType {",
    "KN_NONE = 0",
    "KN_BUTTON = 0x8000",
    "LEFTPRESS = 0x0001",
    "LEFTRELEASE = 0x0004",
    "class ControlClass {",
    "ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);",
    "int Action(unsigned flags, KeyNumType &key);",
    "void Sticky_Process(unsigned flags);",
    "void Flag_To_Redraw(void);",
    "static ControlClass *StuckOn;",
    "int Get_Mouse_X(void);",
    "int Get_Mouse_Y(void);",
)

# Nothing from the umbrella may survive.
UMBRELLA_HEADERS = ("function.h", "control.h", "gadget.h", "link.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "toggle.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "toggle.cpp"
    text = cpp.read_text()
    routed = re.sub(r'#include\s+"function\.h"', '#include "toggle.h"', text)
    routed = re.sub(r'#include\s+"toggle\.h"\n#include\s+"toggle\.h"',
                    '#include "toggle.h"', routed)
    if routed != text:
        cpp.write_text(routed)


def route_stub(root: Path) -> None:
    header = root / "toggle.h"
    text = header.read_text()
    if '#include "control.h"' in text:
        header.write_text(text.replace('#include "control.h"',
                                       '#include "togglestub.h"'))


def assert_post_state(root: Path) -> None:
    cpp = (root / "toggle.cpp").read_text()
    header = (root / "toggle.h").read_text()
    stub = (root / "togglestub.h").read_text()

    if not re.search(r'#include\s+"toggle\.h"', cpp):
        raise SystemExit("prepare_toggle: toggle.cpp does not include its header")
    if '#include "togglestub.h"' not in header:
        raise SystemExit("prepare_toggle: toggle.h does not include the stub")
    for name in UMBRELLA_HEADERS:
        pattern = r'#include\s+"%s"' % re.escape(name)
        if re.search(pattern, cpp + header):
            raise SystemExit("prepare_toggle: the umbrella include %s survived" % name)
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_toggle: %s did not survive" % member)
    if "virtual int Action(unsigned flags, KeyNumType &key);" not in header:
        raise SystemExit("prepare_toggle: the Action override did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_toggle: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    if re.search(r"\bGadgetClass\b", stripped):
        raise SystemExit(
            "prepare_toggle: GadgetClass was not flattened into ControlClass")
    if re.search(r"\bLinkClass\b", stripped):
        raise SystemExit("prepare_toggle: the LinkClass umbrella name leaked")

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_toggle: the extraction still has %d compile errors" % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    route_stub(root)
    assert_post_state(root)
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
            "prepare_toggle: expected one ok ToggleClass bitfield entry, "
            "got %d" % len(ok))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("prepare_toggle: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
