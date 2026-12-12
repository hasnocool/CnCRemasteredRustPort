#!/usr/bin/env python3
"""Normalise the ``ini_td`` extraction for cpp2rust.

``TIBERIANDAWN/INI.CPP`` is the scenario loader/saver: Set_Scenario_Name,
Read_Scenario_Ini, Read_Scenario_Ini_File, Read_Movies_From_Scenario_Ini,
Write_Scenario_Ini, the Assign_Houses/Remove_AI_Players/Create_Units
multiplayer setup, Scan_Place_Object and the Sort_Cells/Furthest_Cell/
Clip_Scatter/Clip_Move helpers. Measured with
``tools/measure_units.py --defines shipped TIBERIANDAWN/INI.CPP``: **1060
own live lines** (1081 with the umbrella on), class set exactly
``['AircraftClass', 'BuildingClass', 'CCFileClass', 'HouseClass',
'HouseTypeClass', 'InfantryClass', 'ObjectClass', 'OverlayClass',
'SmudgeClass', 'TeamTypeClass', 'TechnoClass', 'TemplateClass',
'TerrainClass', 'TriggerClass', 'UnitClass']``.

The shipped build pins ``USE_RA_AI``, ``NEWMENU`` and ``CHEAT_KEYS`` and
leaves ``DEMO``/``OBSOLETE`` undefined (`TIBERIANDAWN/DEFINES.H:52-96`);
the stub pins the same set so the extraction is the shipped TU.

The pre-pass, idempotently:

1. routes ``#include "function.h"`` at ``ini.h``;
2. asserts the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses (both TUs);
3. asserts every member survived, the stub carries the closure, and the
   shipped pins/constants are still present.

Usage: prepare_ini_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ini_td"

MEMBERS = (
    "void Set_Scenario_Name",
    "bool Read_Scenario_Ini(char *root, bool fresh)",
    "bool Read_Scenario_Ini_File",
    "bool Read_Movies_From_Scenario_Ini",
    "void Write_Scenario_Ini",
    "static void Assign_Houses(void)",
    "static void Remove_AI_Players(void)",
    "static void Reserve_Infantry()",
    "static void Reserve_Unit()",
    "static void Create_Units(void)",
    "int Scan_Place_Object(ObjectClass *obj, CELL cell)",
    "static void Sort_Cells",
    "static int Furthest_Cell",
    "static CELL Clip_Scatter",
    "static CELL Clip_Move",
)

STUB_REQUIRED = (
    "#define USE_RA_AI",
    "#define NEWMENU",
    "#define CHEAT_KEYS",
    "#define MAP_CELL_W\t\t64",
    "LAND_ROCK,",
    "STRUCT_RADAR = 4",
    "class MapClass",
    "class CCFileClass",
    "CNC_INI_READ_TEAMTYPE",
    "inline void Add_CRC(cnc_ulong *crc, cnc_ulong val)",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def route(root: Path) -> bool:
    changed = False
    source = root / "ini.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "ini.h"', text)
    if '#include "ini.h"' not in new:
        raise SystemExit("prepare_ini_td: the module no longer includes ini.h")
    if new != text:
        source.write_text(new)
        changed = True
    return changed


def compile_all(root: Path) -> None:
    for name in ("ini.cpp", "inistub.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_ini_td: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "ini.cpp").read_text()
    stub = (root / "inistub.h").read_text()
    if "function.h" in source:
        raise SystemExit("prepare_ini_td: an umbrella is still included")
    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_ini_td: `%s` is missing" % member)
    for name in STUB_REQUIRED:
        if name not in stub:
            raise SystemExit("prepare_ini_td: stub lost `%s`" % name)
    for marker in ("UNIT_MTANK", "INFANTRY_RAMBO", "MISSION_GUARD_AREA",
                   "EVENT_PLAYER_ENTERED", "THEME_NONE", "HOUSE_MULTI1"):
        if marker not in source and marker not in stub:
            raise SystemExit("prepare_ini_td: `%s` is missing" % marker)
    if "#define DEMO" in stub or "#define OBSOLETE" in stub:
        raise SystemExit("prepare_ini_td: a compiled-out pin was defined")


def main(argv):
    root = Path(argv[1]) if len(argv) > 1 else DEFAULT
    route(root)
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    assert_closure(root)
    compile_all(root)
    print("prepare_ini_td: ok")


if __name__ == "__main__":
    main(sys.argv)
