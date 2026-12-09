#!/usr/bin/env python3
"""Normalise the ``confdlg_td`` extraction for cpp2rust.

``TIBERIANDAWN/CONFDLG.CPP`` is ``ConfirmationClass::Process``: 124 own live
lines whose live body is:

  ConfirmationClass::Process(int)  -> return Process(Text_String(text));
  ConfirmationClass::Process(const char*) -- full confirmation dialog:
    Format_Window_String, Dialog_Box/Draw_Caption, TextButtonClass buttons via Add_Tail,
    a KN_LEFT/KN_RIGHT/KN_ESC/KN_RETURN switch, and a scripted Input loop.

The closure those live lines reach is the gadget list and the window layer;
``cpp/extracted/confdlg_td/confdlgstub.h`` supplies both, de-virtualised:

* ``GadgetClass`` with ``LinkClass`` flattened into it and the shipped
  ``Draw_All``/``Draw_Me`` bodies;
* ``ControlClass``, ``TextButtonClass`` with the Tiberian Dawn constructor bodies;
* ``AllSurfaces.SurfacesRestored`` and the viewport's ``Get_Width``/
  ``Get_Height``;
* a scripted key source in place of the game input loop;
* the window layer, the fixed font metrics and the text lookup, declared so
  the differential harness can record them.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``confdlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard (K1).
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts the member survived, that the stub carries exactly the closure,
   and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "confdlg_td"

# The one definition the shipped unit owns.
MEMBERS = ("ConfirmationClass::Process",)

# The stub's exact closure.
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "struct SurfaceMonitorClass {",
    "extern SurfaceMonitorClass AllSurfaces;",
    "int Get_Width(void)",
    "int Get_Height(void)",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "#define WINDOW_EDITOR 5",
    "BOXSTYLE_GREEN_BORDER = 11",
    "#define KN_BUTTON 0x8000",
    "#define KN_RETURN 0x100D",
    "#define KN_ESC    0x101B",
    "#define TPF_6PT_GRAD 0x0006",
    "#define TXT_NONE               0",
    "#define TXT_YES                1",
    "#define TXT_NO                 2",
    "#define TXT_CONFIRMATION       217",
)

# Nothing from the umbrella may survive. GadgetClass, ControlClass and
# TextButtonClass are the de-virtualised closure the stub owns, so they are
# NOT umbrella names here (unlike the Red Alert extraction).
UMBRELLA_NAMES = ("LinkClass", "ListClass", "function.h",
                  "gadget.h", "CCFileClass", "GamePalette",
                  "MouseQ")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "confdlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "confdlg.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        cpp.write_text(re.sub(r'#include(\s+)"function\.h"',
                              r'#include\1"confdlg.h"', text))


def insert_stub(root: Path) -> None:
    header = root / "confdlg.h"
    text = header.read_text()
    if '#include "confdlgstub.h"' in text:
        return
    guard = "#ifndef CONFDLG_H\n#define CONFDLG_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef CONFDLG_H\n#include "confdlgstub.h"\n#define CONFDLG_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "confdlg.cpp").read_text()
    header = (root / "confdlg.h").read_text()
    stub = (root / "confdlgstub.h").read_text()

    if not re.search(r'#include\s+"confdlg\.h"', cpp):
        raise SystemExit("prepare_confdlg_td: confdlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_confdlg_td: the umbrella include survived")
    if '#include "gadget.h"' in header:
        raise SystemExit("prepare_confdlg_td: the header still includes gadget.h")
    if not re.search(r'#ifndef CONFDLG_H\n#include "confdlgstub\.h"\n#define CONFDLG_H', header):
        raise SystemExit("prepare_confdlg_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_confdlg_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_confdlg_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_confdlg_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_confdlg_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_confdlg_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
