#!/usr/bin/env python3
"""Prepare the ``dllinterface_td`` (TIBERIANDAWN/DLLInterface.cpp) extraction.

Measured with `tools/measure_units.py --defines shipped
TIBERIANDAWN/DLLInterface.cpp`: **4543 own live lines**. The shipped TU
includes `function.h`, `externs.h`, `DLLInterface.h`, `Gadget.h`,
`defines.h` and `SidebarGlyphx.h`; the umbrella closure is the
recorded wall (Lane H1: cpp2rust abort at `rawfile.h:269
INVALID_HANDLE_VALUE`). The stub-header route closes it:
`dllinterfacestub_td.h` carries the shipped `DLLInterface.h`
pack(1) body, the reached `DEFINES.H` enums, the EXTERNS.H scalar
globals, and a flattened recorder model of the game-core slice;
`dllinterfacestub_td.cpp` defines the globals and free functions.
Win32 `long`/`unsigned long` spellings in the stub are pinned to
`int32_t`/`uint32_t` (32-bit Win32 widths; the TD lane pattern).

The extraction is the pristine file apart from routing and one
documented respell:

1. `function.h` + the five umbrella includes -> `dllinterface_td.h`;
2. the redundant `enum ContextType;` forward declaration dropped
   (the stub defines the complete enum; cpp2rust aborts with
   exit 134, NULL QualType, on the incomplete-enum redeclaration --
   verified by bisection). The drop is documented in place in the
   extraction.
3. the Win32 `long x, y;` locals in Calculate_Start_Positions pinned
   to `int32_t` (the stub's Compute_Start_Pos takes `int32_t&` after
   the long pin; a host `long&` cannot bind).

What this pre-pass does, deterministically from the pristine source:

1. derives `dllinterface_td.cpp` with exactly that routing/respell and
   asserts the extraction on disk is byte-identical to the derivation;
2. asserts the shipped constants the stub pins (SHAPE_BUFFER_SIZE,
   MAP_CELL_TOTAL, MAX_PLAYERS, CNC_DLL_API_VERSION);
3. asserts every shipped CNC_* entry point survived the routing;
4. compiles both translation units to 0 errors under the exact flags
   `regen_dllinterface_td.sh` uses.

Usage: prepare_dllinterface_td.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dllinterface_td"
TD = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"
PRISTINE = TD / "DLLInterface.cpp"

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
    "CNC_Set_Difficulty", "CNC_Handle_Player_Switch_To_AI",
    "CNC_Handle_Human_Team_Wins", "CNC_Start_Mission_Timer",
    "CNC_Get_Start_Game_Info",
    "DLLExportClass::Init", "DLLExportClass::Convert_Type",
    "DLLExportClass::Get_Sidebar_State", "DLLExportClass::On_Message",
)

STUB_REQUIRED = (
    "SHAPE_BUFFER_SIZE 131072L",
    "MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)",
    "MAX_PLAYERS 6",
    "CNC_DLL_API_VERSION 0x102",
    "struct CNCObjectStruct",
    "struct EventCallbackStruct",
    "#pragma pack(1)",
    "class HouseClass",
    "class ObjectClass",
    "class TechnoClass",
    "class BuildingClass",
    "class SidebarGlyphxClass",
    "class RulesClass",
    "class SpecialClass",
    "class FactoryClass",
    "class CellClass",
    "class EventClass",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")

ROUTED = '#include\t"function.h"\n#include "externs.h"\n#include "DLLInterface.h"\n#include "Gadget.h"\n#include "defines.h" // VOC_COUNT, VOX_COUNT\n#include "SidebarGlyphx.h"'
REPLACEMENT = '#include "dllinterface_td.h"'

CONTEXT_RESPELL = (
    "// (dllinterface_td unblock respell: the shipped `enum ContextType;` forward\n"
    "// declaration is dropped here -- the stub header defines ContextType\n"
    "// complete, and cpp2rust aborts (exit 134, NULL QualType) on a forward\n"
    "// enum declaration. No TU semantics change.)"
)


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def derive(pristine_text):
    if ROUTED not in pristine_text:
        print("MISSING: routed include block in pristine", file=sys.stderr)
        raise SystemExit(1)
    text = pristine_text.replace(ROUTED, REPLACEMENT, 1)
    # Respell: drop the redundant incomplete-enum forward declaration,
    # documented in place.
    if "\nenum ContextType;\n" not in text:
        print("MISSING: enum ContextType; forward declaration in pristine", file=sys.stderr)
        raise SystemExit(1)
    text = text.replace("\nenum ContextType;\n", "\n" + CONTEXT_RESPELL + "\n", 1)
    # Respell 2: Win32 `long` locals pinned to int32_t (the stub's
    # Compute_Start_Pos takes int32_t& after the long pin).
    text = text.replace("\t\t\tlong x, y;\n", "\t\t\tint32_t x, y;\n", 1)
    return text


def compile_all(root):
    for name in ("dllinterfacestub_td.cpp", "dllinterface_td.cpp"):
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
    ("AircraftClass", "FootClass"),
    ("BuildingClass", "TechnoClass"),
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
    ("OverlayTypeClass", "ObjectTypeClass"),
    ("SmudgeTypeClass", "ObjectTypeClass"),
    ("BulletTypeClass", "ObjectTypeClass"),
    ("TemplateTypeClass", "ObjectTypeClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "dllinterface_td.h": (root / "dllinterface_td.h").read_text(),
        "dllinterfacestub_td.h": (root / "dllinterfacestub_td.h").read_text(),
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
    pristine = PRISTINE.read_text(errors="ignore")
    derived = derive(pristine)
    on_disk = (root / "dllinterface_td.cpp").read_text(errors="ignore")
    if on_disk != derived:
        print("MISMATCH: dllinterface_td.cpp is not the routed derivation", file=sys.stderr)
        a, b = on_disk.splitlines(), derived.splitlines()
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y:
                print(f"  first diff line {i + 1}:\n    disk: {x!r}\n    want: {y!r}", file=sys.stderr)
                break
        raise SystemExit(1)

    stub = (root / "dllinterfacestub_td.h").read_text(errors="ignore")
    for needle in STUB_REQUIRED:
        if needle not in stub:
            print("MISSING STUB: %s" % needle, file=sys.stderr)
            raise SystemExit(1)

    for member in MEMBERS:
        require(on_disk, re.escape(member), member)

    compile_all(root)
    write_hierarchy(root)
    print("prepare_dllinterface_td: OK (%s)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
