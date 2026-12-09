#!/usr/bin/env python3
"""Normalise the ``turret`` extraction for cpp2rust.

``REDALERT/TURRET.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 10 own live lines and its three live
bodies are constructors/destructor:

* ``TurretClass::~TurretClass`` -- empty;
* ``TurretClass::TurretClass(void)`` -- empty;
* ``TurretClass::TurretClass(UnitType, HousesType)`` -- the shipped
  ``DriveClass(classid, house)`` initializer and nothing else.

The measured class set is ``['DriveClass', 'TurretClass']``. ``DriveClass`` is
supplied by ``turretstub.h`` as the de-virtualised base: the reached
two-argument constructor, its constructor-body field initialisation
(``REDALERT/DRIVE.CPP:462-471``), ``UnitType``/``HousesType``/``CELL``, and the
recorder that observes the forwarded pair.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``turret.h``) and removes
   the shipped ``#include "drive.h"``, which the stub replaces;
2. inserts ``#include "turretstub.h"`` right after ``TURRET_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts the shipped shape survives: exactly the three bodies, the one
   ``DriveClass(classid, house)`` call, and the two declared-only virtuals;
5. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``FootClass``, ``TechnoClass``,
   ``ObjectClass``, ``function.h`` or ``drive.h``;
6. pins the shipped values: ``UNIT_NONE`` -1, ``HOUSE_NONE`` -1, ``CELL`` is
   ``int16_t``, ``TrackNumber`` -1 and ``TrackIndex`` 0 and the four flags
   false in the base constructor.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_turret.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "turret"

CLOSURE = ("TurretClass", "DriveClass", "UnitType", "HousesType",
           "TurretBase_Construct", "CELL")

STUB_NAMES = (
    "typedef enum UnitType : char {",
    "typedef enum HousesType : char {",
    "typedef int16_t CELL;",
    "void TurretBase_Construct(UnitType classid, HousesType house);",
    "class DriveClass {",
    "DriveClass(UnitType classid, HousesType house);",
    "DriveClass(void);",
    "virtual ~DriveClass(void) {}",
    "UNIT_NONE = -1,",
    "HOUSE_NONE = -1,",
)

STUB_DEFINES = (
    "void TurretBase_Construct(UnitType classid, HousesType house)",
    "void TurretClass::Code_Pointers(void)",
    "void TurretClass::Decode_Pointers(void)",
)

BANNED = ("FootClass", "TechnoClass", "ObjectClass", "function.h", "drive.h")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "turret.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"turret.h"' not in new and '#include "turret.h"' not in new:
        raise SystemExit("prepare_turret: the module no longer includes turret.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "turret.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"drive\.h"\s*\n', "", text)
    if '#include "turretstub.h"' not in new:
        new = new.replace(
            "#ifndef TURRET_H",
            '#ifndef TURRET_H\n\n#include "turretstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_turret: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    repo = Path(__file__).resolve().parent.parent
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(repo / "cpp" / "win32shim"),
         str(root / "turret.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_turret: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    """The shipped shape: three bodies and the one base call."""
    source = strip_comments((root / "turret.cpp").read_text())
    for needle, why in (
            ("TurretClass::~TurretClass(void)", "the destructor is missing"),
            ("TurretClass::TurretClass(void)", "the default constructor is missing"),
            ("TurretClass::TurretClass(UnitType classid, HousesType house)",
             "the normal constructor is missing"),
            ("DriveClass(classid, house)", "the base call is missing"),
    ):
        if needle not in source:
            raise SystemExit("prepare_turret: " + why)
    if source.count("DriveClass(classid, house)") != 1:
        raise SystemExit("prepare_turret: the base call is duplicated")

    header = strip_comments((root / "turret.h").read_text())
    for needle in ("class TurretClass : public DriveClass",
                   "virtual void Code_Pointers(void);",
                   "virtual void Decode_Pointers(void);",
                   "virtual ~TurretClass(void);"):
        if needle not in header:
            raise SystemExit("prepare_turret: the header lost `%s`" % needle)

    stub = strip_comments((root / "turretstub.h").read_text())
    for needle, why in (
            ("UNIT_NONE = -1,", "UNIT_NONE is not -1"),
            ("HOUSE_NONE = -1,", "HOUSE_NONE is not -1"),
            ("typedef int16_t CELL;", "CELL is not the shipped signed short"),
            ("IsMoebius = 0;", "the Moebius flag is not cleared"),
            ("IsHarvesting = 0;", "the harvesting flag is not cleared"),
            ("IsTurretLockedDown = 0;", "the turret-lock flag is not cleared"),
            ("IsOnShortTrack = 0;", "the short-track flag is not cleared"),
            ("SpeedAccum = 0;", "the speed accumulator is not cleared"),
            ("MoebiusCountDown = 0;", "the Moebius timer is not cleared"),
            ("MoebiusCell = 0;", "the Moebius cell is not cleared"),
            ("TrackNumber = -1;", "TrackNumber does not start at -1"),
            ("TrackIndex = 0;", "TrackIndex does not start at 0"),
    ):
        if needle not in stub:
            raise SystemExit("prepare_turret: " + why)

    for banned in BANNED:
        if re.search(r"\b%s\b" % re.escape(banned), strip_comments(stub)):
            raise SystemExit(
                "prepare_turret: the stub still reaches `%s`" % banned)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT

    changed = route(root)
    assert_shipped(root)

    compile_one(root, "turret.cpp")
    compile_one(root, "turretstub.cpp")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_turret: `%s` is not reached by the module" % name)

    stub = (root / "turretstub.h").read_text()
    for needle in STUB_NAMES:
        if needle not in stub:
            raise SystemExit(
                "prepare_turret: the stub lost `%s`" % needle)
    stub_cpp = (root / "turretstub.cpp").read_text()
    for needle in STUB_DEFINES:
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_turret: the stub TU lost `%s`" % needle)

    print("prepare_turret: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
