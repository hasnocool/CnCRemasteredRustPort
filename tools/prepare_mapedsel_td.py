#!/usr/bin/env python3
"""Validate mapedsel extraction (TIBERIANDAWN/MAPEDSEL.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedsel"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS")
MEMBERS = ["MapEditClass::Select_Object", "MapEditClass::Select_Next",
           "MapEditClass::Popup_Controls", "MapEditClass::Grab_Object",
           "MapEditClass::Move_Grabbed_Object", "MapEditClass::Change_House"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mapedsel_td.cpp").read_text()
    assert '#include "mapedseltdstub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/MAPEDSEL.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "mapedseltdstub.h"')
    assert (root / "mapedsel_td.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mapedseltdstub.cpp", "mapedsel_td.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedsel_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedsel_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
