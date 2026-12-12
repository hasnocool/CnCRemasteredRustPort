#!/usr/bin/env python3
"""Validate teamtype_td extraction (TIBERIANDAWN/TEAMTYPE.CPP). Idempotent."""
import json
import subprocess, sys
from pathlib import Path
from class_hierarchy import scan_hierarchy
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "teamtype_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
HOIST_ONLY_PAIRS = [
    ('TeamTypeClass', 'AbstractTypeClass'),
    ('InfantryTypeClass', 'TechnoTypeClass'),
    ('UnitTypeClass', 'TechnoTypeClass'),
    ('AircraftTypeClass', 'TechnoTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "teamtype_td.h": (root / "teamtype_td.h").read_text(),
        "teamtypestub.h": (root / "teamtypestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")
MEMBERS = ["TeamTypeClass::TMissions", "TeamTypeClass::TeamTypeClass", "TeamTypeClass::Init",
           "TeamTypeClass::Read_INI", "TeamTypeClass::Fill_In", "TeamTypeClass::Write_INI",
           "TeamTypeClass::Read_Old_INI", "TeamTypeClass::As_Pointer", "TeamTypeClass::Remove",
           "TeamTypeClass::Mission_From_Name", "TeamTypeClass::Name_From_Mission",
           "TeamTypeClass::operator new", "TeamTypeClass::operator delete",
           "TeamTypeClass::Create_One_Of", "TeamTypeClass::As_Target",
           "TeamTypeClass::Destroy_All_Of", "TeamTypeClass::Suggested_New_Team"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "teamtype_td.cpp").read_text()
    assert '#include "teamtype_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAMTYPE.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include "function.h"', b'#include "teamtype_td.h"').decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "teamtype_td.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["teamtype_td.cpp", "teamtypestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_teamtype_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_teamtype_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
