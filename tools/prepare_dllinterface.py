#!/usr/bin/env python3
"""Prepare the ``dllinterface`` (REDALERT/DLLInterface.cpp) extraction.

Measured with `tools/measure_units.py --defines shipped
REDALERT/DLLInterface.cpp`: **5264 own live lines**. The shipped TU
includes `function.h`, `externs.h`, `DLLInterface.h`, `Gadget.h`,
`defines.h` and `SidebarGlyphx.h`; the umbrella closure is the
recorded wall (Lane H1: cpp2rust abort at `win32lib/ddraw.h:46
CLSID_DirectDraw`; Lane H2 routed attempt: 2189 clang++ errors, 480
distinct unknown names -- the game-core object model). The stub-header
route closes it: `dllinterfacestub.h` carries the vendor
`DLLInterface.h` pack(1) body verbatim, the vendor DEFINES.H enums
the TU reaches verbatim, and a flattened recorder model of the
game-core slice (House/Object/Techno/Foot/Building/Unit/Infantry/
Vessel/Aircraft/Anim/Bullet/Overlay/Smudge/Terrain + *TypeClass,
Factory, Cell, Event, SidebarGlyphx, Map/Session/Scen/Rule/Special/
Logic, heap/queue/vector containers, free-function surface);
`dllinterfacestub.cpp` defines the globals and free functions.

The extraction is the pristine file apart from routing and two
documented respells:

1. `function.h` + the five umbrella includes -> `dllinterface.h`;
2. the redundant `enum ContextType;` forward declaration dropped
   (the stub defines the complete enum; cpp2rust aborts with
   `Cannot retrieve a NULL type pointer` on the incomplete-enum
   redeclaration -- verified by bisection);
3. `localized_text_name += std::to_string(message_id);` ->
   `localized_text_name.append(std::to_string(message_id));`
   (cpp2rust aborts on CXXOperatorCallExpr `+=` for std::string;
   `.append()` translates -- verified by bisection).

What this pre-pass does, deterministically from the pristine source:

1. derives `dllinterface.cpp` with exactly that routing/respells and
   asserts the extraction on disk is byte-identical to the derivation;
2. asserts the shipped constants the stub pins (SHAPE_BUFFER_SIZE,
   REFRESH_EOL, MAP_MAX_CELL_* 128, MAX_EXPORT_CELLS, MAX_PLAYERS,
   CNC_DLL_API_VERSION, MAP_CELL_TOTAL);
3. asserts every shipped CNC_* entry point survived the routing;
4. compiles both translation units to 0 errors under the exact flags
   `regen_dllinterface.sh` uses.

Usage: prepare_dllinterface.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dllinterface"
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"
PRISTINE = RA / "DLLInterface.cpp"

MEMBERS = (
    "CNC_Version", "CNC_Init", "CNC_Config", "CNC_Add_Mod_Path",
    "CNC_Get_Visible_Page", "CNC_Get_Palette", "CNC_Start_Instance",
    "CNC_Start_Instance_Variation", "CNC_Start_Custom_Instance",
    "CNC_Advance_Instance", "CNC_Get_Game_State", "CNC_Read_INI",
    "CNC_Set_Home_Cell", "CNC_Handle_Game_Request",
    "CNC_Handle_Game_Settings_Request", "CNC_Handle_Input",
    "CNC_Handle_Structure_Request", "CNC_Handle_Unit_Request",
    "CNC_Handle_Sidebar_Request", "CNC_Handle_SuperWeapon_Request",
    "CNC_Handle_ControlGroup_Request", "CNC_Handle_Debug_Request",
    "CNC_Handle_Beacon_Request", "CNC_Set_Multiplayer_Data",
    "CNC_Clear_Object_Selection", "CNC_Select_Object", "CNC_Save_Load",
    "CNC_Set_Difficulty", "CNC_Restore_Carryover_Objects",
    "CNC_Handle_Player_Switch_To_AI", "CNC_Handle_Human_Team_Wins",
    "CNC_Start_Mission_Timer", "CNC_Get_Start_Game_Info",
    "DLLExportClass::Init", "DLLExportClass::Convert_Type",
    "DLLExportClass::Get_Sidebar_State", "DLLExportClass::On_Message",
    "DLLExportClass::Store_Carryover_Objects",
)

STUB_REQUIRED = (
    "SHAPE_BUFFER_SIZE 131072L",
    "REFRESH_EOL 32767",
    "MAP_MAX_CELL_WIDTH 128",
    "MAP_MAX_CELL_HEIGHT 128",
    "MAX_EXPORT_CELLS (128 * 128)",
    "MAX_PLAYERS 8",
    "CNC_DLL_API_VERSION",
    "MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)",
    "struct CNCObjectStruct",
    "struct EventCallbackStruct",
    "class HouseClass",
    "class ObjectClass",
    "class TechnoClass",
    "class BuildingClass",
    "class SidebarGlyphxClass",
    "class MouseClass",
    "class SessionClass",
    "class ScenarioClass",
    "class RulesClass",
    "class SpecialClass",
    "class FactoryClass",
    "class CellClass",
    "class EventClass",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")

ROUTED = '#include\t"function.h"\n#include "externs.h"\n#include "DLLInterface.h"\n#include "Gadget.h"\n#include "defines.h" // VOC_COUNT, VOX_COUNT\n#include "SidebarGlyphx.h"'
REPLACEMENT = '#include "dllinterface.h"'


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def derive(pristine_text):
    if ROUTED not in pristine_text:
        print("MISSING: routed include block in pristine", file=sys.stderr)
        raise SystemExit(1)
    text = pristine_text.replace(ROUTED, REPLACEMENT, 1)
    # Respell 1: drop the redundant incomplete-enum forward declaration.
    text = text.replace("\nenum ContextType;\n", "\n", 1)
    # Respell 2: std::string += -> .append() (cpp2rust abort otherwise).
    text = text.replace(
        "localized_text_name += std::to_string(message_id);",
        "localized_text_name.append(std::to_string(message_id));",
        1,
    )
    return text


def compile_all(root):
    for name in ("dllinterfacestub.cpp", "dllinterface.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-fsyntax-only", "-ferror-limit=0",
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-I", str(root), str(root / name)],
            capture_output=True, text=True)
        if result.returncode != 0:
            errors = [l for l in result.stderr.splitlines() if "error:" in l]
            print("COMPILE FAIL %s (%d errors):\n%s"
                  % (name, len(errors), "\n".join(errors[:5]) or result.stderr.strip()),
                  file=sys.stderr)
            raise SystemExit(1)

HOIST_ONLY_PAIRS = [
    ("TechnoClass", "ObjectClass"),
    ("FootClass", "TechnoClass"),
    ("InfantryClass", "FootClass"),
    ("UnitClass", "FootClass"),
    ("BuildingClass", "TechnoClass"),
    ("AircraftClass", "TechnoClass"),
    ("VesselClass", "TechnoClass"),
    ("AnimClass", "ObjectClass"),
    ("BulletClass", "ObjectClass"),
    ("OverlayClass", "ObjectClass"),
    ("SmudgeClass", "ObjectClass"),
    ("TerrainClass", "ObjectClass"),
    ("TechnoTypeClass", "ObjectTypeClass"),
    ("FootTypeClass", "TechnoTypeClass"),
    ("InfantryTypeClass", "FootTypeClass"),
    ("UnitTypeClass", "FootTypeClass"),
    ("BuildingTypeClass", "TechnoTypeClass"),
    ("AircraftTypeClass", "TechnoTypeClass"),
    ("VesselTypeClass", "TechnoTypeClass"),
    ("OverlayTypeClass", "ObjectTypeClass"),
    ("SmudgeTypeClass", "ObjectTypeClass"),
    ("AnimTypeClass", "ObjectTypeClass"),
    ("HouseTypeClass", "ObjectTypeClass"),
    ("BulletTypeClass", "ObjectTypeClass"),
    ("WeaponTypeClass", "ObjectTypeClass"),
    ("MouseClass", "SidebarGlyphxClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "dllinterface.h": (root / "dllinterface.h").read_text(),
        "dllinterfacestub.h": (root / "dllinterfacestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    # Pinned: Win32 `long` -> cnc_long/cnc_ulong in place (idempotent),
    # so the derivation comparison below runs on pinned forms.
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    pristine = PRISTINE.read_text(errors="ignore")
    derived = pin_long(derive(pristine))
    on_disk = (root / "dllinterface.cpp").read_text(errors="ignore")
    if on_disk != derived:
        print("MISMATCH: dllinterface.cpp is not the routed derivation", file=sys.stderr)
        # Show first differing line for diagnosis.
        a, b = on_disk.splitlines(), derived.splitlines()
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y:
                print(f"  first diff line {i + 1}:\n    disk: {x!r}\n    want: {y!r}", file=sys.stderr)
                break
        raise SystemExit(1)

    stub = (root / "dllinterfacestub.h").read_text(errors="ignore")
    for needle in STUB_REQUIRED:
        if needle not in stub:
            print("MISSING STUB: %s" % needle, file=sys.stderr)
            raise SystemExit(1)

    for member in MEMBERS:
        require(on_disk, re.escape(member), member)

    compile_all(root)
    write_hierarchy(root)
    print("prepare_dllinterface: OK (%s)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
