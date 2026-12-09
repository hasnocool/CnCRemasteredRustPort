#!/usr/bin/env python3
"""Normalise the ``carry`` extraction for cpp2rust.

``REDALERT/CARRY.CPP`` is ``CarryoverClass``: the record of an object carried
from one scenario into the next, and the ``Create`` that puts it back on the
map. Its 64 own live lines are the constructor and ``Create``. It includes
``function.h``, the umbrella that pulls in the whole object model.

The closure those live lines reach is:

* ``LinkClass`` -- the base. Only its two constructors are reached; the stub
  keeps them and the two pointers, de-virtualized.
* ``TechnoClass`` -- ``What_Am_I``, ``Owner``, ``Strength`` and ``Coord`` in
  the constructor; ``Strength`` and ``Unlimbo`` in ``Create``.
* ``TechnoTypeClass`` and the four ``*TypeClass`` lookups -- the one-byte type
  number the constructor copies into ``Type``.
* ``RTTIType``, ``HousesType``, the four object type numbers, ``CELL`` and
  ``COORDINATE``.
* ``Coord_Cell`` / ``Cell_Coord`` -- the cell/coordinate conversions, with their
  shipped bodies.
* ``ScenarioInit`` -- the loader's global, saved and restored around an
  infantry ``Unlimbo``.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``carry.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard.
3. Pins ``COORDINATE`` to 32 bits. The shipped ``unsigned long`` is four bytes
   on Win32 and eight on this host; an unpinned translation would shift every
   packed coordinate.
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
DEFAULT = REPO / "cpp" / "extracted" / "carry"

# The two definitions the shipped unit owns.
MEMBERS = ("CarryoverClass::CarryoverClass", "CarryoverClass::Create")

# The stub's exact closure.
STUB_REQUIRED = (
    "typedef uint32_t COORDINATE;",
    "typedef int16_t CELL;",
    "class LinkClass {",
    "LinkClass(NoInitClass const &) {}",
    "class TechnoClass {",
    "RTTIType What_Am_I(void) const { return RTTI; }",
    "HousesType Owner(void) const { return House; }",
    "bool Unlimbo(COORDINATE coord) {",
    "class UnitTypeClass : public TechnoTypeClass {",
    "class InfantryTypeClass : public TechnoTypeClass {",
    "class BuildingTypeClass : public TechnoTypeClass {",
    "class VesselTypeClass : public TechnoTypeClass {",
    "class UnitClass : public TechnoClass {",
    "class InfantryClass : public TechnoClass {",
    "class BuildingClass : public TechnoClass {",
    "class VesselClass : public TechnoClass {",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline COORDINATE Cell_Coord(CELL cell)",
    "extern int ScenarioInit;",
)

# The shipped RTTI tag values this unit's switch compares against.
RTTI_VALUES = (
    ("RTTI_NONE", 0), ("RTTI_BUILDING", 5), ("RTTI_INFANTRY", 13),
    ("RTTI_UNIT", 28), ("RTTI_VESSEL", 30),
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("HouseClass", "ListClass", "ControlClass", "GadgetClass",
                  "KeyNumType", "ScenarioClass", "FactoryClass",
                  "AircraftClass", "BulletClass", "TerrainClass")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "carry.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "carry.cpp"
    text = cpp.read_text()
    if '#include\t"function.h"' in text:
        cpp.write_text(text.replace('#include\t"function.h"',
                                    '#include\t"carry.h"'))


def insert_stub(root: Path) -> None:
    header = root / "carry.h"
    text = header.read_text()
    guard = "#ifndef CARRY_H\n#define CARRY_H"
    if guard in text:
        text = text.replace(guard,
                            '#ifndef CARRY_H\n#include "carrystub.h"\n'
                            '#define CARRY_H', 1)
        header.write_text(text)


def pin_width(root: Path) -> None:
    stub = root / "carrystub.h"
    text = stub.read_text()
    if "typedef unsigned long\tCOORDINATE;" in text:
        stub.write_text(text.replace("typedef unsigned long\tCOORDINATE;",
                                     "typedef uint32_t COORDINATE;"))
    elif "typedef unsigned long COORDINATE;" in text:
        stub.write_text(text.replace("typedef unsigned long COORDINATE;",
                                     "typedef uint32_t COORDINATE;"))


def assert_post_state(root: Path) -> None:
    cpp = (root / "carry.cpp").read_text()
    header = (root / "carry.h").read_text()
    stub = (root / "carrystub.h").read_text()

    if '#include\t"carry.h"' not in cpp:
        raise SystemExit("prepare_carry: carry.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_carry: the umbrella include survived")
    if not re.search(r"#ifndef CARRY_H\n#include \"carrystub\.h\"\n"
                     r"#define CARRY_H", header):
        raise SystemExit("prepare_carry: the stub is not included after the guard")
    if not re.search(r"\buint32_t\s+COORDINATE;", stub):
        raise SystemExit(
            "prepare_carry: COORDINATE is not pinned to 32 bits (the shipped "
            "unsigned long is 4 bytes on Win32)")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_carry: %s did not survive" % member)
    if not re.search(r"CarryoverClass\(NoInitClass const & x\) : LinkClass\(x\) \{\}",
                     header):
        raise SystemExit("prepare_carry: the NoInit constructor did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_carry: the stub is missing %r" % wanted)
    for name, value in RTTI_VALUES:
        if not re.search(r"\b%s\s*=\s*%d\b" % (name, value), stub):
            raise SystemExit(
                "prepare_carry: %s is not the shipped value %d" % (name, value))
    if not re.search(r"HOUSE_NONE\s*=\s*-1", stub):
        raise SystemExit("prepare_carry: HOUSE_NONE is not -1")

    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_carry: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_carry: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    pin_width(root)
    assert_post_state(root)
    print("prepare_carry: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
