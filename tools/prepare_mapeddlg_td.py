#!/usr/bin/env python3
"""Validate mapeddlg_td extraction (TIBERIANDAWN/MAPEDDLG.CPP). Idempotent."""
import json
import subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapeddlg_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::New_Scenario", "MapEditClass::Load_Scenario",
           "MapEditClass::Save_Scenario", "MapEditClass::Pick_Scenario",
           "MapEditClass::Size_Map", "MapEditClass::Scenario_Dialog",
           "MapEditClass::Handle_Triggers", "MapEditClass::Select_Trigger",
           "MapEditClass::Edit_Trigger", "MapEditClass::Import_Triggers",
           "MapEditClass::Import_Teams"]

HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("TextButtonClass", "ControlClass"),
    ("EditClass", "ControlClass"),
    ("ListClass", "ControlClass"),
    ("CheckListClass", "ControlClass"),
    ("MapEditClass", "MouseClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "mapeddlg_td.cpp").read_text(errors="replace")
    assert '#include "mapeddlgtdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDDLG.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include\t"function.h"', b'#include "mapeddlgtdstub.h"').decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "mapeddlg_td.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["mapeddlgtdstub.cpp", "mapeddlg_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapeddlg_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    write_hierarchy(root)
    print("prepare_mapeddlg_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
