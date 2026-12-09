#!/usr/bin/env python3
"""Normalise the ``cargo`` extraction for cpp2rust.

``REDALERT/CARGO.CPP`` is 39 own live lines: ``Attach``, ``Detach_Object`` and
``Attached_Object``. It includes ``function.h``, the umbrella that pulls in the
whole object model, and reaches exactly this closure through it:

* ``FootClass`` -- the object the hold stores;
* ``ObjectClass::Next`` -- the intrusive list pointer every body walks;
* ``TechnoClass`` -- the type ``Detach_Object`` names for the object
  ``Attached_Object`` returns; it reaches only ``Next``;
* ``ObjectClass::Limbo()`` -- the call ``Attach`` makes before splicing;
* ``NoInitClass`` -- the second constructor's parameter.

The shipped chain ``ObjectClass -> TechnoClass -> FootClass`` carries only
``Next`` and ``Limbo`` into this unit, so the stub flattens it into one class:
``ObjectClass`` and ``TechnoClass`` are aliases of the flattened ``FootClass``.
This pre-pass, idempotently:

1. Routes ``#include "function.h"`` at ``cargo.h``.
2. Inserts ``#include "cargostub.h"`` right after the header's ``#ifndef``
   guard.
3. Asserts the shipped widths (``Quantity`` is ``unsigned char``, ``CargoHold``
   a ``FootClass *``), every member survived, the stub carries exactly the
   closure the source reaches, no umbrella name leaked in, and the extraction
   compiles with **0 errors** under the exact flags ``compile_commands.json``
   uses.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "cargo"

# The three definitions the shipped unit owns. `Debug_Dump` is inside
# `#ifdef CHEAT_KEYS` and is not in the shipped preprocessor input.
MEMBERS = (
    "CargoClass::Attach",
    "CargoClass::Detach_Object",
    "CargoClass::Attached_Object",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class NoInitClass {",
    "class FootClass;",
    "typedef FootClass ObjectClass;",
    "typedef FootClass TechnoClass;",
    "class FootClass {",
    "bool Limbo(void) {",
    "ObjectClass * Next;",
    "int LimboCalls;",
    "unsigned char IsInLimbo;",
)

# Names the unit's own bodies reach. Each must appear in the stub and in the
# extraction, so the stub cannot drift away from what the source names.
CLOSURE_NAMES = (
    "FootClass", "ObjectClass", "TechnoClass", "NoInitClass",
    "Limbo", "Next",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = (
    "HouseClass", "GadgetClass", "MonoClass", "SmartPtr", "AbstractClass",
    "RadioClass", "TechnoTypeClass", "UnitClass", "VesselClass",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "cargo.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "cargo.cpp"
    text = cpp.read_text()
    if '#include\t"function.h"' in text:
        cpp.write_text(text.replace('#include\t"function.h"',
                                    '#include\t"cargo.h"'))


def insert_stub(root: Path) -> None:
    header = root / "cargo.h"
    text = header.read_text()
    guard = "#ifndef CARGO_H\n#define CARGO_H"
    if guard in text:
        text = text.replace(guard,
                            '#ifndef CARGO_H\n#include "cargostub.h"\n'
                            '#define CARGO_H', 1)
        header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "cargo.cpp").read_text()
    header = (root / "cargo.h").read_text()
    stub = (root / "cargostub.h").read_text()

    if '#include\t"cargo.h"' not in cpp:
        raise SystemExit("prepare_cargo: cargo.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_cargo: the umbrella include survived")
    if not re.search(r"#ifndef CARGO_H\n#include \"cargostub\.h\"\n"
                     r"#define CARGO_H", header):
        raise SystemExit("prepare_cargo: the stub is not included after the guard")

    # The shipped widths. `Quantity` counts the hold and wraps as an
    # `unsigned char`; `CargoHold` is the intrusive list head.
    if not re.search(r"unsigned char\s+Quantity;", header):
        raise SystemExit(
            "prepare_cargo: Quantity is not the shipped unsigned char")
    if not re.search(r"FootClass\s*\*\s*CargoHold;", header):
        raise SystemExit("prepare_cargo: CargoHold is not a FootClass pointer")
    if not re.search(r"unsigned char IsInLimbo;", stub):
        raise SystemExit(
            "prepare_cargo: the stub's IsInLimbo is not one byte")

    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_cargo: %s did not survive" % member)

    # Both constructors and the inline queries survive in the header; the
    # translation reaches How_Many through Attach's count loop.
    if not re.search(r"CargoClass\(void\) : Quantity\(0\), CargoHold\(0\)", header):
        raise SystemExit("prepare_cargo: the default constructor did not survive")
    if not re.search(r"CargoClass\(NoInitClass const & \)", header):
        raise SystemExit("prepare_cargo: the NoInit constructor did not survive")
    if "int How_Many(void) const {return Quantity;}" not in header:
        raise SystemExit("prepare_cargo: How_Many did not survive")
    if "bool Is_Something_Attached(void) const {return (CargoHold != 0);}" \
            not in header:
        raise SystemExit("prepare_cargo: Is_Something_Attached did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_cargo: the stub is missing %r" % wanted)

    stripped_stub = strip_comments(stub)
    stripped_sources = strip_comments(cpp + header)
    for name in CLOSURE_NAMES:
        if not re.search(r"\b%s\b" % re.escape(name), stripped_stub):
            raise SystemExit(
                "prepare_cargo: the stub does not carry %s" % name)
        if not re.search(r"\b%s\b" % re.escape(name), stripped_sources):
            raise SystemExit(
                "prepare_cargo: the unit does not name %s" % name)

    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped_stub):
            raise SystemExit(
                "prepare_cargo: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_cargo: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_cargo: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
