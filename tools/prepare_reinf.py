#!/usr/bin/env python3
"""Normalise the ``reinf`` extraction for cpp2rust.

``REDALERT/REINF.CPP`` (32033 bytes, 749 lines) includes only ``function.h``.
Measured with ``tools/measure_units.py --defines shipped``: **304 own live
lines**, class set ``['AircraftClass', 'AircraftTypeClass', 'BuildingClass',
'CellClass', 'FootClass', 'HouseClass', 'ObjectClass', 'TeamClass',
'TeamTypeClass', 'TechnoClass', 'TechnoTypeClass', 'Techno_Type_Class',
'UnitClass']``.

Deterministic extraction: vendor file copied byte-for-byte (byte count
asserted), umbrella include dropped, ``reinfstub.h`` included. Asserts 0
compile errors, closure reach, all eight shipped bodies, and stub pins.

Usage: prepare_reinf.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "reinf"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"
VENDOR_CPP_BYTES = 32033

CLOSURE = ("FootClass", "TechnoClass", "TeamClass", "TeamTypeClass",
           "HouseClass", "AircraftClass", "BuildingClass", "CellClass",
           "UnitClass", "ObjectClass")

BODIES = (
    "static bool _Pop_Group_Out_Of_Object(FootClass * group, TechnoClass * object)",
    "bool _Need_To_Take(AircraftClass const * air)",
    "static FootClass * _Create_Group(TeamTypeClass const * teamtype)",
    "static bool _Consists_Only_Of_Infantry(FootClass const * first)",
    "static TechnoClass * _Who_Can_Pop_Out_Of(CELL origin)",
    "bool Do_Reinforcements(TeamTypeClass const * teamtype)",
    "bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, TechnoTypeClass const * another, TeamMissionType mission, int argument)",
    "int Create_Air_Reinforcement(HouseClass * house, AircraftType air, int number, MissionType mission, TARGET tarcom, TARGET navcom, InfantryType passenger)",
)

STUB_NEEDLES = (
    "TMISSION_UNLOAD",
    "WAYPT_REINF 99",
    "MISSION_UNLOAD=15",
    "AIRCRAFT_YAK=4",
    "Max_Passengers",
    "Create_One_Of",
    "AdjacentCell[8]",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def extract(root: Path) -> bool:
    data = (VENDOR / "REINF.CPP").read_bytes()
    if len(data) != VENDOR_CPP_BYTES:
        raise SystemExit("prepare_reinf: REINF.CPP is %d bytes, expected %d"
                         % (len(data), VENDOR_CPP_BYTES))
    dst = root / "reinf.cpp"
    if not ws_eq(not dst.exists() or dst.read_bytes(), data):
        dst.write_bytes(data)
        return True
    return False


def route(root: Path) -> bool:
    source = root / "reinf.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "reinfstub.h"\n', text)
    if '#include "reinfstub.h"' not in new:
        raise SystemExit("prepare_reinf: stub include routing failed")
    if new != text:
        source.write_text(new)
        return True
    return False


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_reinf: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "reinf.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_reinf: preprocessing failed: %s" % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "reinf.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_reinf: shipped body missing: `%s`" % needle)
    stub = (root / "reinfstub.h").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub:
            raise SystemExit("prepare_reinf: the stub lost `%s`" % needle)
    if "function.h" in source:
        raise SystemExit("prepare_reinf: the umbrella is still included")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    changed = extract(root)
    changed = route(root) or changed
    assert_shipped(root)
    compile_one(root, "reinf.cpp")
    compile_one(root, "reinfstub.cpp")
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_reinf: `%s` is not reached by the module" % name)
    print("prepare_reinf: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
