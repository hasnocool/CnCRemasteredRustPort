#!/usr/bin/env python3
"""Normalise the ``bar`` extraction for cpp2rust.

``REDALERT/BAR.CPP`` is ``ProgressBarClass``: a filled/background bargraph with
an optional outline. Measured: 71 own live lines, and the only class the unit
defines is ``ProgressBarClass``. It includes ``function.h``, the umbrella that
pulls in the whole object model; after the preprocessor the live lines reach:

* ``fixed`` -- ``FIXED.H``'s value, of which this unit uses the two
  constructors, ``operator unsigned``, ``operator * (int)``, ``operator -`` and
  ``operator >=``. The closed stub carries exactly those members, with the
  ``(int, int)`` constructor transcribed body-verbatim from ``FIXED.CPP:56-63``.
* ``Hide_Mouse`` / ``Show_Mouse`` -- ``WIN32LIB/MOUSE.H:114-115``.
* ``LogicPage`` -- ``WIN32LIB/DRAWBUFF.H:62``'s ``GraphicViewPortClass *``,
  whose ``Fill_Rect`` and ``Draw_Line`` are ``WIN32LIB/GBUFFER.H:297-299``.

What this pre-pass does, idempotently:

1. Routes ``bar.cpp`` at ``bar.h`` (the umbrella and the redundant ``fixed.h``
   include go).
2. Inserts the stub include right after ``bar.h``'s ``#ifndef`` guard.
3. Drops ``bar.h``'s shipped ``#include "fixed.h"``; the stub supplies the
   closed ``fixed`` class instead.
4. Asserts the extraction compiles with 0 errors under the exact flags
   ``compile_commands.json`` uses.
5. Asserts every member of the module survived, that the stub carries exactly
   the closure, and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_bar.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "bar"

# The five bodies the shipped unit owns.
MEMBERS = (
    "ProgressBarClass::ProgressBarClass",
    "ProgressBarClass::Is_Horizontal",
    "ProgressBarClass::Update",
    "ProgressBarClass::Outline",
    "ProgressBarClass::Redraw",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class fixed",
    "fixed(int numerator, int denominator)",
    "fixed(int value)",
    "operator unsigned (void) const",
    "operator >= (fixed const &",
    "operator * (int rvalue) const",
    "operator - (fixed const & rvalue) const",
    "class GraphicViewPortClass",
    "extern GraphicViewPortClass *LogicPage;",
    "void Hide_Mouse(void);",
    "void Show_Mouse(void);",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = (
    "function.h", "ControlClass", "GadgetClass", "LogicPage_",
    "Window_Hide_Mouse", "Window_Show_Mouse", "Draw_Box",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-isystem", str(REPO / "cpp" / "win32shim"),
         "-fsyntax-only", str(root / "bar.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_source(root: Path) -> None:
    source = root / "bar.cpp"
    text = source.read_text()
    new = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n', "", text)
    new = re.sub(r'#include[ \t]*"fixed\.h"[ \t]*\n', "", new)
    if '#include\t"bar.h"' not in new and '#include "bar.h"' not in new:
        raise SystemExit("prepare_bar: bar.cpp does not include bar.h")
    if new != text:
        source.write_text(new)


def route_header(root: Path) -> None:
    header = root / "bar.h"
    text = header.read_text()
    if '#include "barstub.h"' not in text:
        guard = "#ifndef BAR_H\n#define BAR_H"
        if guard not in text:
            raise SystemExit("prepare_bar: bar.h does not carry its guard")
        text = text.replace(
            guard,
            '#ifndef BAR_H\n\n// The closure `bar.cpp` needs from the object '
            'model.\n#include "barstub.h"\n#define BAR_H', 1)
    text = re.sub(r'#include[ \t]*"fixed\.h"[ \t]*\n', "", text)
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "bar.cpp").read_text()
    header = (root / "bar.h").read_text()
    stub = (root / "barstub.h").read_text()

    if '#include "bar.h"' not in cpp and '#include\t"bar.h"' not in cpp:
        raise SystemExit("prepare_bar: bar.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_bar: the umbrella include survived")
    if re.search(r'#include\s+"fixed\.h"', cpp + header + stub):
        raise SystemExit("prepare_bar: the shipped fixed.h include survived")
    if not re.search(r'#ifndef BAR_H\n\n// The closure.*\n'
                     r'#include "barstub\.h"\n#define BAR_H', header, re.S):
        raise SystemExit("prepare_bar: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_bar: %s did not survive" % member)
    if "unsigned IsDrawn:1;" not in header:
        raise SystemExit("prepare_bar: the shipped IsDrawn bitfield did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_bar: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_bar: the umbrella name %s leaked into the stub" % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_bar: the extraction still has %d compile errors" % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_bar: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("bar.cpp", "bar.h", "barstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_bar: %s is missing" % (root / name))
    route_source(root)
    route_header(root)
    assert_post_state(root)
    print("prepare_bar: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
