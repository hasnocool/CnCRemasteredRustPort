#!/usr/bin/env python3
"""Normalise the ``txtlabel_td`` extraction for cpp2rust.

``TIBERIANDAWN/TXTLABEL.CPP`` is ``TextLabelClass``: a one-pixel gadget that
prints a string. Its 22 own live lines are the constructor and the overridden
``Draw_Me``. It includes ``function.h``, the umbrella that pulls in the whole
object model.

The closure those live lines actually reach is small:

* ``GadgetClass`` -- the base, whose six-argument constructor is the initialiser
  and whose ``Draw_Me`` is the redraw flag gate the label overrides. Both bodies
  are transcribed into ``txtlabelstub.h`` from ``TIBERIANDAWN/GADGET.CPP``.
* ``TextPrintType`` -- ``DEFINES.H:1894``'s ``unsigned short`` bitmap.
* ``TBLACK`` -- ``WWSTD.H``'s first ``ColorType`` (0), the background passed to
  both renderers.
* ``Fancy_Text_Print`` / ``Conquer_Clip_Text_Print`` -- ``FUNCTION.H:444,448``'s
  renderers, declared so the harness can record the choice.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``txtlabel.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard (K1).
3. Pins ``UserData`` to 32 bits. The shipped field is ``unsigned long``, four
   bytes on Win32 and eight on this host; an unpinned translation stores a
   64-bit value where the shipped class stored a 32-bit one.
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
DEFAULT = REPO / "cpp" / "extracted" / "txtlabel_td"

# The two definitions the shipped unit owns.
MEMBERS = ("TextLabelClass::TextLabelClass", "TextLabelClass::Draw_Me")

# The stub's exact closure.
STUB_REQUIRED = (
    "typedef unsigned short TextPrintType;",
    "#define TBLACK 0",
    "class GadgetClass {",
    "GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);",
    "virtual int Draw_Me(int forced=false);",
    "Fancy_Text_Print",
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
    if "unsigned long \tUserData;" in text:
        header.write_text(text.replace("unsigned long \tUserData;",
                                       "uint32_t \tUserData;"))
    elif "unsigned long UserData;" in text:
        header.write_text(text.replace("unsigned long UserData;",
                                       "uint32_t UserData;"))


def assert_post_state(root: Path) -> None:
    cpp = (root / "txtlabel.cpp").read_text()
    header = (root / "txtlabel.h").read_text()
    stub = (root / "txtlabelstub.h").read_text()

    if '#include "txtlabel.h"' not in cpp:
        raise SystemExit("prepare_txtlabel_td: txtlabel.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_txtlabel_td: the umbrella include survived")
    if not re.search(r"#ifndef TXTLABEL_H\n#include \"txtlabelstub\.h\"\n"
                     r"#define TXTLABEL_H", header):
        raise SystemExit("prepare_txtlabel_td: the stub is not included after the guard")
    if not re.search(r"\buint32_t\s+UserData;", header):
        raise SystemExit(
            "prepare_txtlabel_td: UserData is not pinned to 32 bits (the shipped "
            "unsigned long is 4 bytes on Win32)")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_txtlabel_td: %s did not survive" % member)
    if "virtual void Set_Text(char *txt) {Text = txt;};" not in header:
        raise SystemExit("prepare_txtlabel_td: the inline Set_Text did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_txtlabel_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_txtlabel_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_txtlabel_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    pin_width(root)
    assert_post_state(root)
    print("prepare_txtlabel_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
