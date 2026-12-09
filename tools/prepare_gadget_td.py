#!/usr/bin/env python3
"""Normalise the ``gadget_td`` extraction for cpp2rust.

``TIBERIANDAWN/GADGET.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model, plus ``filepcx.h`` and ``io.h`` for the
``SCENARIO_EDITOR`` screen-shot block that is not part of this build. Measured,
the unit is **234 own live lines** and its class set is
``ControlClass``, ``GadgetClass`` and ``LinkClass``. The module owns
``GadgetClass``; ``LinkClass`` is supplied by ``gadgetstub.h`` with the shipped
``LINK.CPP`` bodies verbatim, and the input layer is a scripted source.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``gadget.h``.
2. Routes ``gadget.h``'s ``#include "link.h"`` at ``gadgetstub.h``.
3. Drops the ``filepcx.h``/``io.h`` includes: both serve only the
   ``SCENARIO_EDITOR`` block, which is not compiled.
4. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
5. Asserts the member set survived, that the stub carries exactly the closure,
   and pins the shipped key values.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "gadget_td"

# The definitions the shipped unit owns.
MEMBERS = (
    "GadgetClass::GadgetClass",
    "GadgetClass::~GadgetClass",
    "GadgetClass::Clicked_On",
    "GadgetClass::Enable",
    "GadgetClass::Disable",
    "GadgetClass::Remove",
    "GadgetClass::Get_Next",
    "GadgetClass::Get_Prev",
    "GadgetClass::Delete_List",
    "GadgetClass::Action",
    "GadgetClass::Draw_Me",
    "GadgetClass::Draw_All",
    "GadgetClass::Input",
    "GadgetClass::Extract_Gadget",
    "GadgetClass::Flag_To_Redraw",
    "GadgetClass::Sticky_Process",
    "GadgetClass::Set_Focus",
    "GadgetClass::Clear_Focus",
    "GadgetClass::Has_Focus",
    "GadgetClass::Is_List_To_Redraw",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class LinkClass {",
    "LinkClass * Get_Next(void) const;",
    "LinkClass * Get_Prev(void) const;",
    "LinkClass * Remove(void);",
    "static KeyNumType Check(void) {return",
    "static int Down(KeyNumType key) {return",
    "int Get_Mouse_X(void);",
    "int Get_Mouse_Y(void);",
    "#ifndef NULL",
    "#define KN_LMOUSE   0x1001",
    "#define KN_RMOUSE   0x1002",
    "#define KN_RLSE_BIT 0x0800",
    "#define KN_BUTTON   0x8000",
)

# Nothing from the umbrella may survive. `LinkClass` here is the stub's own
# de-virtualised base, so it is not an umbrella name.
UMBRELLA_NAMES = ("function.h", "filepcx.h", "io.h", "gadget.h_v")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "gadget.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "gadget.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include(\s+)"function\.h"', r'#include\1"gadget.h"', text)
    text = re.sub(r'#include\s*<(filepcx|io)\.h>\n?', "", text)
    cpp.write_text(text)


def read_cpp(path: Path) -> str:
    """The shipped headers carry CP437 box drawing; keep the bytes as-is."""
    data = path.read_bytes()
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError:
        return data.decode("latin-1")


def write_cpp(path: Path, text: str) -> None:
    try:
        path.write_bytes(text.encode("utf-8"))
    except UnicodeEncodeError:
        path.write_bytes(text.encode("latin-1"))


def route_base(root: Path) -> None:
    header = root / "gadget.h"
    text = read_cpp(header)
    if '#include "gadgetstub.h"' in text:
        return
    write_cpp(header, text.replace(
        '#include "link.h"', '#include "gadgetstub.h"', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "gadget.cpp").read_text()
    header = read_cpp(root / "gadget.h")
    stub = (root / "gadgetstub.h").read_text()

    if not re.search(r'#include\s+"gadget\.h"', cpp):
        raise SystemExit("prepare_gadget_td: gadget.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_gadget_td: the umbrella include survived")
    if '#include "link.h"' in header:
        raise SystemExit("prepare_gadget_td: the header still includes link.h")
    if not re.search(r'#include\s+"gadgetstub\.h"', header):
        raise SystemExit("prepare_gadget_td: the stub is not the base include")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_gadget_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_gadget_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_gadget_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_gadget_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    route_base(root)
    assert_post_state(root)
    print("prepare_gadget_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
