#!/usr/bin/env python3
"""Normalise the ``cargo_td`` extraction for cpp2rust.

``TIBERIANDAWN/CARGO.CPP`` is 39 own live lines: ``Attach``, ``Detach_Object``
and ``Attached_Object``. It includes ``function.h``, the umbrella that pulls in
the whole object model, but its live lines reach exactly two names through it:

* ``ObjectClass::Next`` -- the intrusive singly linked list pointer. ``Attach``
  walks the passed object's chain to its tail and splices the old hold behind
  it; ``Detach_Object`` unlinks the head.
* ``FootClass`` -- the transported object, and its ``Limbo`` call, which runs
  once on the passed head before it is linked into the hold. ``Limbo``'s shipped
  body lives in ``FOOT.CPP``, outside this unit.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``cargo.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts every member of the module survived, that the header still spells
   the shipped widths, and that the stub carries exactly the closure -- no
   umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "cargo_td"

# The three definitions the shipped unit owns, and the three inline members in
# its header.
MEMBERS = (
    "CargoClass::Attach",
    "CargoClass::Detach_Object",
    "CargoClass::Attached_Object",
)
INLINE = (
    "void AI(void) {};",
    "int How_Many(void) const {return Quantity;};",
    "bool Is_Something_Attached(void) const {return (CargoHold != 0);};",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "#include <stddef.h>",
    "class ObjectClass {",
    "ObjectClass * Next;",
    "class FootClass : public ObjectClass {",
    "void Limbo() { LimboCalls++; }",
    "int Id;",
    "int LimboCalls;",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("TechnoClass", "UnitClass", "InfantryClass", "BuildingClass",
                  "VesselClass", "HouseClass", "ListClass", "ControlClass",
                  "GadgetClass", "KeyNumType", "ScenarioClass", "FactoryClass",
                  "AircraftClass", "BulletClass", "TerrainClass")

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
    if '#include "cargostub.h"' not in text and guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef CARGO_H\n#include "cargostub.h"\n#define CARGO_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "cargo.cpp").read_text()
    header = (root / "cargo.h").read_text()
    stub = (root / "cargostub.h").read_text()

    if '#include\t"cargo.h"' not in cpp:
        raise SystemExit("prepare_cargo_td: cargo.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_cargo_td: the umbrella include survived")
    if not re.search(r"#ifndef CARGO_H\n#include \"cargostub\.h\"\n"
                     r"#define CARGO_H", header):
        raise SystemExit(
            "prepare_cargo_td: the stub is not included after the guard")

    # The shipped class declaration and its two private members.
    if not re.search(r"class CargoClass \{", header):
        raise SystemExit("prepare_cargo_td: CargoClass did not survive")
    if not re.search(r"\bunsigned char Quantity;", header):
        raise SystemExit(
            "prepare_cargo_td: Quantity is not the shipped unsigned char")
    if not re.search(r"\bFootClass \* CargoHold;", header):
        raise SystemExit("prepare_cargo_td: CargoHold is not a FootClass pointer")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_cargo_td: %s did not survive" % member)
    for inline in INLINE:
        if inline not in header:
            raise SystemExit(
                "prepare_cargo_td: the inline member %r did not survive"
                % inline)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_cargo_td: the stub is missing %r" % wanted)

    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_cargo_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_cargo_td: the extraction still has %d compile errors"
            % errors)

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "cargo.h": (root / "cargo.h").read_text(),
        "cargostub.h": (root / "cargostub.h").read_text(),
    }
    manifest = scan_hierarchy(texts)
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    write_hierarchy(root)
    print("prepare_cargo_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
