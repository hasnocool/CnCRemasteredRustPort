#!/usr/bin/env python3
"""Validate mapedtm_td extraction (TIBERIANDAWN/MAPEDTM.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedtm_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::Handle_Teams", "MapEditClass::Select_Team",
           "MapEditClass::Edit_Team", "MapEditClass::Team_Members",
           "MapEditClass::Draw_Member", "MapEditClass::Build_Mission_List"]
HOIST_ONLY_PAIRS = [
    ("TechnoTypeClass", "ObjectTypeClass"),
    ("ListClass", "GadgetClass"),
    ("TextButtonClass", "GadgetClass"),
    ("EditClass", "GadgetClass"),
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
    cpp = (root / "mapedtm_td.cpp").read_text(errors="replace")
    assert '#include "mapedtmtdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDTM.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include "function.h"', b'#include "mapedtmtdstub.h"').decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "mapedtm_td.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["mapedtmtdstub.cpp", "mapedtm_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedtm_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    write_hierarchy(root)
    print("prepare_mapedtm_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
