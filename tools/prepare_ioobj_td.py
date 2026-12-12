#!/usr/bin/env python3
"""Validate ioobj_td extraction (TIBERIANDAWN/IOOBJ.CPP, 585 own live
lines under shipped defines). Verbatim apart from routing: cpp includes
ioobjstub.h instead of function.h. Asserts verbatim-except-routing,
every shipped Load/Save/Code_Pointers/Decode_Pointers member survives,
stub closure names present, both TUs compile to 0 errors.
Usage: prepare_ioobj_td.py [DIR]
"""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ioobj_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ['AircraftClass::Code_Pointers(void)', 'AircraftClass::Decode_Pointers(void)', 'AircraftClass::Load(FileClass & file)', 'AircraftClass::Save(FileClass & file)', 'AnimClass::Code_Pointers(void)', 'AnimClass::Decode_Pointers(void)', 'AnimClass::Load(FileClass & file)', 'AnimClass::Save(FileClass & file)', 'BuildingClass::Code_Pointers(void)', 'BuildingClass::Decode_Pointers(void)', 'BuildingClass::Load(FileClass & file)', 'BuildingClass::Save(FileClass & file)', 'BulletClass::Code_Pointers(void)', 'BulletClass::Decode_Pointers(void)', 'BulletClass::Load(FileClass & file)', 'BulletClass::Save(FileClass & file)', 'CargoClass::Code_Pointers(void)', 'CargoClass::Decode_Pointers(void)', 'DriveClass::Code_Pointers(void)', 'DriveClass::Decode_Pointers(void)', 'FactoryClass::Code_Pointers(void)', 'FactoryClass::Decode_Pointers(void)', 'FactoryClass::Load(FileClass & file)', 'FactoryClass::Save(FileClass & file)', 'FlasherClass::Code_Pointers(void)', 'FlasherClass::Decode_Pointers(void)', 'FlyClass::Code_Pointers(void)', 'FlyClass::Decode_Pointers(void)', 'FootClass::Code_Pointers(void)', 'FootClass::Decode_Pointers(void)', 'FuseClass::Code_Pointers(void)', 'FuseClass::Decode_Pointers(void)', 'HouseClass::Code_Pointers(void)', 'HouseClass::Decode_Pointers(void)', 'HouseClass::Load(FileClass & file)', 'HouseClass::Save(FileClass & file)', 'InfantryClass::Code_Pointers(void)', 'InfantryClass::Decode_Pointers(void)', 'InfantryClass::Load(FileClass & file)', 'InfantryClass::Save(FileClass & file)', 'LayerClass::Code_Pointers(void)', 'LayerClass::Decode_Pointers(void)', 'LayerClass::Load(FileClass & file)', 'LayerClass::Save(FileClass & file)', 'MissionClass::Code_Pointers(void)', 'MissionClass::Decode_Pointers(void)', 'ObjectClass::Code_Pointers(void)', 'ObjectClass::Decode_Pointers(void)', 'OverlayClass::Code_Pointers(void)', 'OverlayClass::Decode_Pointers(void)', 'OverlayClass::Load(FileClass & file)', 'OverlayClass::Save(FileClass & file)', 'RadioClass::Code_Pointers(void)', 'RadioClass::Decode_Pointers(void)', 'ScoreClass::Code_Pointers(void)', 'ScoreClass::Decode_Pointers(void)', 'ScoreClass::Load(FileClass & file)', 'ScoreClass::Save(FileClass & file)', 'SmudgeClass::Code_Pointers(void)', 'SmudgeClass::Decode_Pointers(void)', 'SmudgeClass::Load(FileClass & file)', 'SmudgeClass::Save(FileClass & file)', 'TarComClass::Code_Pointers(void)', 'TarComClass::Decode_Pointers(void)', 'TeamClass::Code_Pointers(void)', 'TeamClass::Decode_Pointers(void)', 'TeamClass::Load(FileClass & file)', 'TeamClass::Save(FileClass & file)', 'TeamTypeClass::Code_Pointers(void)', 'TeamTypeClass::Decode_Pointers(void)', 'TeamTypeClass::Load(FileClass & file)', 'TeamTypeClass::Save(FileClass & file)', 'TechnoClass::Code_Pointers(void)', 'TechnoClass::Decode_Pointers(void)', 'TemplateClass::Code_Pointers(void)', 'TemplateClass::Decode_Pointers(void)', 'TemplateClass::Load(FileClass & file)', 'TemplateClass::Save(FileClass & file)', 'TerrainClass::Code_Pointers(void)', 'TerrainClass::Decode_Pointers(void)', 'TerrainClass::Load(FileClass & file)', 'TerrainClass::Save(FileClass & file)', 'TriggerClass::Code_Pointers(void)', 'TriggerClass::Decode_Pointers(void)', 'TriggerClass::Load(FileClass & file)', 'TriggerClass::Save(FileClass & file)', 'TurretClass::Code_Pointers(void)', 'TurretClass::Decode_Pointers(void)', 'UnitClass::Code_Pointers(void)', 'UnitClass::Decode_Pointers(void)', 'UnitClass::Load(FileClass & file)', 'UnitClass::Save(FileClass & file)']
STUB_NAMES = [
 "class ObjectClass", "class TechnoClass", "class FootClass", "class DriveClass",
 "class TurretClass", "class TarComClass", "class UnitClass", "class InfantryClass",
 "class AircraftClass", "class BuildingClass", "class BulletClass", "class AnimClass",
 "class OverlayClass", "class SmudgeClass", "class TemplateClass", "class TerrainClass",
 "class FactoryClass", "class TeamClass", "class TeamTypeClass", "class TriggerClass",
 "class HouseClass", "class ScoreClass", "class LayerClass", "class FileClass",
 "bool Read_Object(void *ptr, int class_size, FileClass &file, bool has_vtable);",
 "bool Write_Object(void *ptr, int class_size, FileClass &file);",
 "TechnoClass *As_Techno(TARGET target, bool check_active);",
 "TeamTypeClass *As_TeamType(TARGET target);",
 "int Target_Kind(TARGET target);",
 "extern FactoryListClass Factories;",
 "extern TriggerListStub HouseTriggers[16];",
]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "ioobj_td.cpp").read_text()
    stub_h = (root / "ioobjstub.h").read_text()
    assert '#include "ioobjstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/IOOBJ.CPP").read_text()
    expect = orig.replace('#include "function.h"', '#include "ioobjstub.h"', 1)
    assert ws_eq(cpp, expect), "cpp not verbatim apart from routing"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    for n in STUB_NAMES:
        assert n in stub_h, f"stub missing: {n}"
    for tu in ("ioobj_td.cpp", "ioobjstub.cpp"):
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_ioobj_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_ioobj_td: ok (verbatim-except-routing, %d members, 0 errors)" % len(MEMBERS))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
