#!/usr/bin/env python3
"""Normalise the ``txtlabel`` extraction for cpp2rust.

``REDALERT/TXTLABEL.CPP`` is ``TextLabelClass``: a one-pixel gadget that prints
a string. Its 22 own live lines are the constructor and the overridden
``Draw_Me``. It includes ``function.h``, the umbrella that pulls in the whole
object model.

The closure those live lines actually reach is small:

* ``GadgetClass`` -- the base, whose six-argument constructor is the initialiser
  and whose ``Draw_Me`` is the redraw flag gate the label overrides. Both bodies
  are transcribed into ``txtlabelstub.h`` from ``REDALERT/GADGET.CPP``.
* ``TextPrintType`` -- ``DEFINES.H:2853``'s ``unsigned short`` bitmap.
* ``RemapControlType`` -- ``DEFINES.H:3498``'s colour scheme; the label stores a
  pointer to one and forwards it, nothing dereferences it.
* ``TBLACK`` -- ``WWSTD.H``'s first ``ColorType`` (0), the background passed to
  both renderers.
* ``Simple_Text_Print`` / ``Conquer_Clip_Text_Print`` -- ``FUNCTION.H:603,597``'s
  renderers, declared so the harness can record the choice.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``txtlabel.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard (K1).
3. Pins ``UserData1``/``UserData2`` to 32 bits. The shipped fields are
   ``unsigned long``, four bytes on Win32 and eight on this host; an unpinned
   translation stores a 64-bit value where the shipped class stored a 32-bit
   one.
4. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
5. Asserts every member of the module survived, that the stub carries exactly
   the closure, and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "txtlabel"

# The two definitions the shipped unit owns.
MEMBERS = ("TextLabelClass::TextLabelClass", "TextLabelClass::Draw_Me")

# The stub's exact closure.
STUB_REQUIRED = (
    "typedef unsigned short TextPrintType;",
    "typedef struct RemapControlType {",
    "#define TBLACK 0",
    "class GadgetClass {",
    "GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);",
    "virtual int Draw_Me(int forced=false);",
    "Simple_Text_Print",
    "Conquer_Clip_Text_Print",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ControlClass", "ListClass", "KeyNumType",
                  "Draw_All", "Set_Focus", "Clicked_On", "Flag_To_Redraw")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "txtlabel.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "txtlabel.cpp"
    text = cpp.read_text()
    if '#include "function.h"' in text:
        cpp.write_text(text.replace('#include "function.h"',
                                    '#include "txtlabel.h"'))


def insert_stub(root: Path) -> None:
    header = root / "txtlabel.h"
    text = header.read_text()
    guard = "#ifndef TXTLABEL_H\n#define TXTLABEL_H"
    if guard in text:
        text = text.replace(guard,
                            '#ifndef TXTLABEL_H\n#include "txtlabelstub.h"\n'
                            '#define TXTLABEL_H', 1)
        header.write_text(text)


def pin_width(root: Path) -> None:
    header = root / "txtlabel.h"
    text = header.read_text()
    for field in ("UserData1", "UserData2"):
        old = "unsigned long %s;" % field
        new = "uint32_t %s;" % field
        if old in text:
            text = text.replace(old, new)
        elif new not in text:
            raise SystemExit("prepare_txtlabel: %s is absent" % field)
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "txtlabel.cpp").read_text()
    header = (root / "txtlabel.h").read_text()
    stub = (root / "txtlabelstub.h").read_text()

    if '#include "txtlabel.h"' not in cpp:
        raise SystemExit("prepare_txtlabel: txtlabel.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_txtlabel: the umbrella include survived")
    if not re.search(r"#ifndef TXTLABEL_H\n#include \"txtlabelstub\.h\"\n"
                     r"#define TXTLABEL_H", header):
        raise SystemExit("prepare_txtlabel: the stub is not included after the guard")
    for field in ("UserData1", "UserData2"):
        if not re.search(r"\buint32_t\s+%s;" % field, header):
            raise SystemExit(
                "prepare_txtlabel: %s is not pinned to 32 bits (the shipped "
                "unsigned long is 4 bytes on Win32)" % field)
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_txtlabel: %s did not survive" % member)
    if "virtual void Set_Text(char *txt) {Text = txt;};" not in header:
        raise SystemExit("prepare_txtlabel: the inline Set_Text did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_txtlabel: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_txtlabel: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_txtlabel: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    pin_width(root)
    assert_post_state(root)
    print("prepare_txtlabel: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
