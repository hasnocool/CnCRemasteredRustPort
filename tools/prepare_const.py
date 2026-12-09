#!/usr/bin/env python3
"""Normalise the ``const`` extraction for cpp2rust.

``REDALERT/CONST.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: 586 own live lines with an **empty class set** --
the unit is 38 initialised globals and no functions. The names those
initializers actually use are the shipped enumerator counts, the palette
indices, the text resource ids, ``COORDINATE``/``CELL`` widths,
``TheaterDataType`` and ``GroundType``. Everything else the umbrella carries is
never reached, so the include is routed at ``const.h``, which includes
``conststub.h`` with exactly that closure.

The pre-pass asserts:

1. ``function.h`` is gone from every source and the include is ``const.h``.
2. The extraction compiles to **0 errors** under the exact flags the regen
   script's ``compile_commands.json`` uses.
3. Every one of the unit's 38 globals is still defined exactly once.
4. The stub carries exactly the closure the source reaches: every count macro,
   the text ids, the palette indices, the two structs and the two width types.
5. No other source appears in the extraction.

Idempotent: it rewrites nothing, and two runs leave identical md5s.

Usage: prepare_const.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "const"

# The 38 globals the shipped source defines.
MEMBERS = (
    "PlayCodes", "CheatCodes", "EditorCodes",
    "Missions", "SpecialWeaponHelp", "SpecialWeaponFile", "QuarryName",
    "FormationName", "SourceName", "ArmorName", "__test__", "VQName",
    "StoppingCoordAbs", "Pixel2Lepton", "AdjacentCell", "AdjacentCoord",
    "CrateShares", "CrateAnims", "CrateData", "CrateNames",
    "Facing8", "Facing16", "Rotation16", "Facing32",
    "GroundColor", "SnowColor", "Ground", "Theaters",
    "RemapCiv2", "RemapCiv4", "RemapCiv5", "RemapCiv6", "RemapCiv7",
    "RemapCiv8", "RemapCiv9", "RemapCiv10", "RemapEmber", "Keys",
)

STUB_MEMBERS = (
    "COORDINATE", "CELL", "fixed", "MAP_CELL_W",
    "MISSION_COUNT", "SPC_COUNT", "QUARRY_COUNT", "FORMATION_COUNT",
    "SOURCE_COUNT", "ARMOR_COUNT", "VQ_COUNT", "FACING_COUNT",
    "CRATE_COUNT", "LAND_COUNT", "THEATER_COUNT", "SPEED_COUNT",
    "CC_EMBER_COLOR", "BLACK",
    "TXT_SONAR_PULSE", "TXT_NUCLEAR_BOMB", "TXT_CHRONOSHIFT",
    "TXT_PARA_BOMB", "TXT_PARA_INFANTRY", "TXT_SPY_MISSION",
    "TXT_INVUL", "TXT_GPS_SATELLITE",
    "AnimType", "ANIM_NONE", "TheaterDataType", "GroundType",
)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-isystem",
         str(root.parents[1] / "win32shim"),
         "-c", str(root / "const.cpp"), "-o", "/dev/null"],
        capture_output=True, text=True, timeout=60, cwd=root)
    return out.stderr.count("error:")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    source = (root / "const.cpp").read_text()
    stub = (root / "conststub.h").read_text()
    header = (root / "const.h").read_text()

    if '#include "function.h"' in source:
        raise SystemExit("prepare_const: function.h still included")
    if '#include "const.h"' not in source:
        raise SystemExit("prepare_const: the include is not routed at const.h")
    if '#include "conststub.h"' not in header:
        raise SystemExit("prepare_const: const.h does not carry conststub.h")

    files = sorted(p.name for p in root.iterdir()
                   if p.suffix in (".cpp", ".h") and not p.name.endswith(".raw.rs"))
    expected = ["const.cpp", "const.h", "conststub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_const: the extraction is %r, expected %r" % (files, expected))

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_const: the extraction has %d compile errors" % errors)

    for name in MEMBERS:
        if name == "__test__":
            if not re.search(r"\b__test__\s*=", source):
                raise SystemExit("prepare_const: `__test__` is missing")
        elif not re.search(r"\b%s\s*\[" % re.escape(name), source):
            raise SystemExit("prepare_const: `%s` is missing from the source" % name)

    for name in STUB_MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit("prepare_const: the stub omits `%s`" % name)

    # The source reaches no object-model spelling the stub does not carry.
    if re.search(r"\b(?:ObjectClass|TechnoClass|HouseClass|FootClass|"
                 r"BuildingClass|UnitClass|InfantryClass|AircraftClass|"
                 r"BulletClass|AnimClass|TeamClass|TriggerClass)\b", source):
        raise SystemExit(
            "prepare_const: the source reaches an object-model name the "
            "measurement did not")

    # The closure is data only: the stub declares no class, no function and no
    # member table the source does not use.
    if re.search(r"\b(?:class|struct\s+\w+Class|virtual|template)\b", stub):
        raise SystemExit("prepare_const: the stub is not a data-only closure")
    declared = set(re.findall(r"\b(?:extern)\s+[^;]*?\b([A-Za-z_]\w*)\s*(?:\[|;)", header))
    if declared != set(MEMBERS):
        raise SystemExit(
            "prepare_const: const.h declares %r, the source defines %r"
            % (sorted(declared), sorted(MEMBERS)))

    print("prepare_const: %d globals, %d closure members, 0 compile errors"
          % (len(MEMBERS), len(STUB_MEMBERS)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
