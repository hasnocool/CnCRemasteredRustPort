#!/usr/bin/env python3
"""Normalise the ``confdlg`` extraction for cpp2rust.

``REDALERT/CONFDLG.CPP`` is ``ConfirmationClass::Process(int)``: 5 own live
lines whose whole body is ``text; return true;``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, and
``confdlg.h``, which includes ``gadget.h``.

Measured closure: **empty**. The live body reads no member, writes no member
and calls nothing; the character-string overload is inside ``#if (0)`` and is
not part of this build. ``ConfirmationClass`` has no base class, no fields and
an empty constructor (``CONFDLG.H:39-51``). ``cpp/extracted/confdlg/
confdlgstub.h`` therefore declares nothing -- it only stands where ``gadget.h``
was so ``link.h`` and the gadget hierarchy do not enter the translation.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``confdlg.h``.
2. Replaces ``#include "gadget.h"`` with ``confdlgstub.h`` inserted right after
   the header's ``#ifndef`` guard (K1).
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts the live member survived, that the stub carries exactly the empty
   closure, and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "confdlg"

# The one definition the shipped unit owns.
MEMBERS = ("ConfirmationClass::Process",)

# The stub's exact closure: a guard and nothing else.
STUB_REQUIRED = (
    "#ifndef CONFDLGSTUB_H",
    "#define CONFDLGSTUB_H",
    "#endif",
)

# Nothing from the umbrella or the replaced gadget header may survive.
UMBRELLA_NAMES = ("LinkClass", "ListClass", "GadgetClass", "function.h",
                  "gadget.h")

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
    text = re.sub(r'#include[ \t]+"function\.h"', '#include "confdlg.h"', text)
    cpp.write_text(text)


def route_gadget(root: Path) -> None:
    """Drop ``gadget.h``; leave the stub included after the guard."""
    header = root / "confdlg.h"
    text = header.read_text()
    text = re.sub(r'#include[ \t]+"gadget\.h"\n', "", text)
    if '#include "confdlgstub.h"' not in text:
        guard = "#ifndef CONFDLG_H\n#define CONFDLG_H"
        if guard not in text:
            raise SystemExit(
                "prepare_confdlg: the header guard was not found")
        text = text.replace(
            guard,
            "#ifndef CONFDLG_H\n#include \"confdlgstub.h\"\n#define CONFDLG_H",
            1)
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "confdlg.cpp").read_text()
    header = (root / "confdlg.h").read_text()
    stub = (root / "confdlgstub.h").read_text()

    if not re.search(r'#include[ \t]+"confdlg\.h"', cpp):
        raise SystemExit("prepare_confdlg: confdlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_confdlg: the umbrella include survived")
    if re.search(r'#include\s+"gadget\.h"', cpp + header + stub):
        raise SystemExit("prepare_confdlg: the gadget include survived")
    if not re.search(r"#ifndef CONFDLG_H\n#include \"confdlgstub\.h\"\n"
                     r"#define CONFDLG_H", header):
        raise SystemExit("prepare_confdlg: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_confdlg: %s did not survive" % member)

    # The character-string overload is compiled out; its body must stay out of
    # the build so the closure is genuinely empty.
    if re.search(r"#if \(0\)", cpp) is None:
        raise SystemExit(
            "prepare_confdlg: the #if (0) block around the string overload is gone")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_confdlg: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_confdlg: the umbrella name %s leaked into the stub"
                % name)
    # An empty closure means the stub body declares nothing.
    body = stripped.split("#ifndef CONFDLGSTUB_H", 1)[1]
    body = body.split("#endif", 1)[0]
    body = body.replace("#define CONFDLGSTUB_H", "")
    if body.strip():
        raise SystemExit(
            "prepare_confdlg: the stub body is not empty: %r" % body.strip())

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_confdlg: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    route_gadget(root)
    assert_post_state(root)
    print("prepare_confdlg: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
