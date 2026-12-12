#!/usr/bin/env python3
"""Validate saveload extraction (REDALERT/SAVELOAD.CPP). Idempotent."""
import json
import subprocess, sys
from pathlib import Path
from class_hierarchy import scan_hierarchy
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "saveload"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["bool Save_Game(int id", "bool Save_Game(const char *file_name", "bool Load_Game(int id)",
           "bool Load_Game(const char *file_name", "bool Save_Misc_Values", "bool Load_Misc_Values",
           "bool Save_MPlayer_Values", "bool Load_MPlayer_Values",
           "void Code_All_Pointers", "void Decode_All_Pointers", "bool Get_Savefile_Info",
           "void MPlayer_Save_Message", "static void Put_All", "static int Reconcile_Players"]
HOIST_ONLY_PAIRS = [
    ('BufferIOFileClass', 'MemFileClass'),
    ('RawFileClass', 'MemFileClass'),
    ('CCFileClass', 'MemFileClass'),
    ('FilePipe', 'Pipe'),
    ('SHAPipe', 'Pipe'),
    ('BlowPipe', 'Pipe'),
    ('LZOPipe', 'Pipe'),
    ('FileStraw', 'Straw'),
    ('SHAStraw', 'Straw'),
    ('BlowStraw', 'Straw'),
    ('LZOStraw', 'Straw'),
    ('InfantryTypeClass', 'TechnoTypeClass'),
    ('UnitTypeClass', 'TechnoTypeClass'),
    ('AircraftTypeClass', 'TechnoTypeClass'),
    ('BuildingTypeClass', 'TechnoTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "saveload.h": (root / "saveload.h").read_text(),
        "saveloadstub.h": (root / "saveloadstub.h").read_text(),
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
    cpp = (root / "saveload.cpp").read_text()
    assert '#include "saveload.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    assert '"vortex.h"' not in cpp, "vortex include survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/SAVELOAD.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "saveload.h"')
    expect = expect.replace(b'#include\t"vortex.h"\n', b'')
    # Pin-aware: regen's cnc_long pass rewrites the extraction in place,
    # so accept either the verbatim routing or its pinned form.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "saveload.cpp").read_bytes()))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["saveload.cpp", "saveloadstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_saveload_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    write_hierarchy(root)
    print("prepare_saveload: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
